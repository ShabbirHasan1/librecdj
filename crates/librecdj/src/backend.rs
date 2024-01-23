use libplayer::{
    BeatPosition, LoopKind, PlayerAction, PlayerState, Position, SetKind, TempoKind, Unit,
};
use rtrb::{Consumer, Producer};
use std::any::Any;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};
use tracing::{debug, info};
use waveform::Waveform;

use crate::audio_engine::{AudioEngineToGUIMessage, GuiToAudioMessage};
use crate::library::{
    Library, LibraryAction, LibraryEvent, LibraryItem, LibraryState, M3USections,
};
use crate::metadata::Metadata;
use crate::ui::popups::jump_to_section::JumpToSectionState;
use crate::ui::popups::move_to_section::SectionItem;
use crate::ui::DeletePlaylistItemPopup;

const FROM_AUDIO_RECV_LOOP_SLEEP: Duration = Duration::from_millis(1000 / 30);

#[derive(Clone, Default, Debug)]
pub struct Deck {
    pub deck_short: char,
    pub metadata: Metadata,
    pub player_state: PlayerState,
    pub waveform: Option<Waveform>,
    pub position: bool,
}

impl Deck {
    pub fn with_deck_short(deck_short: char) -> Self {
        Deck {
            deck_short,
            ..Default::default()
        }
    }
}

#[derive(Default, Debug, PartialEq)]
pub enum Screen {
    #[default]
    Main,
    Log,
    Exit,
}

#[derive(Default, Debug, Clone, Copy)]
pub struct BeatState {
    pub bpm: f32,
}

#[derive(Debug, Clone)]
pub struct Playlist {
    pub path: String,
    pub name: String,
}

#[derive(Debug)]
pub struct AddToPlaylistState {
    pub selected: usize,

    pub items: Vec<Playlist>,
}

use crate::ui::popups::{main_menu::MainMenuState, move_to_section::MoveToSectionState};

#[derive(Debug)]
pub enum PopupState {
    AddToPlaylist(AddToPlaylistState),
    DeletePlaylistItem(DeletePlaylistItemPopup),
    MainMenu(MainMenuState),
    MoveToM3USection(MoveToSectionState),
    JumpToM3USection(JumpToSectionState),
}

impl PopupState {
    pub fn load_playlists() -> Vec<Playlist> {
        let path = Path::new("/home/kerle/Musik/Techno/Playlists");
        if let Ok(dir_items) = path.read_dir() {
            let mut playlist_items = dir_items
                .filter_map(|f| {
                    if let Ok(f) = f {
                        let name = f.file_name().to_string_lossy().into_owned();
                        let file_type = f.file_type().expect("Failed getting file type");
                        if file_type.is_file() && name.ends_with(".m3u") || name.ends_with(".m3u8")
                        {
                            let path = path.join(&name).to_string_lossy().to_string();
                            let metadata = f.metadata().expect("Failed getting metadata");
                            let modified =
                                metadata.modified().expect("Failed getting modified date");
                            return Some((Playlist { name, path }, modified));
                        }
                    }

                    None
                })
                .collect::<Vec<(Playlist, SystemTime)>>();
            playlist_items.sort_by(|(_, modified_a), (_, modified_b)| {
                modified_b
                    .partial_cmp(modified_a)
                    .expect("Failed at partial_cmp")
            });

            return playlist_items
                .into_iter()
                .map(|(playlist, _)| playlist)
                .collect();
        }

        vec![]
    }

    pub fn open_add_to_playlist() -> Option<Self> {
        Some(Self::AddToPlaylist(AddToPlaylistState {
            selected: 0,
            items: PopupState::load_playlists(),
        }))
    }

