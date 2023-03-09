use libplayer::{PlayMode, Player, PlayerState};

use crate::Metadata;
use crate::{jack_backend::JackNotification, read_metadata};
use std::sync::mpsc;

#[cfg(target_arch = "x86")]
use std::arch::x86::{_MM_FLUSH_ZERO_ON, _MM_SET_FLUSH_ZERO_MODE};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{_MM_FLUSH_ZERO_ON, _MM_SET_FLUSH_ZERO_MODE};

#[derive(Debug)]
pub enum GuiToAudioMessage {
    LoadFile {
        deck_index: usize,
        path: String,
    },
    PlayPauseClip {
        deck_index: usize,
        play: PlayMode,
    },
    TempoChanged {
        deck_index: usize,
        value: f32,
    },
    ClipMoved {
        deck_index: usize,
        diff_seconds: f32,
    },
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
    sample_rate: usize,
    jack_notification_rx: Option<mpsc::Receiver<JackNotification>>,

    to_gui_tx: rtrb::Producer<AudioEngineToGUIMessage>,
    from_gui_rx: rtrb::Consumer<GuiToAudioMessage>,
    playhead_frames: f32,
}

impl AudioEngine {
    pub fn new(
        to_gui_tx: rtrb::Producer<AudioEngineToGUIMessage>,
        from_gui_rx: rtrb::Consumer<GuiToAudioMessage>,
    ) -> AudioEngine {
        let mut decks = [
            Player::new().0,
            Player::new().0,
            Player::new().0,
            Player::new().0,
        ];

        AudioEngine {
            decks,
            sample_rate: 0,
            jack_notification_rx: None,
            to_gui_tx,
            from_gui_rx,
            playhead_frames: 0f32,
        }
    }

    pub fn process(
        &mut self,
        out_deck_a_l: &mut [f32],
        out_deck_a_r: &mut [f32],
        out_deck_b_l: &mut [f32],
        out_deck_b_r: &mut [f32],
        out_deck_c_l: &mut [f32],
        out_deck_c_r: &mut [f32],
        out_deck_d_l: &mut [f32],
        out_deck_d_r: &mut [f32],
        sample_rate_out: usize,
    ) {
        //assert_no_alloc::assert_no_alloc(|| {

        self.process_gui_messages();

        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            _MM_SET_FLUSH_ZERO_MODE(_MM_FLUSH_ZERO_ON);
        }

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
            states[i] = self.decks[i].state.clone();
        }

        self.to_gui_tx
            .push(AudioEngineToGUIMessage::PlayerStates(states))
            .ok();
    }

    fn process_gui_messages(&mut self) {
        while self.from_gui_rx.slots() > 0 {
            match self.from_gui_rx.pop().unwrap() {
                GuiToAudioMessage::LoadFile { deck_index, path } => {
                    let deck = self
                        .decks
                        .get_mut(deck_index)
                        .expect("Tried to load a clip to a deck that does not exist.");

                    let metadata = read_metadata(&path).unwrap();
                    self.to_gui_tx
                        .push(AudioEngineToGUIMessage::MetadataChanged(
                            deck_index, metadata,
                        ))
                        .expect("GUI to audio channel full!");

                    deck.load(path);
                }
                GuiToAudioMessage::PlayPauseClip { deck_index, .. } => {
                    let deck = self
                        .decks
                        .get_mut(deck_index)
                        .expect("Tried to load a clip to a deck that does not exist.");
                    let play = if deck.state.play_mode == PlayMode::Play {
                        PlayMode::Stop
                    } else {
                        PlayMode::Play
                    };
                    deck.change_play_mode(play);
                }
                GuiToAudioMessage::TempoChanged { deck_index, value } => {
                    let deck = self
                        .decks
                        .get_mut(deck_index)
                        .expect("Tried to set volume of a deck that does not exist.");
                    let absolute_value = deck.state.tempo + value;
                    deck.change_tempo(absolute_value);
                }
                GuiToAudioMessage::ClipMoved {
                    deck_index,
                    diff_seconds,
                } => {
                    let deck = self
                        .decks
                        .get_mut(deck_index)
                        .expect("Tried to move a clip on a deck that does not exist.");

                    if let Some(file_info) = deck.state.file_info {
                        let diff_samples = (diff_seconds * file_info.sample_rate as f32) as i64;
                        let pos_samples = deck.state.position_samples + diff_samples;

                        deck.seek_absolute(pos_samples);
                    }
                }
            }
        }
    }
}
