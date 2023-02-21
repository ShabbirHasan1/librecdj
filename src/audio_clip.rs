use creek::{ReadDiskStream, ReadStreamOptions, SeekMode, SymphoniaDecoder};
use rubato::{InterpolationParameters, InterpolationType, Resampler, SincFixedOut, WindowFunction};
use std::path::Path;

fn make_resampler(base_ratio: f64, buffer_size_frames: usize) -> SincFixedOut<f32> {
    let params = InterpolationParameters {
        sinc_len: 256,
        f_cutoff: 0.95,
        oversampling_factor: 128,
        interpolation: InterpolationType::Cubic,
        window: WindowFunction::Hann2,
    };
    SincFixedOut::new(base_ratio, 10.0, params, buffer_size_frames, 2).unwrap()
}

#[derive(PartialEq, Debug)]
pub enum AudioClipPlay {
    Play,
    Pause,
    Trigger,
}

pub struct AudioClip {
    pub file_sample_rate: usize,
    engine_sample_rate: usize,
    buffer_size_frames: usize,
    pub tempo_ratio: f32,
    pub length: f32,
    resampler_input_buffer: Vec<Vec<f32>>,
    read_stream: ReadDiskStream<SymphoniaDecoder>,
    resampler: SincFixedOut<f32>,
    play: AudioClipPlay,
}

impl std::fmt::Debug for AudioClip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AudioClip")
            .field("file_sample_rate", &self.file_sample_rate)
            .field("buffer_size_frames", &self.buffer_size_frames)
            .field("tempo_ratio", &self.tempo_ratio)
            .field("play", &self.play)
            .finish_non_exhaustive()
    }
}

impl AudioClip {
    pub fn new(
        file_path: &Path,
        engine_sample_rate: usize,
        buffer_size_frames: usize,
        _start_on_timeline_seconds: f32,
        _start_in_file_seconds: f32,
        _end_in_file_seconds: Option<f32>,
    ) -> Self {
        let opts = ReadStreamOptions {
            num_cache_blocks: 20,
            ..Default::default()
        };
        let mut read_stream = ReadDiskStream::<SymphoniaDecoder>::new(file_path, 0, opts).unwrap();
        let file_info = read_stream.info();

        let file_num_frames = file_info.num_frames;
        let file_sample_rate = file_info.sample_rate.unwrap() as f32;
        let file_length = file_num_frames as f32 / file_sample_rate;

        let resampler = make_resampler(
            engine_sample_rate as f64 / file_sample_rate as f64,
            buffer_size_frames,
        );

        // Cache the start of the file into cache with index `0`.
        let cache_seek = 0;
        let _ = read_stream.cache(0, cache_seek);
        read_stream.seek(cache_seek, Default::default()).unwrap();
        read_stream.block_until_ready().unwrap();

        AudioClip {
            file_sample_rate: file_sample_rate as usize,
            engine_sample_rate,
            buffer_size_frames,
            tempo_ratio: 1.0,
            resampler_input_buffer: resampler.input_buffer_allocate(),
            read_stream,
            resampler,
            length: file_length,
            play: AudioClipPlay::Play,
        }
    }

    pub fn playhead(&mut self) -> f32 {
        self.read_stream.playhead() as f32 / self.file_sample_rate as f32
    }

    pub fn set_tempo_ratio(&mut self, tempo_ratio: f32) -> f32 {
        // tempo is not allowed to be smaller then 0.109 or bigger then 10.0
        let mut new_tempo_ratio = (self.tempo_ratio + tempo_ratio).max(0.109).min(10.0);

        // Make sure that we always reset to 1.0 even with float rounding errors
        if (new_tempo_ratio > 1.0 && self.tempo_ratio < 1.0)
            || (new_tempo_ratio < 1.0 && self.tempo_ratio > 1.0)
        {
            new_tempo_ratio = 1.0;
        }
        self.tempo_ratio = new_tempo_ratio;
        self.resampler
            .set_resample_ratio_relative(self.tempo_ratio as f64)
            .unwrap();
        self.tempo_ratio
    }
    pub fn set_buffer_size(&mut self, buffer_size_frames: usize) {
        self.buffer_size_frames = buffer_size_frames;
        self.resampler = make_resampler(
            self.engine_sample_rate as f64 / self.file_sample_rate as f64,
            self.buffer_size_frames,
        );
    }
    pub fn set_sample_rate(&mut self, engine_sample_rate: usize) {
        self.engine_sample_rate = engine_sample_rate;
        self.resampler = make_resampler(
            self.engine_sample_rate as f64 / self.file_sample_rate as f64,
            self.buffer_size_frames,
        );
    }

