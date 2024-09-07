use libmetadata::Metadata;

use crate::{
    state::PlayerStateMetadata,
    units::{Position, Unit},
};

/// Different ways to modify the [`crate::Player`]
#[derive(Debug, Clone)]
pub enum PlayerAction {
    /// Move/Seek the playhead to a specific position
    Seek(Position),

    /// BeatSize is an alternative to Move/Seek with a settable size (beat_size)
    /// which can optionally jump with the loop. This is similar to beat jump on
    /// Traktor controllers.
    BeatSize(BeatSizeKind),

    /// Cue the track
    Cue(CueKind, Option<Unit>),
    /// Put the player into reverse mode. This will make it play backwards.
    Reverse(bool),
    /// Set slip mode. When turned on this saves the current player state and
    /// when disabled returns to that. You can do cool DJ effects with this.
    Slip(bool, Option<Unit>),
    /// Put into play mode
    Play(
        /// Some(true) for playing, Some(false) for pausing, None for inverting.
        Option<bool>,
        /// Set to some position to play from. None for keeping current position.
        Option<Unit>,
    ),
    /// Change the tempo
    Tempo(TempoKind),
    /// Load a file into this player
    Load {
        /// Path to file
        // TODO: Shall this be a [`std::path::Path`] ?
        path: String,
        /// Set to Some(true) to play immediatly after loaded
        play: Option<bool>,
    },
    Nudge(NudgeKind),
    Loop(LoopKind),
    JogWheel(JogWheelKind),
    SetMetadata(PlayerStateMetadata),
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
    /// Set absolute tempo
    Absolute(Tempo),
    /// Add or substract relative to the current tempo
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
    pub fn is_reverse(&self) -> bool {
        matches!(self, Self::Backward)
    }

    pub fn from_bool(is_forward: bool) -> Self {
        match is_forward {
            true => Direction::Forward,
            false => Direction::Backward,
        }
    }

    pub fn to_single_beat_f32(&self) -> f32 {
        match self {
            Direction::Forward => 1.0,
            Direction::Backward => -1.0,
        }
    }
}

macro_rules! implement_to_sign {
    ($fn_name:tt, $type:tt) => {
        impl Direction {
            pub fn $fn_name(&self) -> $type {
                match self {
                    Direction::Forward => 1 as $type,
                    Direction::Backward => -1 as $type,
                }
            }
        }
    };
}
implement_to_sign!(to_sign_f32, f32);
implement_to_sign!(to_sign_f64, f64);
implement_to_sign!(to_sign_i32, i32);
implement_to_sign!(to_sign_i64, i64);

#[derive(Debug, Clone)]
pub enum ResizeKind {
    Multiply(f64),
    Length(Unit),
}
impl ResizeKind {
    pub fn double() -> Self {
        Self::Multiply(2.0)
    }
    pub fn halve() -> Self {
        Self::Multiply(0.5)
    }
}

// TODO: Rename to LoopSetKind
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
    Remove,
}

#[derive(Debug, Clone)]
pub enum LoopKind {
    Set(SetKind),
    Resize(ResizeKind),
    Enable(Option<bool>),
    Move(Unit),
}

#[derive(Debug, Clone)]
pub enum JogWheelKind {
    Scratching(bool),
    Tick {
        tick: i64,
        intervals_per_rev: i64,
        ticks_per_second: f32,
        rpm: f32,
    },
}

#[derive(Debug, Clone)]
pub enum BeatSizeKind {
    Jump {
        direction: Direction,
        with_loop: bool,
    },
    SetLoop(Direction),
    Resize(ResizeKind),
}
