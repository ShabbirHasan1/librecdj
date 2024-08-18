use std::{env, path::Path, time::SystemTime};

use libmetadata::Metadata;
use libplayer::{BeatPosition, LoopKind, PlayerState};
use waveform::Waveform;

use crate::library::{LibraryItem, LibraryState, M3USections};

#[derive(PartialEq, Default, Debug, Copy, Clone)]
pub enum WaveformMode {
    #[default]
    Zoom,
    Overview,
}

impl WaveformMode {
    pub fn toggle(self) -> Self {
        match self {
            WaveformMode::Zoom => WaveformMode::Overview,
            WaveformMode::Overview => WaveformMode::Zoom,
        }
    }
}

#[derive(Debug)]
pub struct State {
    pub sample_rate: usize,
    pub buffer_size_frames: usize,
    pub time_elapsed: f32,
    pub decks: [Deck; 4],
    pub main_bpm: Option<f32>,
    pub library: LibraryState,
    pub selected_deck_index: usize,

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

    pub fn active_deck(&self) -> &Deck {
        &self.decks[self.selected_deck_index]
    }
    pub fn active_deck_mut(&mut self) -> &mut Deck {
        &mut self.decks[self.selected_deck_index]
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

#[derive(Clone, Default, Debug)]
pub struct DeckMetadata {
    pub artist: String,
    pub title: String,
    pub key: String,
    pub comment: String,
    pub mood: String,
}

impl From<Metadata> for DeckMetadata {
    fn from(value: Metadata) -> Self {
        Self {
            artist: value.artist,
            title: value.title,
            key: value.key,
            comment: value.comment,
            mood: value.mood,
        }
    }
}

#[derive(Clone, Default, Debug)]
pub struct Deck {
    pub deck_short: char,
    pub metadata: DeckMetadata,
    pub player_state: PlayerState,
    pub waveform: Option<Waveform>,
    pub position: bool,

    pub beat_size: f32,
}

impl Deck {
    pub fn with_deck_short(deck_short: char) -> Self {
        Deck {
            deck_short,
            beat_size: 4.0,
            ..Default::default()
        }
    }

    pub fn playing(&self) -> bool {
        self.player_state.play
    }

    pub fn loaded(&self) -> bool {
        self.player_state.file_info.is_some()
    }

    pub fn bpm(&self) -> f32 {
        self.initial_bpm() * self.tempo()
    }

    pub fn playhead_samples(&self) -> i64 {
        self.player_state.playhead_samples
    }

    /// Returns true if the playhead is in between the start and end of an enabled loop
    /// Or said otherwise: We are playing and looping
    pub fn is_playhead_inside_enabled_loop(&self) -> bool {
        match self.player_state.looping {
            Some(loop_state) => {
                loop_state.enabled && loop_state.is_playhead_in_loop(self.playhead_samples())
            }
            None => false,
        }
    }

    pub fn loop_length_beat(&self) -> Option<f32> {
        let loop_state = self.player_state.looping?;

        let initial_sample_rate = self.initial_sample_rate()? as f32;
        Some(loop_state.len_beats(initial_sample_rate, self.initial_bpm()))
    }

    pub fn initial_sample_rate(&self) -> Option<usize> {
        self.player_state
            .file_info
            .map(|file_info| file_info.sample_rate)
    }

    pub fn initial_bpm(&self) -> f32 {
        self.player_state.metadata.bpm
    }

    pub fn tempo(&self) -> f32 {
        self.player_state.tempo
    }

    pub fn cue_position_secs(&self) -> Option<f64> {
        // TODO: Why can we use initial_sample_rate here? Doesn't it need to be the actual sample rate?
        self.initial_sample_rate().map(|initial_sample_rate| {
            self.player_state.cue_pos as f64 / initial_sample_rate as f64
        })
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

#[derive(Debug)]
pub enum PopupState {
    AddToPlaylist(AddToPlaylistState),
    DeletePlaylistItem(DeletePlaylistItemState),
    MainMenu(MainMenuState),
    MoveToM3USection(MoveToSectionState),
    JumpToM3USection(JumpToSectionState),
}

impl PopupState {
    pub fn load_playlists() -> Vec<Playlist> {
        let playlist_path =
            env::var("PLAYLISTS").unwrap_or("/home/k/Musik/Techno/Playlists".to_string());
        let path = Path::new(&playlist_path);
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

pub type SectionItem = (String, usize);

#[derive(Debug)]
pub struct MoveToSectionState {
    pub selected: usize,

    pub items: Vec<SectionItem>,
}

#[derive(Debug)]
pub struct JumpToSectionState {
    pub selected: usize,

    pub items: Vec<SectionItem>,
}
#[derive(Debug, PartialEq, Clone)]
pub struct MainMenuState {}

impl MainMenuState {
    // pub fn on_key(&mut self, key: KeyEvent) -> bool {
    //     if key.code == KeyCode::F(1) && key.kind == KeyEventKind::Press {
    //         return false;
    //     }
    //     true
    // }
}

impl Default for MainMenuState {
    fn default() -> Self {
        Self {}
    }
}

#[derive(Debug, Clone)]
pub struct DeletePlaylistItemState {
    pub selected: usize,
    pub filename: String,
}
