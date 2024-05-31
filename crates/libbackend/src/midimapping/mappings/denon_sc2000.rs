use std::time::{Duration, Instant};

use crate::midimapping::{
    midi_mapping::{Action::Player, MidiMappingState, SendAction, SendMidi},
    Midi, MidiMapping,
};
use libplayer::{CueKind, Direction, PlayerAction};
use num_derive::{FromPrimitive, ToPrimitive};
use num_traits::{FromPrimitive, Saturating, ToPrimitive};
use tracing::debug;
pub const MIDI_STATUS_CC: u8 = 0xB;

const DB_LED_REFRESH_RATE: Duration = Duration::from_millis(1000 / 8);

#[derive(Debug, PartialEq, FromPrimitive, ToPrimitive)]
pub enum MidiNote {
    Cue = 0x42,
    Play = 0x43,
    JogWheel = 0x51,
}
impl TryFrom<u8> for MidiNote {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_u8(value).ok_or("Not a MidiNote".to_string())
    }
}

// This is a simple alpha-beta filter. It follows the example from Wikipedia
// closely: http://en.wikipedia.org/wiki/Alpha_beta_filter
//
// Given an initial position and velocity, learning parameters alpha and beta,
// and a series of input observations of the distance travelled, the filter
// predicts the real position and velocity.
//
// This is essentially just a C++ version of xwax's pitch.h,
// which is Copyright (C) 2010 Mark Hills <mark@pogo.org.uk>
pub struct AlphaBetaFilter {
    initialized: bool,
    dt: f32,
    x: f32,
    v: f32,
    alpha: f32,
    beta: f32,
}

impl AlphaBetaFilter {
    // Prepare the filter for observations every dt seconds. Default filter
    // values were concluded experimentally for time code vinyl.
    // Defaults:
    // double alpha = 1.0/512, double beta = (1.0/512)/1024
    pub fn new(dt: f32, v: f32, alpha: f32, beta: f32) -> Self {
        Self {
            initialized: true,
            dt,
            x: 0.0,
            v,
            alpha,
            beta,
        }
    }

    pub fn observation(&mut self, dx: f32) {
        if !self.initialized {
            return;
        }

        let predicted_x = self.x * self.v * self.dt;
        let predicted_v = self.v;
        let residual_x = dx - predicted_x;

        self.x = predicted_x + residual_x * self.alpha;
        self.v = predicted_v + residual_x * self.beta / self.dt;

        self.x -= dx;
    }

    pub fn predicted_velocity(&self) -> f32 {
        self.v
    }

    pub fn predicted_position(&self) -> f32 {
        self.x
    }

    pub fn reset(&mut self) {
        self.x = 0.0;
    }
}

pub struct ScratchEngine {
    intervals_per_rev: i32,
    rpm: f32,
    filter: AlphaBetaFilter,
    ramp: bool,

    dx: f32,
    ramp_factor: f32,

    received_tick: bool,
    direction_forward: bool,
    is_scratching: bool,
    last_tempo: f32,

    interval_collector: i32,
}

impl ScratchEngine {
    pub fn new(intervals_per_rev: i32, rpm: f32, alpha: f32, beta: f32, ramp: bool) -> Self {
        let intervals_per_second = (rpm * intervals_per_rev as f32) / 60.0;
        let dx = 1.0 / intervals_per_second;
        let ramp_factor = 0.001;

        Self {
            intervals_per_rev,
            rpm,
            filter: AlphaBetaFilter::new(1.0 / 1000.0, 0.0, alpha, beta),
            ramp,

            dx,
            ramp_factor,

            received_tick: false,
            direction_forward: true,
            is_scratching: false,
            last_tempo: 0.0,
            interval_collector: 0,
        }
    }

    pub fn set_scratching(&mut self, is_scratching: bool) {
        self.is_scratching = is_scratching;
    }

    pub fn scratching(&self) -> bool {
        self.is_scratching
    }

    pub fn tick(&mut self, interval: i32) {
        self.direction_forward = true;
        self.interval_collector = interval.abs();
        self.received_tick = true;
    }

    /// Return the relative tempo change
    pub fn process(&mut self) -> Option<(bool, f32)> {
        if self.received_tick == true {
            self.filter
                .observation(self.dx * self.interval_collector as f32);
            self.received_tick = false;
            let relative_tempo_change = self.filter.predicted_velocity();
            self.last_tempo = relative_tempo_change;
            self.interval_collector = 0;

            debug!("relative_tempo_change={relative_tempo_change}");
            return Some((self.direction_forward, self.last_tempo));
        } else if self.last_tempo != 0.0 {
            self.filter.observation(0.0);
            let relative_tempo_change = self.filter.predicted_velocity();
            let relative_tempo_change = if relative_tempo_change <= 0.0001 {
                0.0
            } else {
                relative_tempo_change
            };
            self.last_tempo = relative_tempo_change;
            self.direction_forward = true;
            Some((true, self.last_tempo))
        } else {
            None
        }
    }
}

pub struct DenonSC2000 {
    last_db_led_update: Instant,
    max_db: [f32; 11],
    scratch_engine: ScratchEngine,
    active_deck: usize,
}

impl DenonSC2000 {
    pub fn new() -> Self {
        Self {
            last_db_led_update: Instant::now(),
            max_db: [-70.0; 11],
            scratch_engine: ScratchEngine::new(
                2048,
                33.333,
                1.0 / 512.0,
                (1.0 / 512.0) / 1024.0,
                true,
            ),
            active_deck: 0,
        }
    }
}

impl MidiMapping for DenonSC2000 {
    fn name(&self) -> String {
        "DN-SC2000".into()
    }

    fn on_midi_in<'a>(
        &mut self,
        state: &'a MidiMappingState,
        send_action: SendAction<'a>,
        send_midi: SendMidi<'a>,
        midi: Midi,
    ) -> Result<(), String> {
        let time = midi.time;
        let status = midi.status();
        // let channel: MidiChannel = midi.channel().try_into()?;
        let value = midi.value();
        let value_normalized = midi.value_normalized();
        let channel = (midi.channel().saturating_sub(1)) as usize;
        let is_press = value == 64;
        self.active_deck = channel;
        match midi.note().try_into()? {
            MidiNote::Cue => send_action(Player {
                deck_index: channel,
                time,
                player_action: PlayerAction::Cue(
                    match is_press {
                        true => CueKind::Press,
                        false => CueKind::Release,
                    },
                    None,
                ),
            }),
            MidiNote::Play if is_press => send_action(Player {
                deck_index: channel,
                time,
                player_action: PlayerAction::Play(None, None),
            }),
            MidiNote::JogWheel => {
                let interval = (value as i32) - 64;
                self.scratch_engine.tick(interval);
            }
            _ => (),
        }

        Ok(())
    }
    fn before_process<'a>(
        &mut self,
        state: &'a MidiMappingState,
        send_action: SendAction<'a>,
        send_midi: SendMidi<'_>,
    ) {
        if let Some((direction_forward, relative_tempo_change)) = self.scratch_engine.process() {
            send_action(Player {
                deck_index: self.active_deck,
                time: 0,
                player_action: PlayerAction::Reverse(!direction_forward),
            });
            send_action(Player {
                deck_index: self.active_deck,
                time: 0,
                player_action: PlayerAction::Tempo(libplayer::TempoKind::JogWheel(
                    relative_tempo_change,
                )),
            })
        }
    }

    fn after_process<'a>(
        &mut self,
        state: &'a MidiMappingState,
        send_action: SendAction<'a>,
        send_midi: SendMidi<'_>,
    ) {
        ()
    }
}