    pub fn open_move_to_section(items: &Vec<LibraryItem>, sections: &M3USections) -> Option<Self> {
        let items = sections
            .iter()
            .enumerate()
            .map(|(section_id, section_pos)| {
                let section_name = items[*section_pos].name().to_string();
                (section_name, section_id)
            })
            .collect::<Vec<SectionItem>>();
        info!("SectionItems: {:?}", items);
        Some(Self::MoveToM3USection(MoveToSectionState {
            selected: 0,
            items,
        }))
    }

    pub fn open_jump_to_section(items: &Vec<LibraryItem>, sections: &M3USections) -> Option<Self> {
        let items = sections
            .iter()
            .enumerate()
            .map(|(section_id, section_pos)| {
                let section_name = items[*section_pos].name().to_string();
                (section_name, section_id)
            })
            .collect::<Vec<SectionItem>>();
        info!("SectionItems: {:?}", items);
        Some(Self::JumpToM3USection(JumpToSectionState {
            selected: 0,
            items,
        }))
    }
}
#[derive(PartialEq, Default, Debug, Copy, Clone)]
pub enum WaveformMode {
    #[default]
    Zoom,
    Overview,
}

#[derive(Debug)]
pub struct State {
    pub sample_rate: usize,
    pub buffer_size_frames: usize,
    pub time_elapsed: f32,
    pub decks: [Deck; 4],
    pub main_bpm: Option<f32>,
    pub library: LibraryState,
    selected_deck_index: usize,

    pub screen: Screen,
    // 0 - 3 is decks, 4 is main bpm
    pub beat: [BeatState; 5],
    pub positions: [BeatPosition; 5],
    pub popup: Option<PopupState>,
    pub waveform_mode: WaveformMode,
}

impl State {
    pub fn popup_mut(&mut self) -> &mut Option<PopupState> {
        &mut self.popup
    }
}

impl Default for State {
    fn default() -> Self {
        let deck_a = Deck::with_deck_short('A');
        let deck_b = Deck::with_deck_short('B');
        let deck_c = Deck::with_deck_short('C');
        let deck_d = Deck::with_deck_short('D');
        Self {
            sample_rate: 0,
            buffer_size_frames: 0,
            time_elapsed: 0.0,
            decks: [deck_a, deck_b, deck_c, deck_d],
            main_bpm: None,
            library: LibraryState::default(),
            selected_deck_index: 0,
            screen: Screen::default(),
            beat: [BeatState::default(); 5],
            positions: [BeatPosition::default(); 5],
            popup: None,
            waveform_mode: WaveformMode::default(),
        }
    }
}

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
            .send(GuiToAudioMessage::Deck(
                deck_index,
                PlayerAction::Play(None, None),
            ))
            .expect("GUI to audio channel full!");
    }

    pub fn seek(&mut self, deck_index: usize, diff_seconds: f32) {
        self.to_audio_mpsc_tx
            .send(GuiToAudioMessage::Deck(
                deck_index,
                PlayerAction::Seek(Position::Relative(Unit::Time(diff_seconds))),
            ))
            .expect("GUI to audio channel full!");
    }
    pub fn tempo(&mut self, deck_index: Option<usize>, value: f32) {
        if let Some(deck_index) = deck_index {
            self.to_audio_mpsc_tx
                .send(GuiToAudioMessage::Deck(
                    deck_index,
                    PlayerAction::Tempo(TempoKind::Relative(value)),
                ))
                .expect("GUI to audio channel full!");
        } else {
            self.to_audio_mpsc_tx
                .send(GuiToAudioMessage::AllDecks(PlayerAction::Tempo(
                    TempoKind::Percent(value),
                )))
                .expect("GUI to audio channel full!");
        }
    }

    pub fn deck_action(&mut self, deck_index: usize, player_action: PlayerAction) {
        self.to_audio_mpsc_tx
            .send(GuiToAudioMessage::Deck(deck_index, player_action))
            .expect("GUI to audio channel full!");
    }

    pub fn library_action(&mut self, action: LibraryAction) {
        self.library
            .dispatch(action)
            .expect("GUI to library channel full")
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
