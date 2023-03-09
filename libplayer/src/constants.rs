use std::time::Duration;

// TODO: Put in use again
pub const REALTIME_SLEEP_BETWEEN_EMPTY_POP: Duration = Duration::from_millis(10);
pub const FRAME_SIZE: usize = 1024;
pub const MIN_TEMPO_RATIO: f32 = 0.01;
pub const MAX_TEMPO_RATIO: f32 = 2.0;
pub const LIMIT_PROCEED_ACTION_PER_PROCEED: usize = 15;
