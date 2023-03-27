use tracing::{span, Level};

use crate::{
    action::{Direction, Position, TempoKind},
    ramping::Ramping,
    resampler::Resampler,
    sample_loader::SampleLoader,
    state::FileInfo,
    state::{LoopState, PlayerState},
    utils::fill_buffer,
    CueKind, LoopKind, NudgeKind, PlayerAction, ResizeKind, SetKind, Unit,
};

#[derive(Clone, Copy, Debug)]
struct Nudging {
    backup_tempo: f32,
    backup_play: bool,
    backup_reverse: bool,
}

// AfterEffects are getting executed in the end of [`Player::process()`]
// This allows to modify [`Player`] for the next time process() is getting called.
// This way we can stop/pause without clicks for example.
#[derive(Clone, Copy, Debug)]
enum AfterEffect {
    SetPlay(bool),
    SetPlayposition(i64),
    SetRamping(Ramping),
    SetCuePosition(i64),
    SetCue(bool),
    SetLoopState(Option<LoopState>),
    SetIsNudging(Option<Nudging>),
}

pub struct Player {
    pub state: PlayerState,
    pub sample_loader: SampleLoader,
    resampler: Resampler,

    // Some temporary buffers that we need for resampling & looping
    temp_buffer_a_left: Vec<f32>,
    temp_buffer_a_right: Vec<f32>,
    temp_buffer_b_left: Vec<f32>,
    temp_buffer_b_right: Vec<f32>,

    // If set this allows to linearly ramp up or down the
    // volume of the next buffer
    ramping: Option<Ramping>,
    is_nudging: Option<Nudging>,

    // Queue of [`AfterEffect`]. See [`AfterEffect`] for more details.
    //
    // Currently this is limited to 16 effects and in case of an
    // overrun the player will panic. We might want to increase this
    // at some point and probably switch to an rtrb.
    after_effects: [Option<AfterEffect>; 16],
}

impl Player {
    pub fn new() -> Self {
        // Some temporary buffers that we need
        // The length of 4048 is just a generous assumption
        let temp_buffer_a_left = vec![0.0; 4048];
        let temp_buffer_a_right = vec![0.0; 4048];
        let temp_buffer_b_left = vec![0.0; 4048];
        let temp_buffer_b_right = vec![0.0; 4048];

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
            temp_buffer_b_left,
            temp_buffer_b_right,

            ramping: None,
            is_nudging: None,

            after_effects: [None; 16],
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
        let _span = span!(Level::TRACE, "libplayer");
        let frame_size = buffer_left.len();
        //trace!("frame_size: {}", frame_size);

        let position = self.state.playhead_samples;

        // Update the sample loader if needed
        if self.sample_loader.update() {
            // Sample loader got updated, apply file info to our state
            self.state.file_info = Some(FileInfo {
                count_samples: self.sample_loader.samples.as_ref().unwrap().count_samples,
                sample_rate: self.sample_loader.samples.as_ref().unwrap().rate,
            });
            // Also enable ramping to make sure we are not getting any clicks
            self.ramping = Some(Ramping::Up);
        }

        let sample_rate_in = match &self.sample_loader.samples {
            Some(samples) => samples.rate,
            None => {
                // File not loaded yet, fill buffer with zeros
                buffer_left.fill(0.0);
                buffer_right.fill(0.0);

                self.process_cleanup();
                return Ok(());
            }
        };

        // Update the resampler
        self.resampler.update();

        // We are not playing to fill buffer with zeros and return
        if !self.state.play {
            buffer_left.fill(0.0);
            buffer_right.fill(0.0);

            self.process_cleanup();
            return Ok(());
        }

        // Check if resampler is ready and retrieve the needed sizes for out next frames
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
                self.process_cleanup();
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

        // Apply any ramping
        if let Some(ramping) = self.ramping.take() {
            ramping.apply(buffer_left);
            ramping.apply(buffer_right);
        }

        // Execute all after effects
        for after_effect in self.after_effects.clone() {
            if let Some(after_effect) = after_effect {
                self.execute_after_effect(&after_effect);
            }
        }

        self.process_cleanup();
        Ok(())
    }

