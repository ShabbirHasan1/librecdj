use crate::{
    action::{Position, TempoKind},
    resampler::Resampler,
    sample_loader::SampleLoader,
    state::FileInfo,
    state::PlayerState,
    utils::fill_buffer,
    CueKind, PlayerAction,
};

pub struct Player {
    pub state: PlayerState,
    pub sample_loader: SampleLoader,
    resampler: Resampler,
    temp_buffer_a_left: Vec<f32>,
    temp_buffer_a_right: Vec<f32>,
}

impl Player {
    pub fn new() -> Self {
        // Some temporary buffers that we need
        // The length of 4048 is just a generous assumption
        let temp_buffer_a_left = vec![0.0; 4048];
        let temp_buffer_a_right = vec![0.0; 4048];

        Self {
            state: PlayerState {
                file_info: None,
                tempo: 1.0,
                ..Default::default()
            },
            sample_loader: SampleLoader::new(),
            resampler: Resampler::new(),
            temp_buffer_a_left,
            temp_buffer_a_right,
        }
    }

    /// Proceed the player & fill the buffer
    /// This method is realtime safe, and if not it's a bug.
    pub fn proceed_and_fill_buffer(
        &mut self,
        buffer_left: &mut [f32],
        buffer_right: &mut [f32],
        sample_rate_out: usize,
    ) -> Result<(), &str> {
        let frame_size = buffer_left.len();
        trace!("frame_size: {}", frame_size);

        let position = self.state.playhead_samples;

        // Update the sample loader if needed
        if self.sample_loader.update() {
            // Sample loader got updated, apply file info to our state
            self.state.file_info = Some(FileInfo {
                count_samples: self.sample_loader.samples.as_ref().unwrap().count_samples,
                sample_rate: self.sample_loader.samples.as_ref().unwrap().rate,
            })
        }

        let sample_rate_in = match &self.sample_loader.samples {
            Some(samples) => samples.rate,
            None => {
                // File not loaded yet, fill buffer with zeros
                buffer_left.fill(0.0);
                buffer_right.fill(0.0);

                return Ok(());
            }
        };

        trace!(
            "sample_rate_in: {} sample_rate_out: {}",
            sample_rate_in,
            sample_rate_out
        );

        self.resampler.update();

        if !self.state.play {
            buffer_left.fill(0.0);
            buffer_right.fill(0.0);

            return Ok(());
        }

        // Check if resampler is ready
        let (input_frames_next, _output_frames_next) = match self.resampler.frames_next() {
            Ok(result) => result,
            Err(()) => {
                // TODO: Can we not just fill the buffers with zeros?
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

        Ok(())
    }

    fn process_play(
        &mut self,
        position: i64,
        input_frames_next: usize,
        sample_rate_in: usize,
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
        match self.state.reverse {
            // Play track in normal play direction
            false => {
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
                self.state.playhead_samples += count_input_samples as i64;
            }
            // Play track in reverse direction
            true => {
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
                self.state.playhead_samples -= count_input_samples as i64;
            }
        }
    }

    pub fn action(&mut self, action: PlayerAction) {
        debug!("Processing {:?}", action);
        match action {
            PlayerAction::Seek(position) => match position {
                Position::Absolute(position) => {
                    let sample_rate = self
                        .state
                        .file_info
                        .map_or_else(|| 0, |file_info| file_info.sample_rate as usize);

                    self.state.playhead_samples = position.to_sample(sample_rate);
                }
                Position::Relative(position) => {
                    let sample_rate = self
                        .state
                        .file_info
                        .map_or_else(|| 0, |file_info| file_info.sample_rate as usize);

                    self.state.playhead_samples += position.to_sample(sample_rate);
                }
            },
            PlayerAction::Play(play, position) => {
                if let Some(position) = position {
                    if let Some(file_info) = self.state.file_info {
                        if let Some(true) = play {
                            self.state.playhead_samples = position.to_sample(file_info.sample_rate);
                        } else {
                            warn!("Unnecessairily passed position parameter on pause, ignoring");
                        }
                    } else {
                        error!("Failed playing from position as current deck is not loaded");
                        return;
                    }
                }

                let play = match play {
                    Some(play) => play,
                    None => self.state.cue || !self.state.play,
                };
                if play && self.state.cue {
                    // Disable cue if we are playing
                    self.state.cue = false;
                }
                self.state.play = play;
            }
            PlayerAction::Reverse(reverse) => {
                self.state.reverse = reverse;
            }
            PlayerAction::Tempo(tempo_kind) => {
                match tempo_kind {
                    TempoKind::Absolute(tempo_absolute) => {
                        self.state.tempo = tempo_absolute;
                    }
                    TempoKind::Relative(tempo_relative) => {
                        self.state.tempo += tempo_relative;
                    }
                };
                self.resampler.set_tempo(self.state.tempo);
            }
            PlayerAction::Load(path) => {
                self.sample_loader
                    .load(path)
                    .expect("Failed loading file to sample loader");
                self.state.playhead_samples = 0;
            }
            PlayerAction::Cue(cue_kind, position) => match cue_kind {
                CueKind::Press => {
                    if self.state.cue {
                        return;
                    }
                    if let Some(position) = position {
                        if let Some(file_info) = self.state.file_info {
                            self.state.cue_pos = position.to_sample(file_info.sample_rate);
                        } else {
                            error!("Failed setting cue pos as deck is currently not loaded, setting cue to current playhead");
                            self.state.cue_pos = self.state.playhead_samples;
                        }
                    } else {
                        if self.state.play {
                            self.state.playhead_samples = self.state.cue_pos;
                        } else {
                            self.state.cue_pos = self.state.playhead_samples;
                        }
                    }
                    self.state.cue = true;
                    self.state.play = true;
                }
                CueKind::Release => {
                    match self.state.cue {
                        true => {
                            // Reset play position to cue position
                            self.state.playhead_samples = self.state.cue_pos;
                            self.state.cue = false;
                            self.state.play = false;
                        }
                        false => {
                            // Nothing to do
                        }
                    }
                }
                CueKind::Reset => match self.state.play {
                    true => {
                        self.state.playhead_samples = self.state.cue_pos;
                        self.state.cue = false;
                        self.state.play = true;
                    }
                    false => {
                        self.state.playhead_samples = self.state.cue_pos;
                        self.state.cue = false;
                        self.state.play = true;
                    }
                },
            },

            _ => todo!(),
        }
    }
}
