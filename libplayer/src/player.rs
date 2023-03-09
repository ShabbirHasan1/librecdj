use rtrb::{Consumer, Producer};
use symphonia::core::errors::Error;

use crate::{
    constants::{LIMIT_PROCEED_ACTION_PER_PROCEED, MAX_TEMPO_RATIO, MIN_TEMPO_RATIO},
    resampler::Resampler,
    sample_loader::SampleLoader,
    state::{Direction, PlayMode},
    state::{PlayerAction, PlayerActionSender, PlayerState, PlayerStateReceiver},
    utils::fill_buffer,
};

pub struct Player {
    state: PlayerState,
    sample_loader: SampleLoader,
    resampler: Resampler,
    action_receiver: Consumer<PlayerAction>,
    state_sender: Producer<PlayerState>,
    temp_buffer_a_left: Vec<f32>,
    temp_buffer_a_right: Vec<f32>,
}

impl Player {
    pub fn new() -> Result<(Self, PlayerActionSender, PlayerStateReceiver), Error> {
        let (action_sender, action_receiver) = rtrb::RingBuffer::new(1024);

        let (state_sender, state_receiver) = rtrb::RingBuffer::new(2);

        // Some temporary buffers that we need
        // The length of 4048 is just a generous assumption
        let temp_buffer_a_left = vec![0.0; 4048];
        let temp_buffer_a_right = vec![0.0; 4048];

        Ok((
            Self {
                state: PlayerState {
                    file_info: None,
                    tempo: 1.0,
                    ..Default::default()
                },
                sample_loader: SampleLoader::new(),
                resampler: Resampler::new(),
                action_receiver,
                state_sender,
                temp_buffer_a_left,
                temp_buffer_a_right,
            },
            PlayerActionSender::new(action_sender),
            PlayerStateReceiver::new(state_receiver),
        ))
    }

    /// Proceed the player & fill the buffer
    /// This method is realtime safe, and if not it's a bug.
    pub fn proceed_and_fill_buffer(
        &mut self,
        buffer_left: &mut [f32],
        buffer_right: &mut [f32],
        sample_rate_out: usize,
    ) -> Result<(), &str> {
        debug!("proceeeeeed");
        self.proceed_actions(LIMIT_PROCEED_ACTION_PER_PROCEED);
        let frame_size = buffer_left.len();
        trace!("frame_size: {}", frame_size);

        let position = self.state.position_samples;

        self.sample_loader.update();

        let sample_rate_in = match &self.sample_loader.samples {
            Some(samples) => samples.rate,
            None => {
                // File not loaded yet, fill buffer with zeros
                buffer_left.fill(0.0);
                buffer_right.fill(0.0);

                self.proceed_broadcast_state();
                return Ok(());
            }
        };

        trace!(
            "sample_rate_in: {} sample_rate_out: {}",
            sample_rate_in,
            sample_rate_out
        );

        self.resampler.update();

        if self.state.play_mode == PlayMode::Stop {
            buffer_left.fill(0.0);
            buffer_right.fill(0.0);

            self.proceed_broadcast_state();
            return Ok(());
        }

        let (input_frames_next, _output_frames_next) = match self.resampler.frames_next() {
            Ok(result) => result,
            Err(()) => {
                self.resampler
                    .process_into_buffer(
                        sample_rate_in as usize,
                        sample_rate_out as usize,
                        frame_size,
                        &[&self.temp_buffer_a_left, &self.temp_buffer_a_right],
                        &mut [buffer_left, buffer_right],
                    )
                    .ok();
                return Ok(());
            }
        };

        self.process_play(
            position,
            input_frames_next,
            sample_rate_in,
            sample_rate_out,
            frame_size,
            buffer_left,
            buffer_right,
        );
        self.proceed_broadcast_state();

        Ok(())
    }