    // This method should always be called before process_and_fill_buffer() returns
    fn process_cleanup(&mut self) {
        // Clear after effect queue
        for after_effect in self.after_effects.iter_mut() {
            after_effect.take();
        }
        trace!("{:?}", self.after_effects);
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

        let mut force_set_playhead: Option<i64> = None;

        match self.state.reverse {
            // Play track in normal play direction
            false => {
                // Fill the temp buffer with the next frame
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

                if let Some(LoopState {
                    start,
                    end,
                    enabled,
                }) = self.state.looping
                {
                    if enabled && position > start && position <= end {
                        // Looping is enabled & and playhead position is inside the loop.
                        // This means we need might need to wrap the loop
                        let count_samples_wrapped = position + input_frames_next as i64 - end;
                        if count_samples_wrapped > 0 {
                            // Yes we have to
                            let temp_loop_start_index =
                                input_frames_next - count_samples_wrapped as usize;
                            let temp_loop_end_index = input_frames_next;

                            let samples_loop_start_index = start as usize;
                            let samples_loop_end_index = (start + count_samples_wrapped) as usize;

                            // Stitch the wrapped loop on top of the previous filled buffer
                            self.temp_buffer_a_left[temp_loop_start_index..temp_loop_end_index]
                                .clone_from_slice(
                                    &samples.samples[0]
                                        [samples_loop_start_index..samples_loop_end_index],
                                );
                            self.temp_buffer_a_left[temp_loop_start_index..temp_loop_end_index]
                                .clone_from_slice(
                                    &samples.samples[1]
                                        [samples_loop_start_index..samples_loop_end_index],
                                );

                            // Force set the playhead position so that the next process call
                            // continues from the end of our wrapping
                            force_set_playhead = Some((samples_loop_end_index + 1) as i64);

                            // Ramp down this buffer
                            self.ramping = Some(Ramping::Down);

                            // Ramp up the next buffer
                            self.add_after_effect(AfterEffect::SetRamping(Ramping::Up))
                        }
                    }
                }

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
                self.state.playhead_samples = match force_set_playhead {
                    Some(playhead) => playhead,
                    None => self.state.playhead_samples + count_input_samples as i64,
                };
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

    // Add an after effect to the after effects queue
    fn add_after_effect(&mut self, effect: AfterEffect) {
        // Find first free slot
        for queue_pos in self.after_effects.iter_mut() {
            if queue_pos.is_none() {
                *queue_pos = Some(effect);
                return;
            }
        }
        panic!(
            "After effect queue is already full! {:?}",
            self.after_effects
        );
    }

    // Executes an after effect
    fn execute_after_effect(&mut self, effect: &AfterEffect) {
        match effect {
            // Stop happens always with one full buffer delay
            // So that we can propery ramp out
            AfterEffect::SetPlay(play) => {
                self.state.play = *play;
            }
            AfterEffect::SetPlayposition(play_position) => {
                self.state.playhead_samples = *play_position;
            }
            AfterEffect::SetRamping(ramping) => {
                self.ramping = Some(*ramping);
            }
            AfterEffect::SetCuePosition(cue_position) => self.state.cue_pos = *cue_position,
            AfterEffect::SetCue(cue) => self.state.cue = *cue,
            AfterEffect::SetLoopState(loop_state) => self.state.looping = *loop_state,
            AfterEffect::SetIsNudging(is_nudging) => self.is_nudging = *is_nudging,
        }
    }

    // Update the tempo in state and resampler
    pub fn set_tempo(&mut self, tempo: f32) {
        self.state.tempo = tempo;
        self.resampler.set_tempo(self.state.tempo);
    }

    pub fn action(&mut self, action: PlayerAction) {
        debug!("Processing {:?}", action);
        match action {
            PlayerAction::Seek(position) => {
                let sample_rate = match self.state.file_info {
                    Some(file_info) => file_info.sample_rate,
                    None => {
                        error!("No file loaded yet!");
                        return;
                    }
                };

                match position {
                    Position::Absolute(position) => {
                        self.state.playhead_samples = position.to_sample(sample_rate);
                    }
                    Position::Relative(position) => {
                        self.state.playhead_samples += position.to_sample(sample_rate);
                    }
                }
            }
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

                // Make sure we properly ramp next time we process_and_fill
                match play {
                    true => self.ramping = Some(Ramping::Up),
                    false => self.ramping = Some(Ramping::Down),
                }

                if play && self.state.cue {
                    // Disable cue if we are playing
                    self.state.cue = false;

                    // Also don't ramp as we are already playing
                    self.ramping = None;
                }

                match play {
                    true => {
                        self.state.play = true;
                    }
                    false => self.add_after_effect(AfterEffect::SetPlay(false)),
                };
            }
            PlayerAction::Reverse(reverse) => {
                self.state.reverse = reverse;
            }
            PlayerAction::Tempo(tempo_kind) => {
                let tempo = match tempo_kind {
                    TempoKind::Absolute(tempo_absolute) => tempo_absolute,
                    TempoKind::Relative(tempo_relative) => self.state.tempo + tempo_relative,
                };
                self.set_tempo(tempo);
            }
            PlayerAction::Load(path) => match self.sample_loader.load(path) {
                Ok(()) => {
                    self.ramping = Some(Ramping::Down);
                    self.add_after_effect(AfterEffect::SetPlayposition(0));
                    self.add_after_effect(AfterEffect::SetPlay(false));
                    self.add_after_effect(AfterEffect::SetCue(false));
                    self.add_after_effect(AfterEffect::SetCuePosition(0));
                    self.add_after_effect(AfterEffect::SetLoopState(None));
                    self.add_after_effect(AfterEffect::SetIsNudging(None))
                }
                Err(err) => {
                    error!("Failed loading file to sample loader: {:?}", err)
                }
            },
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
                    self.ramping = Some(Ramping::Up);
                    self.state.cue = true;
                    self.state.play = true;
                }
                CueKind::Release => {
                    match self.state.cue {
                        true => {
                            // Reset play position to cue position
                            self.state.cue = false;

                            self.ramping = Some(Ramping::Down);
                            self.add_after_effect(AfterEffect::SetPlay(false));
                            self.add_after_effect(AfterEffect::SetPlayposition(self.state.cue_pos));
                        }
                        false => {
                            // Nothing to do
                        }
                    }
                }
                CueKind::Reset => match self.state.play {
                    true => {
                        self.state.cue = false;
                        self.ramping = Some(Ramping::Down);

                        self.add_after_effect(AfterEffect::SetPlayposition(self.state.cue_pos));
                        self.add_after_effect(AfterEffect::SetRamping(Ramping::Up))
                    }
                    false => {
                        self.state.playhead_samples = self.state.cue_pos;
                        self.state.cue = false;
                    }
                },
            },
            PlayerAction::Nudge(nudge_kind) => match nudge_kind {
                NudgeKind::Enable {
                    direction,
                    tempo_playing,
                    tempo_paused,
                } => {
                    // Make sure that we are not nudging already
                    if self.is_nudging.is_some() {
                        error!("We are already nudging!");
                        return;
                    }

                    // Backup current parameters that we might affect
                    let backup_tempo = self.state.tempo;
                    let backup_play = self.state.play;
                    let backup_reverse = self.state.reverse;
                    self.is_nudging = Some(Nudging {
                        backup_tempo,
                        backup_play,
                        backup_reverse,
                    });

                    let tempo = if self.state.play {
                        // Calculate tempo
                        let relative_tempo = match direction {
                            Direction::Forward => 1.0 + tempo_playing,
                            Direction::Backward => 1.0 - tempo_playing,
                        };

                        self.state.tempo * relative_tempo
                    } else {
                        self.state.reverse = direction.to_reverse();

                        self.state.play = true;

                        // Enable ramping to prevent clicks
                        self.ramping = Some(Ramping::Up);

                        // Calculate tempo
                        let relative_tempo = 1.0 - tempo_paused;
                        self.state.tempo * relative_tempo
                    };

                    self.set_tempo(tempo);
                }
                NudgeKind::Disable => {
                    if let Some(Nudging {
                        backup_tempo,
                        backup_play,
                        backup_reverse,
                    }) = self.is_nudging.take()
                    {
                        if !backup_play {
                            self.ramping = Some(Ramping::Down);
                            self.add_after_effect(AfterEffect::SetPlay(false));
                        }
                        self.state.reverse = backup_reverse;

                        self.set_tempo(backup_tempo);
                    }
                }
            },
            PlayerAction::Loop(loop_kind) => match loop_kind {
                LoopKind::Set(set_kind) => {
                    let sample_rate = match self.state.file_info {
                        Some(file_info) => file_info.sample_rate,
                        None => {
                            error!("Cannot set loop size as no file is loaded yet!");
                            return;
                        }
                    };
                    match set_kind {
                        SetKind::Absolute {
                            position,
                            length,
                            enabled,
                        } => {
                            let start = position.to_sample(sample_rate);
                            let end = start + length.to_sample(sample_rate);
                            self.state.looping = Some(LoopState {
                                start,
                                end,
                                enabled,
                            })
                        }
                        SetKind::Relative { length, enabled } => {
                            let start = self.state.playhead_samples;
                            let end = start + length.to_sample(sample_rate);
                            self.state.looping = Some(LoopState {
                                start,
                                end,
                                enabled,
                            })
                        }
                    }
                }
                LoopKind::Enable(enable) => match self.state.looping.as_mut() {
                    Some(loop_state) => {
                        if let Some(enable) = enable {
                            loop_state.enabled = enable
                        } else {
                            // Passing None means invert
                            loop_state.enabled = !loop_state.enabled
                        }
                    }
                    None => {
                        error!("No loop set so can't enable!");
                        return;
                    }
                },
                LoopKind::Resize(resize_kind) => match self.state.looping.as_mut() {
                    Some(loop_state) => match resize_kind {
                        // TODO: Reposition playhead
                        ResizeKind::Multiply(multiplier) => {
                            let length = (loop_state.end - loop_state.start) as f64 * multiplier;
                            loop_state.end = loop_state.start + length as i64;
                        }
                        ResizeKind::Length(length) => {
                            let sample_rate = match self.state.file_info {
                                Some(file_info) => file_info.sample_rate,
                                None => {
                                    error!("No file loaded yet!");
                                    return;
                                }
                            };

                            loop_state.end = loop_state.start + length.to_sample(sample_rate);
                        }
                    },
                    None => {
                        error!("No loop set so can't resize!");
                        return;
                    }
                },
                LoopKind::Move(move_by) => match self.state.looping.as_mut() {
                    Some(loop_state) => {
                        let sample_rate = match self.state.file_info {
                            Some(file_info) => file_info.sample_rate,
                            None => {
                                error!("No file loaded yet so can't move!");
                                return;
                            }
                        };
                        let move_by_samples = move_by.to_sample(sample_rate);
                        loop_state.start += move_by_samples;
                        loop_state.end += move_by_samples;
                        // TODO: Reposition playhead
                    }
                    None => {
                        error!("No loop set so can't move!");
                        return;
                    }
                },
            },
            _ => todo!(),
        }
    }
}
