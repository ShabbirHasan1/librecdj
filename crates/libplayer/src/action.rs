use crate::Player;

#[derive(Debug, Copy, Clone)]
pub enum Unit {
    Beat { bpm: f32, beat: f32 },
    Sample(i64),
    Time(f32),
}

impl Unit {
    pub fn to_sample(&self, sample_rate: usize) -> i64 {
        match self {
            Unit::Beat { beat, bpm } => {
                let one_beat_in_samples = sample_rate as f32 * 60.0 / *bpm as f32;
                (*beat * one_beat_in_samples) as i64
            }
            Unit::Sample(sample) => *sample,
            Unit::Time(time) => (*time * sample_rate as f32) as i64,
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub enum Position {
    Absolute(Unit),
    Relative(Unit),
}

impl Position {
    pub fn from_absolute_beats(beat: f32, bpm: f32) -> Self {
        Self::Absolute(Unit::Beat { beat, bpm })
    }
    pub fn from_relative_beats(beat: f32, bpm: f32) -> Self {
        Self::Relative(Unit::Beat { beat, bpm })
    }
    pub fn from_absolute_sample(sample: i64) -> Self {
        Self::Absolute(Unit::Sample(sample))
    }
    pub fn from_relative_sample(sample: i64) -> Self {
        Self::Relative(Unit::Sample(sample))
    }
}

#[derive(Debug, Clone)]
pub enum CueKind {
    /// This will set cue position and cue play the track
    Press,
    /// This will jump back to cue position if deck is not playing
    Release,
    /// Reset playhead to set cue position and always play
    Reset,
}

#[derive(Debug, Clone)]
pub enum TempoKind {
    Absolute(Tempo),
    Relative(Tempo),

    Percent(Tempo),
}

pub type Tempo = f32;

#[derive(Debug, Clone)]
pub enum NudgeKind {
    Enable {
        direction: Direction,
        tempo_playing: Tempo,
        tempo_paused: Tempo,
    },
    Disable,
}

#[derive(Clone, Debug, Default, Copy)]
pub enum Direction {
    #[default]
    Forward,
    Backward,
}

impl Direction {
    pub fn to_reverse(&self) -> bool {
        if let Self::Backward = self {
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone)]
pub enum ResizeKind {
    Multiply(f64),
    Length(Unit),
}

#[derive(Debug, Clone)]
pub enum SetKind {
    Absolute {
        position: Unit,
        length: Unit,
        enabled: bool,
    },
    Relative {
        length: Unit,
        enabled: bool,
    },
}

#[derive(Debug, Clone)]
pub enum LoopKind {
    Set(SetKind),
    Resize(ResizeKind),
    Enable(Option<bool>),
    Move(Unit),
}

#[derive(Debug, Clone)]
pub enum PlayerAction {
    Seek(Position),
    Cue(CueKind, Option<Unit>),
    Reverse(bool),
    Slip(bool, Option<Unit>),
    /// Play Deck.
    /// First parameter overwrites play state. True for playing, false for paused. None for inverting.
    /// Second parameter is for setting a position to play from.
    Play(Option<bool>, Option<Unit>),
    Tempo(TempoKind),
    Load {
        path: String,
        play: Option<bool>,
    },
    Nudge(NudgeKind),
    Loop(LoopKind),
}
