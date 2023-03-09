use libplayer::{PlayMode, Player};

use crate::jack_backend::JackNotification;
use crate::Metadata;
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
    ElapsedTime(f32),
    BufferSizeChanged(usize),
    SampleRateChanged(usize),
    Playheads([f32; 4]),
    // Tempo Changed for deck with index
    TempoChanged(usize, f32),
    LengthChanged(usize, f32),
    MetadataChanged(usize, Metadata),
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

        let mut playheads = [0.0 as f32; 4];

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

        let mut playheads = [0.0; 4];
        for i in 0..4 {
            playheads[i] = match &self.decks[i].state.file_info {
                Some(file_info) => {
                    self.decks[i].state.position_samples as f32 / file_info.count_samples as f32
                }
                None => 0.0,
            };
        }
        let _ = self.to_gui_tx.push(AudioEngineToGUIMessage::ElapsedTime(
            self.playhead_frames / self.sample_rate as f32,
        ));
        let _ = self
            .to_gui_tx
            .push(AudioEngineToGUIMessage::Playheads(playheads));
        //})
    }

    fn process_gui_messages(&mut self) {
        while self.from_gui_rx.slots() > 0 {
            match self.from_gui_rx.pop().unwrap() {
                GuiToAudioMessage::LoadFile { deck_index, path } => {
                    let deck = self
                        .decks
                        .get_mut(deck_index)
                        .expect("Tried to load a clip to a deck that does not exist.");

                    deck.load(path);
                    deck.change_tempo(1.0);
                    deck.change_direction(libplayer::Direction::Forward);
                    deck.jump_to(0);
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
                    if let Some(new_tempo) = deck.change_tempo(value) {
                        self.to_gui_tx
                            .push(AudioEngineToGUIMessage::TempoChanged(deck_index, new_tempo))
                            .unwrap();
                    }
                }
                GuiToAudioMessage::ClipMoved {
                    deck_index,
                    diff_seconds,
                } => {
                    let deck = self
                        .decks
                        .get_mut(deck_index)
                        .expect("Tried to move a clip on a deck that does not exist.");
                    deck.jump_to(diff_seconds as i64);
                }
            }
        }
    }
}
