use std::time::Duration;

use rtrb::{PopError, Producer};

use crate::HHMMSS;

#[derive(Debug)]
pub enum PlayerAction {
    JumpTo(i64),
    ChangeTempo(f32),
    ChangeDirection(Direction),
    ChangePlayMode(PlayMode),
    Load(String),
}

#[derive(Clone, Debug, Default, Copy)]
pub enum Direction {
    #[default]
    Forward,
    Backward,
}

#[derive(Clone, Debug, Default, PartialEq, Copy)]
pub enum PlayMode {
    #[default]
    Play,
    Stop,
    Cue,
}

#[derive(Clone, Debug, Default, Copy)]
pub struct FileInfo {
    /// Sample Rate of file
    pub sample_rate: u32,
    /// Total count of samples
    pub count_samples: usize,
}

#[derive(Clone, Debug, Default, Copy)]
pub struct PlayerState {
    pub file_info: Option<FileInfo>,
    /// Current playhead position (in samples)
    pub position_samples: i64,

    /// Tempo
    pub tempo: f32,

    /// Direction
    pub direction: Direction,

    pub play_mode: PlayMode,
}

impl PlayerState {
    /// Helper that calculates the [`std::time::Duration`] from a sample pos (and current sample rate)
    fn _sample_pos_into_duration(&self, sample_pos: i64) -> Position {
        if let Some(file_info) = &self.file_info {
            return Position::new(sample_pos, file_info.sample_rate as f64);
        }
        Position::new_failed()
    }
    /// Returns the total [`Duration`] of this audio file
    pub fn position(&self) -> Position {
        self._sample_pos_into_duration(self.position_samples)
    }
    /// Returns the total [`Duration`] of this audio file
    pub fn total(&self) -> Position {
        if let Some(file_info) = &self.file_info {
            return self._sample_pos_into_duration(file_info.count_samples as i64);
        }
        Position::new_failed()
    }
}

pub struct PlayerStateReceiver {
    pub state: PlayerState,
    state_receiver: rtrb::Consumer<PlayerState>,
}

impl PlayerStateReceiver {
    pub fn new(state_receiver: rtrb::Consumer<PlayerState>) -> Self {
        Self {
            state: Default::default(),
            state_receiver,
        }
    }
    pub fn refresh(&mut self) -> Result<(), PopError> {
        let state = self.state_receiver.pop()?;
        self.state = state;
        Ok(())
    }
}

pub struct PlayerActionSender {
    sender: Producer<PlayerAction>,
}

impl PlayerActionSender {
    pub fn new(sender: Producer<PlayerAction>) -> Self {
        PlayerActionSender { sender }
    }
    pub fn send(&mut self, action: PlayerAction) -> Result<(), rtrb::PushError<PlayerAction>> {
        self.sender.push(action)
    }
}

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
            return format!("--");
        }
        format!(
            "{}{}",
            if self.negative { "-" } else { "+" },
            self.duration.as_hhmmss()
        )
    }
}