    pub fn set_play(&mut self, play: AudioClipPlay) {
        if play == AudioClipPlay::Trigger {
            if self.play == AudioClipPlay::Play {
                self.play = AudioClipPlay::Pause;
            } else {
                self.play = AudioClipPlay::Play;
            }
            return;
        }
        self.play = play;
    }

    pub fn seek(&mut self, diff_seconds: f32) {
        let diff_frames = diff_seconds * self.file_sample_rate as f32;

        let playhead: usize = (self.read_stream.playhead() as isize + diff_frames as isize)
            .try_into()
            .unwrap_or(0);
        self.read_stream.seek(playhead, SeekMode::Auto).unwrap();
    }

    pub fn process(&mut self, buffer: &mut Vec<Vec<f32>>) -> bool {
        let creek_channels = self.read_stream.info().num_channels as usize;
        //debug!("playhead: {}", self.read_stream.playhead());
        let input_frames_next = self.resampler.input_frames_next();
        //debug!("input_frames_next: {}", input_frames_next);

        if self.play == AudioClipPlay::Pause {
            for output_channel in buffer {
                output_channel.fill(0f32);
            }
            return false;
        }

        match self.read_stream.read(input_frames_next) {
            Ok(read_data) => {
                // Usually, creek returns the number of frames requested and they can be
                // passed directly to rubato without a copy. However, at the end of the
                // file, creek returns less than the number of requested frames. In this case,
                // rubato still needs its specified amount of input frames, so copy the frames
                // from creek into an intermediate buffer.
                if read_data.num_frames() >= self.resampler.input_frames_next() {
                    let input;
                    if creek_channels == 1 {
                        input = [read_data.read_channel(0), read_data.read_channel(0)];
                        self.resampler
                            .process_into_buffer(&input, buffer, Some(&[true, false]))
                            .unwrap();

                        // The borrow checker doesn't approve simply using copy_from_slice
                        // from one channel of the buffer to another.
                        if let [left, right] = &mut buffer[..] {
                            right.copy_from_slice(left);
                        } else {
                            unreachable!("self.resampler_input_buffer is not a stereo buffer");
                        }
                    } else {
                        input = [read_data.read_channel(0), read_data.read_channel(1)];
                        self.resampler
                            .process_into_buffer(&input, buffer, None)
                            .unwrap();
                    }
                } else {
                    if creek_channels == 1 {
                        let creek_channel = read_data.read_channel(0);
                        self.resampler_input_buffer[0].fill(0.0);
                        self.resampler_input_buffer[0][..creek_channel.len()]
                            .copy_from_slice(creek_channel);

                        self.resampler
                            .process_into_buffer(
                                &self.resampler_input_buffer,
                                buffer,
                                Some(&[true, false]),
                            )
                            .unwrap();

                        // The borrow checker doesn't approve simply using copy_from_slice
                        // from one channel of the buffer to another.
                        if let [left, right] = &mut self.resampler_input_buffer[..] {
                            right.copy_from_slice(left);
                        } else {
                            unreachable!("resampler_input_buffer is not a stereo buffer");
                        }
                    } else {
                        for (channel_index, channel) in
                            self.resampler_input_buffer.iter_mut().enumerate()
                        {
                            channel.fill(0.0);
                            let creek_channel = read_data.read_channel(channel_index);
                            channel[..creek_channel.len()].copy_from_slice(creek_channel);
                        }
                        self.resampler
                            .process_into_buffer(&self.resampler_input_buffer, buffer, None)
                            .unwrap();
                    }
                }
            }
            Err(e) => {
                match e {
                    // This can happen when seeking near the end of the file
                    creek::read::ReadError::EndOfFile => {}
                    _ => error!("creek read error! {e:?}"),
                }
                for output_channel in buffer {
                    output_channel.fill(0f32);
                }
            }
        }
        true
    }
}