    fn process_play(
        &mut self,
        position: i64,
        input_frames_next: usize,
        sample_rate_in: u32,
        sample_rate_out: usize,
        frame_size: usize,
        buffer_left: &mut [f32],
        buffer_right: &mut [f32],
    ) {
        let samples = self
            .sample_loader
            .samples
            .as_ref()
            .expect("sample_loader.samples was None which should not happen at this point");
        match self.state.direction {
            // Play track in normal play direction
            Direction::Forward => {
                fill_buffer(
                    position,
                    input_frames_next,
                    &samples.samples[0],
                    &mut self.temp_buffer_a_left,
                );
                fill_buffer(
                    position,
                    input_frames_next,
                    &samples.samples[1],
                    &mut self.temp_buffer_a_right,
                );

                let (count_input_samples, _count_output_samples) = self
                    .resampler
                    .process_into_buffer(
                        sample_rate_in as usize,
                        sample_rate_out as usize,
                        frame_size,
                        &[
                            &self.temp_buffer_a_left[..input_frames_next],
                            &self.temp_buffer_a_right[..input_frames_next],
                        ],
                        &mut [buffer_left, buffer_right],
                    )
                    .unwrap();

                // Increment position
                self.state.position_samples += count_input_samples as i64;
            }
            // Play track in reverse direction
            Direction::Backward => {
                fill_buffer(
                    position - input_frames_next as i64,
                    input_frames_next,
                    &samples.samples[0],
                    &mut self.temp_buffer_a_left,
                );
                fill_buffer(
                    position - input_frames_next as i64,
                    input_frames_next,
                    &samples.samples[1],
                    &mut self.temp_buffer_a_right,
                );

                // We want to play backwards so reverse the temp buffers
                self.temp_buffer_a_left.reverse();
                self.temp_buffer_a_right.reverse();

                // Because of reversing the temp buffer, our samples
                // are now at the end of the buffer so we calculate the end
                // range and create properly sliced left & right buffers.
                let start = self.temp_buffer_a_left.len() - input_frames_next;
                let end = start + input_frames_next;
                let left_buffer = &self.temp_buffer_a_left[start..end];
                let right_buffer = &self.temp_buffer_a_right[start..end];

                // Resample the left & right buffer into our output buffers
                // TODO: give output buffers better names
                let (count_input_samples, _count_output_samples) = self
                    .resampler
                    .process_into_buffer(
                        sample_rate_in as usize,
                        sample_rate_out as usize,
                        frame_size,
                        &[left_buffer, right_buffer],
                        &mut [buffer_left, buffer_right],
                    )
                    .unwrap();

                // Decrement position
                self.state.position_samples -= count_input_samples as i64;
            }
        }
    }

    /// Receive actions and process them
    fn proceed_actions(&mut self, limit: usize) {
        for _i in 0..limit {
            let action = match self.action_receiver.pop() {
                Ok(action) => action,
                Err(rtrb::PopError::Empty) => break,
            };

            debug!("Received action: {:?}", action);
            match action {
                PlayerAction::JumpTo(pos) => {
                    if let Some(file_info) = &self.state.file_info {
                        self.state.position_samples =
                            (pos.as_secs_f64() * file_info.sample_rate as f64) as i64;
                    } else {
                        error!("JumpTo failed because file is not loaded yet");
                    }
                }
                PlayerAction::ChangeTempo(tempo) => {
                    assert_eq!(tempo >= MIN_TEMPO_RATIO, true);
                    assert_eq!(tempo <= MAX_TEMPO_RATIO, true);
                    self.state.tempo = tempo;
                    self.resampler.set_tempo(tempo);
                }
                PlayerAction::ChangeDirection(direction) => {
                    self.state.direction = direction;
                }
                PlayerAction::ChangePlayMode(play_mode) => {
                    trace!("Changed play_mode to {:?}", play_mode);
                    self.state.play_mode = play_mode;
                }
                PlayerAction::Load(path) => {
                    trace!("Loading file {:?}", path);
                    self.sample_loader
                        .load(path)
                        .expect("Failed loading file to sample loader");
                }
            }
        }
    }

    /// Send a clone of our state to the [`StateReceiver`]
    fn proceed_broadcast_state(&mut self) {
        debug!("{:?}", self.state);

        self.state_sender.push(self.state.clone()).ok();
    }
}
