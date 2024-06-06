use libplayer::{LoopKind, PlayerAction, Position, SetKind, TempoKind, Unit};
use rtrb::{Consumer, Producer};
use std::{
    any::Any,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread::JoinHandle,
    time::Duration,
};
use tracing::{debug, error};

use crate::{
    audio_engine::{AudioEngineToGUIMessage, GuiToAudioMessage},
    library::{Library, LibraryAction, LibraryEvent},
    state::{State, WaveformMode},
};

const FROM_AUDIO_RECV_LOOP_SLEEP: Duration = Duration::from_millis(1000 / 30);

#[derive(Debug)]
pub enum BackendAction {
    SelectDeck(usize),
    WaveformMode(Option<WaveformMode>),
}

/// Start and control the backend.
/// This starts multiple threads including the audio thread.
pub struct Backend {
    stop: Arc<AtomicBool>,
    to_audio_dispatcher_thread: JoinHandle<()>,
    from_audio_dispatcher_thread: JoinHandle<()>,
    pub to_audio_mpsc_tx: crossbeam::channel::Sender<GuiToAudioMessage>,
    from_audio_mpsc_rx: crossbeam::channel::Receiver<AudioEngineToGUIMessage>,
    #[allow(dead_code)]
    from_audio_mpsc_tx: crossbeam::channel::Sender<AudioEngineToGUIMessage>,
    pub state: State,
    pub library: Library,
}

impl Backend {
    pub fn new(
        mut from_audio_rx: Consumer<AudioEngineToGUIMessage>,
        mut to_audio_tx: Producer<GuiToAudioMessage>,
    ) -> Self {
        let (to_audio_mpsc_tx, to_audio_mpsc_rx) = crossbeam::channel::bounded(2048);
        let (from_audio_mpsc_tx, from_audio_mpsc_rx) = crossbeam::channel::bounded(2048);

        let stop = Arc::new(AtomicBool::new(false));

        let cloned_stop = stop.clone();
        let to_audio_dispatcher_thread = std::thread::spawn(move || {
            debug!("to_audio_dispatcher_thread started");
            while !cloned_stop.load(Ordering::Relaxed) {
                if let Ok(to_audio_message) = to_audio_mpsc_rx.recv() {
                    to_audio_tx.push(to_audio_message).unwrap();
                }
            }
            debug!("to_audio_dispatcher_thread stopped");
        });

        let cloned_stop = stop.clone();
        let from_audio_mpsc_tx_clone = from_audio_mpsc_tx.clone();
        let from_audio_dispatcher_thread = std::thread::spawn(move || {
            debug!("from_audio_dispatcher_thread started");
            while !cloned_stop.load(Ordering::Relaxed) {
                if let Ok(message) = from_audio_rx.pop() {
                    from_audio_mpsc_tx_clone.send(message).unwrap();
                } else {
                    std::thread::sleep(FROM_AUDIO_RECV_LOOP_SLEEP);
                }
            }
            debug!("from_audio_dispatcher_thread stopped");
        });

        Self {
            stop,
            to_audio_dispatcher_thread,
            from_audio_dispatcher_thread,
            to_audio_mpsc_tx,
            from_audio_mpsc_rx,
            from_audio_mpsc_tx,
            state: State::default(),
            library: Library::new(),
        }
    }

    pub fn calculate_state(&mut self) {
        let mut state_changed = false;
        while let Ok(message) = self.from_audio_mpsc_rx.try_recv() {
            state_changed = true;
            match message {
                AudioEngineToGUIMessage::MetadataChanged(deck_index, metadata) => {
                    self.state.decks[deck_index].metadata = metadata;
                }
                AudioEngineToGUIMessage::PlayerStates(player_states) =>
                {
                    #[allow(clippy::needless_range_loop)]
                    for deck_index in 0..4 {
                        self.state.decks[deck_index].player_state = player_states[deck_index];
                    }
                }
                AudioEngineToGUIMessage::Waveform(deck_index, waveform) => {
                    debug!("Received waveform for deck {}", deck_index);
                    self.state.decks[deck_index].waveform = Some(waveform);
                }
                AudioEngineToGUIMessage::LibraryAction(library_action) => {
                    self.library_action(library_action)
                }
                AudioEngineToGUIMessage::BackendAction(backend_action) => self
                    .backend_action(backend_action)
                    .expect("Error in backend action"),
            }
        }

        self.library.update(&mut self.state.library);

        while let Some(event) = self.library.event() {
            match event {
                LibraryEvent::Load {
                    path,
                    deck_index,
                    name: _,
                    metadata,
                    play,
                } => {
                    let main_bpm = self.state.beat[4].bpm;
                    let sync_bpm = if main_bpm == 0.0 {
                        None
                    } else {
                        Some(main_bpm)
                    };
                    self.state.decks[deck_index].waveform.take();
                    self.deck_action(
                        deck_index,
                        PlayerAction::Load {
                            path: path.clone(),
                            play: Some(play),
                        },
                    );
                    self.deck_action(deck_index, PlayerAction::Play(Some(play), None));

                    if let Some(metadata) = metadata {
                        if metadata.bpm > 0.0 {
                            if let Some(sync_bpm) = sync_bpm {
                                let tempo = calculate_tempo_to_match_bpm(metadata.bpm, sync_bpm);
                                self.deck_action(
                                    deck_index,
                                    PlayerAction::Tempo(libplayer::TempoKind::Absolute(tempo)),
                                );
                            }
                        }
                        self.state.decks[deck_index].metadata = metadata;
                    }
                }
            }
        }

        if state_changed {
            //debug!("calculate_state: state_changed: {:?}", self.state);
        }
    }

