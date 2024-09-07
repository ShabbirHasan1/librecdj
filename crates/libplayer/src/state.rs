use std::time::Duration;

use crate::{Beats, Bpm, SampleRate, Samples, Seconds, HHMMSS};

#[derive(Clone, Debug, Default, Copy)]
pub struct FileInfo {
    /// Sample Rate of file
    pub sample_rate: usize,
    /// Total count of samples
    pub count_samples: usize,
}

impl FileInfo {
    pub fn sample_rate(&self) -> SampleRate {
        SampleRate(self.sample_rate)
    }

    pub fn total_samples(&self) -> Samples {
        Samples(self.count_samples as f32)
    }
}

#[derive(Clone, Debug, Default, Copy)]
pub struct LoopState {
    /// Start position of loop in samples. Relative to file sample rate.
    pub start: i64,
    /// End position of loop in samples. Relative to file sample rate.
    pub end: i64,
    /// Is this loop enabled?
    pub enabled: bool,
}

impl LoopState {
    /// Return the length of this loop in [`Samples`]
    /// Loops are always at File Sample Rate
    pub fn duration(&self) -> Samples {
        Samples((self.end - self.start) as f32)
    }

    pub fn is_playhead_in_loop(&self, playhead_samples: i64) -> bool {
        playhead_samples >= self.start && playhead_samples <= self.end
    }
}

#[derive(Clone, Debug, Default, Copy)]
pub enum PitchBendRange {
    #[default]
    FivePercent,
    SevenPercent,
    TenPercent,
    ThreePercent,
}

#[derive(Clone, Debug, Default, Copy)]
pub struct PlayerStateMetadata {
    pub bpm: Option<f32>,
}

#[derive(Clone, Debug, Default, Copy)]
pub struct PlayerState {
    pub file_info: Option<FileInfo>,
    /// Current playhead position (in samples)
    pub playhead_samples: i64,

    /// Tempo
    pub tempo: f32,

    /// JogWheel tempo
    pub jogwheel_tempo: f32,

    /// Direction
    pub reverse: bool,

    /// Are we playing?
    pub play: bool,

    /// The CUE pos, on cue release we will jump back to here
    pub cue_pos: i64,
    /// Are we cueing right now?
    pub cue: bool,

    /// loop
    pub looping: Option<LoopState>,

    /// A settable size used for beat jumping/looping
    /// TODO: Maybe there's a better name for this?
    pub beat_size: f32,

    /// PitchBend Range
    pub pitch_bend_range: PitchBendRange,

    /// Additional metadata. Right now only holds bpm
    pub metadata: PlayerStateMetadata,
}

impl PlayerState {
    /// Helper that calculates the [`std::time::Duration`] from a sample pos (and current sample rate)
    fn _sample_pos_into_duration(&self, sample_pos: i64) -> Position {
        if let Some(file_info) = &self.file_info {
            return Position::new(sample_pos, file_info.sample_rate as f64);
        }
        Position::new_failed()
    }

    pub fn playhead_samples(&self) -> i64 {
        self.playhead_samples
    }

    pub fn playhead_secs(&self) -> Option<f64> {
        Some(self.playhead_samples as f64 / self.initial_sample_rate()? as f64)
    }

    /// Returns the total [`Duration`] of this audio file
    pub fn position(&self) -> Position {
        self._sample_pos_into_duration(self.playhead_samples)
    }
    /// Returns the total [`Duration`] of this audio file
    pub fn total(&self) -> Position {
        if let Some(file_info) = &self.file_info {
            return self._sample_pos_into_duration(file_info.count_samples as i64);
        }
        Position::new_failed()
    }

    pub fn initial_bpm(&self) -> Option<Bpm> {
        self.metadata.bpm.map(Bpm)
    }

    pub fn bpm(&self) -> Option<Bpm> {
        Some(Bpm(self.initial_bpm()? * self.tempo()))
    }

    pub fn sample_rate(&self) -> Option<SampleRate> {
        SampleRate(self.file_info?.sample_rate)
    }

    pub fn playing(&self) -> bool {
        self.play
    }

    pub fn loaded(&self) -> bool {
        self.file_info.is_some()
    }

    /// Returns true if the playhead is in between the start and end of an enabled loop
    /// Or said otherwise: We are playing and looping
    pub fn is_playhead_inside_enabled_loop(&self) -> bool {
        match self.looping {
            Some(loop_state) => {
                loop_state.enabled && loop_state.is_playhead_in_loop(self.playhead_samples())
            }
            None => false,
        }
    }

    pub fn loop_length_beats(&self) -> Option<Beats> {
        let loop_state = self.looping?;

        let initial_sample_rate = self.initial_sample_rate()? as f32;
        let initial_bpm = self.initial_bpm()?;
        Some(
            loop_state
                .duration()
                .to_seconds(SampleRate(initial_sample_rate))
                .to_beats(Bpm(initial_bpm)),
        )
    }

    pub fn initial_sample_rate(&self) -> Option<SampleRate> {
        self.file_info
            .map(|file_info| SampleRate(file_info.sample_rate as f32))
    }

    pub fn tempo(&self) -> f32 {
        self.tempo
    }

    pub fn cue_position_secs(&self) -> Option<Seconds> {
        // Cue position is always at file_sample_rate
        // Therefore we can easily convert it
        self.initial_sample_rate()
            .map(|initial_sample_rate| Samples(self.cue_pos as f32).to_seconds(initial_sample_rate))
    }
}

//TODO: Move to units.rs
pub struct Position {
    negative: bool,
    duration: Duration,
    fail: bool,
}

impl Position {
    pub fn new(sample_pos: i64, rate: f64) -> Self {
        if rate == 0.0 {
            return Self {
                negative: false,
                duration: Duration::from_secs(0),
                fail: false,
            };
        }
        Self {
            negative: sample_pos < 0,
            duration: Duration::from_secs_f64(sample_pos.abs() as f64 / rate),
            fail: false,
        }
    }

    pub fn new_failed() -> Self {
        Self {
            negative: false,
            duration: Duration::from_secs_f64(0.0),
            fail: true,
        }
    }
}

impl ToString for Position {
    fn to_string(&self) -> String {
        if self.fail {
            return "--".to_string();
        }
        format!(
            "{}{}",
            if self.negative { "-" } else { "+" },
            self.duration.as_hhmmss()
        )
    }
}
