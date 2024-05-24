use std::time::{Duration, Instant};

use crate::midimapping::{
    midi_mapping::{Action::Player, MidiMappingState, SendAction, SendMidi},
    Midi, MidiMapping,
};
use libplayer::{CueKind, PlayerAction};
use num_derive::{FromPrimitive, ToPrimitive};
use num_traits::{FromPrimitive, Saturating, ToPrimitive};
pub const MIDI_STATUS_CC: u8 = 0xB;

const DB_LED_REFRESH_RATE: Duration = Duration::from_millis(1000 / 8);

#[derive(Debug, PartialEq, FromPrimitive, ToPrimitive)]
pub enum MidiNote {
    Cue = 0x42,
    Play = 0x43,
}
impl TryFrom<u8> for MidiNote {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_u8(value).ok_or("Not a MidiNote".to_string())
    }
}

pub struct ScratchEngine {
    intervals_per_rev: i32,
    rpm: f32,
    alpha: f32,
    beta: f32,
    ramp: bool,

    is_scratching: bool,
}

impl ScratchEngine {
    pub fn new(intervals_per_rev: i32, rpm: f32, alpha: f32, beta: f32, ramp: bool) -> Self {
        Self {
            intervals_per_rev,
            rpm,
            alpha,
            beta,
            ramp,

            is_scratching: false,
        }
    }

    pub fn set_scratching(&mut self, is_scratching: bool) {
        self.is_scratching = is_scratching;
    }

    pub fn scratching(&self) -> bool {
        self.is_scratching
    }

    pub fn tick(&mut self, interval: i32) {
        todo!()
    }

    /// Return the relative tempo change
    pub fn process(&mut self) -> f32 {
        todo!()
    }
}

pub struct DenonSC2000 {
    last_db_led_update: Instant,
    max_db: [f32; 11],
}

impl DenonSC2000 {
    pub fn new() -> Self {
        Self {
            last_db_led_update: Instant::now(),
            max_db: [-70.0; 11],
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
        let status = midi.status();
        // let channel: MidiChannel = midi.channel().try_into()?;
        let note: MidiNote = midi.note().try_into()?;
        let value = midi.value();
        let value_normalized = midi.value_normalized();
        let channel = (midi.channel().saturating_sub(1)) as usize;
        let is_press = value == 64;
        match note {
            MidiNote::Cue => send_action(Player(
                channel,
                PlayerAction::Cue(
                    match is_press {
                        true => CueKind::Press,
                        false => CueKind::Release,
                    },
                    None,
                ),
            )),
            MidiNote::Play if is_press => {
                send_action(Player(channel, PlayerAction::Play(None, None)))
            }
            _ => (),
        }

        Ok(())
    }

    fn on_process<'a>(
        &mut self,
        state: &'a MidiMappingState,
        send_action: SendAction<'a>,
        send_midi: SendMidi<'_>,
    ) {
        ()
    }
}
