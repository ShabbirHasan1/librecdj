use crate::{state::FileInfo, Player};

#[derive(Debug)]
pub enum Unit {
    Beat(f32, usize),
    Sample(i64),
    Time(f32),
}

impl Unit {
    pub fn to_sample(&self, sample_rate: usize) -> i64 {
        match self {
            Unit::Beat(beat, bpm) => {
                let one_beat_in_samples = sample_rate as f32 / *bpm as f32;
                (*beat * one_beat_in_samples) as i64
            }
            Unit::Sample(sample) => *sample,
            Unit::Time(time) => (*time * sample_rate as f32) as i64,
        }
    }
}

#[derive(Debug)]
pub enum Position {
    Absolute(Unit),
    Relative(Unit),
}

impl Position {
    pub fn from_absolute_beats(beat: f32, bpm: usize) -> Self {
        Self::Absolute(Unit::Beat(beat, bpm))
    }
    pub fn from_relative_beats(beat: f32, bpm: usize) -> Self {
        Self::Relative(Unit::Beat(beat, bpm))
    }
    pub fn from_absolute_sample(sample: i64) -> Self {
        Self::Absolute(Unit::Sample(sample))
    }
    pub fn from_relative_sample(sample: i64) -> Self {
        Self::Relative(Unit::Sample(sample))
    }
}

#[derive(Debug)]
pub enum CueKind {
    /// This will set cue position and cue play the track
    Press,
    /// This will jump back to cue position if deck is not playing
    Release,
    /// Reset playhead to set cue position and always play
    Reset,
}

#[derive(Debug)]
pub enum TempoKind {
    Absolute(f32),
    Relative(f32),
}

#[derive(Debug)]
pub enum PlayerAction {
    Seek(Position),
    Loop(Unit, Option<Position>),
    Cue(CueKind, Option<Unit>),
    Reverse(bool),
    Slip(bool, Option<Unit>),
    /// Play Deck. First parameter overwrites play state. True for playing, false for paused. None for inverting.
    Play(Option<bool>, Option<Unit>),
    Tempo(TempoKind),
    Load(String),
}
