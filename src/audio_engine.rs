use libplayer::{Player, PlayerAction, PlayerState};
use tracing::debug;

use crate::read_metadata;
use crate::Metadata;

#[cfg(target_arch = "x86")]
use std::arch::x86::{_MM_FLUSH_ZERO_ON, _MM_SET_FLUSH_ZERO_MODE};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{_MM_FLUSH_ZERO_ON, _MM_SET_FLUSH_ZERO_MODE};

#[derive(Debug)]
pub enum GuiToAudioMessage {
    LoadFile {
        deck_index: usize,
        path: String,
        sync_bpm: Option<f32>,
    },
    Deck(usize, PlayerAction),
}

#[derive(Debug)]
pub enum AudioEngineToGUIMessage {
    MetadataChanged(usize, Metadata),
    PlayerStates([PlayerState; 4]),
}

/// AudioEngine is the central entry point into the audio processing code.
/// When the audio backend API (currently only JACK) requests new buffers
/// of audio to pass to the audio interface, AudioEngine is responsible for
/// telling everything that generates audio to do so, then mixing the signals
/// into buffers that get passed to the audio backend (currently only
/// JackProcessHandler).
pub struct AudioEngine {
    decks: [Player; 4],

    to_gui_tx: rtrb::Producer<AudioEngineToGUIMessage>,
    from_gui_rx: rtrb::Consumer<GuiToAudioMessage>,
}

impl AudioEngine {
    pub fn new(
        to_gui_tx: rtrb::Producer<AudioEngineToGUIMessage>,
        from_gui_rx: rtrb::Consumer<GuiToAudioMessage>,
    ) -> AudioEngine {
        let decks = [Player::new(), Player::new(), Player::new(), Player::new()];

        AudioEngine {
            decks,
            to_gui_tx,
            from_gui_rx,
        }
    }

    pub fn process(&mut self, buffers_out_interleaved: [&mut [f32]; 8], sample_rate_out: usize) {
        //assert_no_alloc::assert_no_alloc(|| {

        self.process_gui_messages();

        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            _MM_SET_FLUSH_ZERO_MODE(_MM_FLUSH_ZERO_ON);
        }

        let [out_deck_a_l, out_deck_a_r, out_deck_b_l, out_deck_b_r, out_deck_c_l, out_deck_c_r, out_deck_d_l, out_deck_d_r] =
            buffers_out_interleaved;

        self.decks[0]
            .proceed_and_fill_buffer(out_deck_a_l, out_deck_a_r, sample_rate_out)
            .expect("failed");
        self.decks[1]
            .proceed_and_fill_buffer(out_deck_b_l, out_deck_b_r, sample_rate_out)
            .expect("failed");
        self.decks[2]
            .proceed_and_fill_buffer(out_deck_c_l, out_deck_c_r, sample_rate_out)
            .expect("failed");
        self.decks[3]
            .proceed_and_fill_buffer(out_deck_d_l, out_deck_d_r, sample_rate_out)
            .expect("failed");

        let mut states = [
            PlayerState::default(),
            PlayerState::default(),
            PlayerState::default(),
            PlayerState::default(),
        ];

        for i in 0..4 {
            states[i] = self.decks[i].state;
        }

        //debug!("player0 state: {:?}", states[0]);

        self.to_gui_tx
            .push(AudioEngineToGUIMessage::PlayerStates(states))
            .ok();
    }

    fn process_gui_messages(&mut self) {
        while self.from_gui_rx.slots() > 0 {
            match self.from_gui_rx.pop().unwrap() {
                GuiToAudioMessage::LoadFile {
                    deck_index,
                    path,
                    sync_bpm,
                } => {
                    let deck = self
                        .decks
                        .get_mut(deck_index)
                        .expect("Tried to load a clip to a deck that does not exist.");

                    let metadata = read_metadata(&path).unwrap();
                    let mut tempo = 1.0;
                    if metadata.bpm > 0.0 {
                        if let Some(sync_bpm) = sync_bpm {
                            tempo = calculate_tempo_to_match_bpm(metadata.bpm, sync_bpm);
                        }
                    }

                    self.to_gui_tx
                        .push(AudioEngineToGUIMessage::MetadataChanged(
                            deck_index, metadata,
                        ))
                        .expect("GUI to audio channel full!");

                    deck.action(PlayerAction::Load(path));
                    deck.action(PlayerAction::Tempo(libplayer::TempoKind::Absolute(tempo)));
                }
                GuiToAudioMessage::Deck(deck_index, player_action) => {
                    let deck = self
                        .decks
                        .get_mut(deck_index)
                        .expect("Tried to move a clip on a deck that does not exist.");
                    deck.action(player_action);
                }
            }
        }
    }
}

fn calculate_tempo_to_match_bpm(original_bpm: f32, target_bpm: f32) -> f32 {
    target_bpm / original_bpm
}

fn get_main_bpm(bpms: &Vec<f32>) -> Option<f32> {
    let mut counters: Vec<(f32, usize)> = vec![];

    for bpm in bpms.into_iter() {
        // We only want and need a precision of 2 decimal places
        let bpm = (bpm * 100.0).round();

        if counters.is_empty() {
            counters.push((bpm, 1));
            continue;
        }

        if let Some(position) = counters.iter().position(|c| c.0 == bpm) {
            counters[position].1 += 1;
        } else {
            counters.push((bpm, 1));
        }
    }

    counters.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

    if let Some((bpm, _count)) = counters.last() {
        // Get the 2 decimal places back
        let bpm = *bpm / 100.0;
        return Some(bpm);
    }

    None
}

#[cfg(test)]
mod tests {
    use crate::audio_engine::{calculate_tempo_to_match_bpm, get_main_bpm};

    #[test]
    fn test_calculate_tempo_to_match_bpm() {
        assert_eq!(calculate_tempo_to_match_bpm(100.0, 200.0), 2.0);
        assert_eq!(calculate_tempo_to_match_bpm(100.0, 50.0), 0.5);
    }

    #[test]
    fn test_get_main_bpm() {
        assert_eq!(get_main_bpm(&vec![142.0, 142.0, 83.4]), Some(142.0));
        assert_eq!(get_main_bpm(&vec![142.40001, 142.4001, 83.4]), Some(142.40));
    }
}
