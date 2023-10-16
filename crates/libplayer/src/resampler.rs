use crate::utils::fill_buffer;
use rtrb::{Consumer, Producer};
use rubato::{
    SincFixedOut, SincInterpolationParameters, SincInterpolationType, VecResampler, WindowFunction,
};
use std::time::{Duration, SystemTime};

use crate::constants::MIN_TEMPO_RATIO;

pub const RESAMPLER_REQUEST_INTERVAL: Duration = Duration::from_millis(1000 / 30);

pub const RESAMPLER_PARAMETERS: SincInterpolationParameters = SincInterpolationParameters {
    sinc_len: 256,
    f_cutoff: 0.95,
    oversampling_factor: 128,
    interpolation: SincInterpolationType::Cubic,
    window: WindowFunction::Hann2,
};

/// A wrapper around rubato resampler to make the usage easier
/// and lazily allocates a new rubato resampler if needed.
pub struct Resampler {
    pub ready: bool,
    pub resampler_pack: Option<ResamplerPack>,
    send_request: Producer<Request>,
    recv_resampler_pack: Consumer<ResamplerPack>,

    set_tempo: Option<f32>,
}
impl Default for Resampler {
    fn default() -> Self {
        Self::new()
    }
}

impl Resampler {
    pub fn new() -> Self {
        let (send_request, mut recv_request) = rtrb::RingBuffer::<Request>::new(8);
        let (mut send_resampler_pack, recv_resampler_pack) = rtrb::RingBuffer::new(2);

        // Spawn thread creating resampler and allocating temporary buffers
        std::thread::spawn(move || loop {
            let interval_start = SystemTime::now();
            if let Ok(request) = recv_request.pop() {
                let resampler_pack = ResamplerPack::from(request);
                send_resampler_pack
                    .push(resampler_pack)
                    .expect("Failed sending resampler_pack");
            }
            std::thread::sleep(
                RESAMPLER_REQUEST_INTERVAL.saturating_sub(
                    interval_start
                        .elapsed()
                        .expect("Failed getting elapsed time"),
                ),
            );
        });

        Self {
            ready: false,
            resampler_pack: None,
            send_request,
            recv_resampler_pack,

            set_tempo: None,
        }
    }

    // Creates a new resampler without the offloaded allocator thread.
    // Helpful for testing.
    pub fn new_preallocated(
        sample_rate_in: usize,
        sample_rate_out: usize,
        chunk_size: usize,
    ) -> Self {
        let mut resampler = Self::new();
        let resampler_pack = ResamplerPack::new(sample_rate_in, sample_rate_out, chunk_size);

        resampler.resampler_pack = Some(resampler_pack);
        resampler
    }

    /// Playback tempo of audio can be changed by modifying the output sample
    /// rate to the one of the input sample rate. This ratio can be set with this
    /// method. tempo=1.0 means normal playback, 0.5 half as fast, 2.0 twice as fast.
    /// TODO: Is the ratio explanation correct?
    pub fn set_tempo(&mut self, tempo: f32) {
        self.set_tempo = Some(tempo);
    }

    /// Return the amount of frames needed on input & output
    /// for the next resampling
    /// This method also checks if the current resampler fits
    /// the buffer requirements and if not requests a new one.
    pub fn frames_next(
        &self,
        sample_rate_in: usize,
        sample_rate_out: usize,
        chunk_size: usize,
    ) -> Result<(usize, usize), ()> {
        debug!("halloo!");
        if sample_rate_in == sample_rate_out {
            return Ok((chunk_size, chunk_size));
        }
        match &self.resampler_pack {
            Some(ResamplerPack { resampler, .. }) => Ok((
                resampler.input_frames_next(),
                resampler.output_frames_next(),
            )),
            None => Err(()),
        }
    }