    pub fn play_pause(&mut self, deck_index: usize) {
        self.to_audio_mpsc_tx
            .send(GuiToAudioMessage::Deck {
                deck_index,
                time: 0,
                player_action: PlayerAction::Play(None, None),
            })
            .expect("GUI to audio channel full!");
    }

    pub fn seek(&mut self, deck_index: usize, diff_seconds: f32) {
        self.to_audio_mpsc_tx
            .send(GuiToAudioMessage::Deck {
                deck_index,
                time: 0,
                player_action: PlayerAction::Seek(Position::Relative(Unit::Time(diff_seconds))),
            })
            .expect("GUI to audio channel full!");
    }
    pub fn tempo(&mut self, deck_index: Option<usize>, value: f32) {
        if let Some(deck_index) = deck_index {
            self.to_audio_mpsc_tx
                .send(GuiToAudioMessage::Deck {
                    deck_index,
                    time: 0,
                    player_action: PlayerAction::Tempo(TempoKind::Relative(value)),
                })
                .expect("GUI to audio channel full!");
        } else {
            self.to_audio_mpsc_tx
                .send(GuiToAudioMessage::AllDecks {
                    time: 0,

                    player_action: PlayerAction::Tempo(TempoKind::Percent(value)),
                })
                .expect("GUI to audio channel full!");
        }
    }

    pub fn deck_action(&mut self, deck_index: usize, player_action: PlayerAction) {
        if let Err(err) = self.to_audio_mpsc_tx.send(GuiToAudioMessage::Deck {
            deck_index,
            time: 0,
            player_action,
        }) {
            error!("GUI to audio channel full!");
        }
    }

    pub fn library_action(&mut self, action: LibraryAction) {
        if let Err(err) = self.library.dispatch(action) {
            error!("GUI to library channel full")
        }
    }

    pub fn backend_action(&mut self, action: BackendAction) -> Result<(), ()> {
        match action {
            BackendAction::SelectDeck(deck) => self.set_selected_deck(deck)?,
            BackendAction::WaveformMode(waveform_mode) => {
                self.state.waveform_mode = match waveform_mode {
                    Some(waveform_mode) => waveform_mode,
                    None => self.state.waveform_mode.toggle(),
                }
            }
        }
        Ok(())
    }

    pub fn jump(&mut self, deck_index: usize, beat: f32) {
        let bpm = self.state.decks[deck_index].metadata.bpm;
        if bpm > 0.0 {
            self.deck_action(
                deck_index,
                PlayerAction::Seek(Position::Relative(Unit::Beat { beat, bpm })),
            );
        }
    }

    pub fn relative_loop(&mut self, deck_index: usize, beat: f32) {
        let bpm = self.state.decks[deck_index].metadata.bpm;
        self.deck_action(
            deck_index,
            PlayerAction::Loop(LoopKind::Set(SetKind::Relative {
                length: Unit::Beat { bpm, beat },
                enabled: true,
            })),
        )
    }

    #[allow(unused)]
    pub fn stop(self) -> Result<(), Box<dyn Any + Send>> {
        self.stop.store(true, Ordering::Relaxed);
        self.to_audio_dispatcher_thread.join()?;
        self.from_audio_dispatcher_thread.join()?;
        Ok(())
    }

    pub fn sample_rate_of_deck(&self, deck_index: usize) -> Option<usize> {
        let deck = &self.state.decks[deck_index];
        deck.player_state
            .file_info
            .map(|file_info| file_info.sample_rate)
    }

    pub fn clone_deck(&mut self, from: usize, to: usize) {
        // We can't clone from the same deck to the same deck
        if from == to {
            return;
        }
        self.to_audio_mpsc_tx
            .send(GuiToAudioMessage::CloneDeck { from, to })
            .expect("Gui to audio channel full!");
        self.state.decks[to].metadata = self.state.decks[from].metadata.clone();
        self.state.decks[to].waveform = self.state.decks[from].waveform.clone();
        self.set_selected_deck(to).expect("Failed selecting deck");
    }

    pub fn set_selected_deck(&mut self, deck_index: usize) -> Result<(), ()> {
        if deck_index > self.state.decks.len() {
            return Err(());
        }
        self.state.selected_deck_index = deck_index;
        Ok(())
    }

    pub fn selected_deck(&self) -> usize {
        self.state.selected_deck_index
    }
}

fn calculate_tempo_to_match_bpm(original_bpm: f32, target_bpm: f32) -> f32 {
    target_bpm / original_bpm
}

#[cfg(test)]
mod tests {
    use crate::backend::calculate_tempo_to_match_bpm;

    #[test]
    fn test_calculate_tempo_to_match_bpm() {
        assert_eq!(calculate_tempo_to_match_bpm(100.0, 200.0), 2.0);
        assert_eq!(calculate_tempo_to_match_bpm(100.0, 50.0), 0.5);
    }
}