    /// Check if we received a new ResamplerPack and use that one.
    /// This happens for example if the sample rate changed or in
    /// general if we need a new rubato resampler.
    pub fn update(&mut self) {
        // Check if we got a new ResamplerPack
        if let Ok(resampler_pack) = self.recv_resampler_pack.pop() {
            trace!("We got a new resampler pack");
            self.resampler_pack = Some(resampler_pack);
        }

        if let Some(resampler_pack) = &mut self.resampler_pack {
            // Update the tempo if needed
            if let Some(tempo) = self.set_tempo {
                debug!("resampler tempo changed: {}", tempo);
                resampler_pack
                    .resampler
                    .set_resample_ratio_relative(tempo.powi(-1) as f64, false)
                    .expect("Setting relative resample ratio failed");
                self.set_tempo.take();
            }
        }
    }

    /// Actually resamples [`wave_in`] with provided sample rates & chunk sizes into
    /// [`wave_out`]
    /// Note: Make sure to call [`Resampler::update`] before this method to make sure
    /// the resampler is updated/retrieved.
    pub fn process_into_buffer(
        &mut self,
        sample_rate_in: usize,
        sample_rate_out: usize,
        chunk_size: usize,
        wave_in: &[&[f32]; 2],
        wave_out: &mut [&mut [f32]; 2],
    ) -> ResamplerResult {
        if sample_rate_in == sample_rate_out {
            debug!("sample_rate_in equals sample_rate_out, simply copying samples and skipping resampling");
            fill_buffer(0, chunk_size, wave_in[0], wave_out[0]);
            fill_buffer(0, chunk_size, wave_in[1], wave_out[1]);
            self.ready = true;
            return Ok((chunk_size, chunk_size));
        }
        match &mut self.resampler_pack {
            Some(resampler_pack) => {
                let chunk_size = wave_out[0].len();

                // Request new resampler in case current one doesn't fit
                // Also returns with Err
                if chunk_size != resampler_pack.resampler.output_frames_next() {
                    self.send_request
                        .push(Request {
                            sample_rate_in,
                            sample_rate_out,
                            chunk_size,
                        })
                        .expect("Failed sending request");
                    self.resampler_pack.take();

                    // TODO: Maybe we need to fill wave_out with zeros or very quiet noise?
                    trace!("Resampler does not fit, requested a new one");
                    self.ready = false;
                    return Err(());
                }

                let result = rubato::Resampler::process_into_buffer(
                    &mut resampler_pack.resampler,
                    wave_in,
                    wave_out,
                    None,
                )
                .expect("Resampling failed");
                self.ready = true;
                Ok(result)
            }
            None => {
                if self.resampler_pack.is_none() {
                    self.send_request
                        .push(Request {
                            sample_rate_in,
                            sample_rate_out,
                            chunk_size,
                        })
                        .expect("Failed sending request");
                }
                debug!("No resampler_pack yet :/");
                // TODO: Maybe we need to fill wave_out with zeros or very quiet noise?
                self.ready = false;
                Err(())
            }
        }
    }
}

/// Result of resampler.
/// If Ok, first usize describes the samples read,
/// second the amount of samples written
pub type ResamplerResult = Result<(usize, usize), ()>;

/// Container struct holding resampler to easily send this around
/// TODO: As this is not holding any temporary buffers anymore, this
/// might be unneccessary and we can just send SincFixedOut around
pub struct ResamplerPack {
    resampler: SincFixedOut<f32>,
}

impl ResamplerPack {
    pub fn new(sample_rate_in: usize, sample_rate_out: usize, chunk_size: usize) -> Self {
        let resampler = SincFixedOut::<f32>::new(
            sample_rate_out as f64 / sample_rate_in as f64,
            (1.0 / MIN_TEMPO_RATIO) as f64,
            RESAMPLER_PARAMETERS,
            chunk_size,
            2,
        )
        .unwrap();

        Self { resampler }
    }
}

impl From<Request> for ResamplerPack {
    fn from(request: Request) -> Self {
        Self::new(
            request.sample_rate_in,
            request.sample_rate_out,
            request.chunk_size,
        )
    }
}

// Struct holding request parameters for new resampler
struct Request {
    sample_rate_in: usize,
    sample_rate_out: usize,
    chunk_size: usize,
}
