use crate::{
    add_to_m3u, edit_metadata_with_editor, ui, Library, LibraryAction, LibraryItem, LibraryState,
    Position,
};
use crate::{
    AudioEngine, AudioEngineDispatcher, AudioEngineToGUIMessage, GuiToAudioMessage, JackBackend,
};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use libplayer::{BeatPosition, CueKind, Direction, LoopKind, NudgeKind, PlayerAction};
use std::collections::HashMap;
use std::path::Path;
use std::{
    io,
    time::{Duration, Instant},
};
use tracing::{debug, trace};
use tui::{backend::Backend, Terminal};
use tui_logger::TuiWidgetState;

const TICK_RATE: Duration = Duration::from_millis(1000 / 60);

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

pub struct AddToPlaylistState {
    pub selected: usize,

    pub items: Vec<Playlist>,
}
pub enum PopupState {
    AddToPlaylist(AddToPlaylistState),
}

impl PopupState {
    pub fn load_playlists() -> Vec<Playlist> {
        vec![
            Playlist {
                name: "KTS".to_string(),
                path: "/home/kerle/Musik/Techno/Playlists/kts.m3u".to_string(),
            },
            Playlist {
                name: "Haunted Dungeon".to_string(),
                path: "/home/kerle/Musik/Techno/Playlists/Haunted Dungeon.m3u".to_string(),
            },
            Playlist {
                name: "dungeon".to_string(),
                path: "/home/kerle/Musik/Techno/Playlists/dungeon.m3u".to_string(),
            },
        ]
    }

    pub fn open_add_to_playlist() -> Option<Self> {
        Some(Self::AddToPlaylist(AddToPlaylistState {
            selected: 0,
            items: PopupState::load_playlists(),
        }))
    }
}
#[derive(PartialEq, Default, Debug, Copy, Clone)]
pub enum WaveformMode {
    #[default]
    Zoom,
    Overview,
}

#[derive(Default)]
pub struct AppState {
    pub selected_deck: usize,

    pub screen: Screen,
    // 0 - 3 is decks, 4 is main bpm
    pub beat: [BeatState; 5],
    pub positions: [BeatPosition; 5],
    pub tui_widget_state: TuiWidgetState,
    pub popup: Option<PopupState>,
    pub waveform_mode: WaveformMode,
}

pub struct App {
    pub audio_engine_dispatcher: AudioEngineDispatcher,
    pub state: AppState,
    pub jack_backend: JackBackend,
}

impl Default for App {
    fn default() -> App {
        let (to_gui_tx, from_audio_rx) = rtrb::RingBuffer::<AudioEngineToGUIMessage>::new(2048);
        let (to_audio_tx, from_gui_rx) = rtrb::RingBuffer::<GuiToAudioMessage>::new(2048);
        let audio_engine = AudioEngine::new(to_gui_tx, from_gui_rx);
        let jack_backend = JackBackend::new(audio_engine);
        let audio_engine_dispatcher = AudioEngineDispatcher::new(from_audio_rx, to_audio_tx);

        App {
            audio_engine_dispatcher,
            state: AppState::default(),
            jack_backend,
        }
    }
}
impl App {
    pub fn on_tick(&mut self) {}

    pub fn run<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> io::Result<()> {
        let mut last_tick = Instant::now();

        let mut enter_is_press = false;
        loop {
            self.audio_engine_dispatcher.calculate_state();

            // Recalculate AppState
            self.calculate_state();

            terminal.draw(|f| ui(f, self))?;

            let timeout = TICK_RATE
                .checked_sub(last_tick.elapsed())
                .unwrap_or_else(|| Duration::from_secs(0));

            if event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
                    // Quick&dirty fix to get press&release on enter key
                    let key = if key.code == KeyCode::Enter {
                        enter_is_press = !enter_is_press;
                        KeyEvent {
                            code: key.code,
                            modifiers: key.modifiers,
                            kind: if enter_is_press {
                                KeyEventKind::Press
                            } else {
                                KeyEventKind::Release
                            },
                            state: key.state,
                        }
                    } else {
                        key
                    };
                    trace!("Key: {:?} {:?} {:?}", key.code, key.kind, key.state);

                    // Handle canceling exit screen
                    if self.state.screen == Screen::Exit && key.code != KeyCode::End {
                        self.state.screen = Screen::Main;
                        continue;
                    }

                    // Handle AddToPlaylist popup
                    if let Some(PopupState::AddToPlaylist(AddToPlaylistState { selected, items })) =
                        &mut self.state.popup
                    {
                        if key.code == KeyCode::Esc && key.kind == KeyEventKind::Press {
                            self.state.popup = None;
                            continue;
                        } else if key.code == KeyCode::Up && key.kind == KeyEventKind::Press {
                            *selected = if *selected > 0 { *selected - 1 } else { 0 };
                        } else if key.code == KeyCode::Down && key.kind == KeyEventKind::Press {
                            *selected = if items.is_empty() {
                                0
                            } else if items.len() >= 2 && *selected < items.len() - 2 {
                                *selected + 1
                            } else if !items.is_empty() {
                                items.len() - 1
                            } else {
                                0
                            };
                        } else if key.code == KeyCode::Enter && key.kind == KeyEventKind::Press {
                            let selected_library_item =
                                &self.audio_engine_dispatcher.state.library_state.items
                                    [self.audio_engine_dispatcher.state.library_state.selected];
                            let selected_playlist = &items[*selected];

                            let library_item_path = match selected_library_item {
                                LibraryItem::Dir(_) => continue,
                                LibraryItem::File { path, .. } => path,
                            };

                            add_to_m3u(
                                Path::new(&selected_playlist.path),
                                Path::new(library_item_path),
                            )
                            .ok();
                            self.state.popup = None;
                            continue;
                        };
                        continue;
                    }

                    if key.code == KeyCode::Char('Q') && key.kind == KeyEventKind::Press {
                        self.audio_engine_dispatcher.deck_action(
                            self.state.selected_deck,
                            PlayerAction::Cue(CueKind::Reset, None),
                        );
                        continue;
                    } else if key.code == KeyCode::Char('q') {
                        self.audio_engine_dispatcher.deck_action(
                            self.state.selected_deck,
                            PlayerAction::Cue(
                                if key.kind == KeyEventKind::Press {
                                    CueKind::Press
                                } else {
                                    CueKind::Release
                                },
                                None,
                            ),
                        );
                        continue;
                    } else if key.code == KeyCode::Char('a')
                        || key.code == KeyCode::Char('s')
                        || key.code == KeyCode::Char('d')
                        || key.code == KeyCode::Char('f')
                    {
                        if key.kind == KeyEventKind::Release {
                            self.audio_engine_dispatcher.deck_action(
                                self.state.selected_deck,
                                PlayerAction::Nudge(NudgeKind::Disable),
                            );
                            continue;
                        }
                        let direction =
                            if key.code == KeyCode::Char('a') || key.code == KeyCode::Char('s') {
                                Direction::Backward
                            } else {
                                Direction::Forward
                            };
                        let tempo_playing =
                            if key.code == KeyCode::Char('a') || key.code == KeyCode::Char('f') {
                                0.2
                            } else {
                                0.1
                            };
                        let tempo_paused =
                            if key.code == KeyCode::Char('a') || key.code == KeyCode::Char('f') {
                                0.2
                            } else {
                                0.4
                            };
                        self.audio_engine_dispatcher.deck_action(
                            self.state.selected_deck,
                            PlayerAction::Nudge(NudgeKind::Enable {
                                direction,
                                tempo_playing,
                                tempo_paused,
                            }),
                        );
                    }

                    if let Some(popup) = &mut self.state.popup {
                        match popup {
                            PopupState::AddToPlaylist(AddToPlaylistState { selected, items }) => {}
                        }
                    }
                    if let KeyEvent {
                        code:
                            KeyCode::Up
                            | KeyCode::Down
                            | KeyCode::Left
                            | KeyCode::Right
                            | KeyCode::PageUp
                            | KeyCode::PageDown,
                        kind: KeyEventKind::Press | KeyEventKind::Repeat,
                        ..
                    } = key
                    {
                        if self.state.screen == Screen::Log {
                            let transition = match key.code {
                                KeyCode::Left => tui_logger::TuiWidgetEvent::LeftKey,
                                KeyCode::Right => tui_logger::TuiWidgetEvent::RightKey,
                                KeyCode::Up => tui_logger::TuiWidgetEvent::UpKey,
                                KeyCode::Down => tui_logger::TuiWidgetEvent::DownKey,
                                KeyCode::PageUp => tui_logger::TuiWidgetEvent::PrevPageKey,
                                KeyCode::PageDown => tui_logger::TuiWidgetEvent::NextPageKey,
                                _ => unreachable!(),
                            };
                            self.state.tui_widget_state.transition(&transition)
                        } else {
                            let action = match key.code {
                                KeyCode::Left => LibraryAction::Back,
                                KeyCode::Right => LibraryAction::Select,
                                KeyCode::Up => {
                                    if key.modifiers == KeyModifiers::ALT {
                                        LibraryAction::MoveItem(Position::Relative(-1))
                                    } else {
                                        LibraryAction::Move(Position::Relative(-1))
                                    }
                                }
                                KeyCode::Down => {
                                    if key.modifiers == KeyModifiers::ALT {
                                        LibraryAction::MoveItem(Position::Relative(1))
                                    } else {
                                        LibraryAction::Move(Position::Relative(1))
                                    }
                                }
                                KeyCode::PageUp => {
                                    if key.modifiers == KeyModifiers::ALT {
                                        LibraryAction::MoveItem(Position::Start)
                                    } else {
                                        let library_height = crate::LIBRARY_HEIGHT
                                            .load(std::sync::atomic::Ordering::Relaxed)
                                            as i32;
                                        LibraryAction::Move(Position::Relative(
                                            -(library_height - 2) / 2,
                                        ))
                                    }
                                }
                                KeyCode::PageDown => {
                                    if key.modifiers == KeyModifiers::ALT {
                                        LibraryAction::MoveItem(Position::End)
                                    } else {
                                        let library_height = crate::LIBRARY_HEIGHT
                                            .load(std::sync::atomic::Ordering::Relaxed)
                                            as i32;
                                        LibraryAction::Move(Position::Relative(
                                            (library_height - 2) / 2,
                                        ))
                                    }
                                }
                                _ => unreachable!(),
                            };
                            self.audio_engine_dispatcher
                                .library
                                .dispatch(action)
                                .expect("Dispatch failed");
                        }
                        continue;
                    }

                    if key.kind != KeyEventKind::Press {
                        continue;
                    }
                    match key.code {
                        KeyCode::End => {
                            self.state.screen = match self.state.screen {
                                Screen::Exit => return Ok(()),
                                _ => Screen::Exit,
                            }
                        }
                        KeyCode::F(1) => {
                            self.state.selected_deck = 0;
                        }
                        KeyCode::F(2) => {
                            self.state.selected_deck = 1;
                        }
                        KeyCode::F(3) => {
                            self.state.selected_deck = 2;
                        }
                        KeyCode::F(4) => {
                            self.state.selected_deck = 3;
                        }
                        KeyCode::F(12) => {
                            self.state.screen = match self.state.screen {
                                Screen::Log => Screen::Main,
                                _ => Screen::Log,
                            }
                        }
                        KeyCode::Esc => {
                            self.state.popup = None;
                        }
                        KeyCode::Char('b') => self.state.popup = PopupState::open_add_to_playlist(),
                        KeyCode::Char('w') => {
                            self.audio_engine_dispatcher.deck_action(
                                self.state.selected_deck,
                                PlayerAction::Play(None, None),
                            );
                        }
                        KeyCode::Char('y') | KeyCode::Char('z') => {
                            self.audio_engine_dispatcher
                                .tempo(self.state.selected_deck, -0.01);
                        }
                        KeyCode::Char('x') => {
                            self.audio_engine_dispatcher
                                .tempo(self.state.selected_deck, -0.0001);
                        }
                        KeyCode::Char('c') => {
                            self.audio_engine_dispatcher
                                .tempo(self.state.selected_deck, 0.0001);
                        }
                        KeyCode::Char('v') => {
                            self.audio_engine_dispatcher
                                .tempo(self.state.selected_deck, 0.01);
                        }
                        KeyCode::Char('u') => {
                            debug!("U: {:?}", key.state);
                        }
                        KeyCode::Char('h') => {
                            if self.state.screen == Screen::Log {
                                self.state
                                    .tui_widget_state
                                    .transition(&tui_logger::TuiWidgetEvent::HideKey)
                            }
                        }
                        KeyCode::Char('f') => if self.state.screen == Screen::Log {},
                        KeyCode::Char('i') => self
                            .audio_engine_dispatcher
                            .relative_loop(self.state.selected_deck, 1.0),
                        KeyCode::Char('o') => self
                            .audio_engine_dispatcher
                            .relative_loop(self.state.selected_deck, 2.0),
                        KeyCode::Char('p') => self
                            .audio_engine_dispatcher
                            .relative_loop(self.state.selected_deck, 4.0),
                        KeyCode::Char('[') => self
                            .audio_engine_dispatcher
                            .relative_loop(self.state.selected_deck, 8.0),
                        KeyCode::Char(']') => self
                            .audio_engine_dispatcher
                            .relative_loop(self.state.selected_deck, 16.0),
                        KeyCode::Char('I') => self
                            .audio_engine_dispatcher
                            .relative_loop(self.state.selected_deck, -1.0),
                        KeyCode::Char('O') => self
                            .audio_engine_dispatcher
                            .relative_loop(self.state.selected_deck, -2.0),
                        KeyCode::Char('P') => self
                            .audio_engine_dispatcher
                            .relative_loop(self.state.selected_deck, -4.0),
                        KeyCode::Char('{') => self
                            .audio_engine_dispatcher
                            .relative_loop(self.state.selected_deck, -8.0),
                        KeyCode::Char('}') => self
                            .audio_engine_dispatcher
                            .relative_loop(self.state.selected_deck, -16.0),
                        KeyCode::Char('\\') => self.audio_engine_dispatcher.deck_action(
                            self.state.selected_deck,
                            PlayerAction::Loop(LoopKind::Enable(None)),
                        ),
                        KeyCode::Char('m') => self
                            .audio_engine_dispatcher
                            .jump(self.state.selected_deck, 1.0),
                        KeyCode::Char('M') => self
                            .audio_engine_dispatcher
                            .jump(self.state.selected_deck, -1.0),
                        KeyCode::Char(',') => self
                            .audio_engine_dispatcher
                            .jump(self.state.selected_deck, 4.0),
                        KeyCode::Char('<') => self
                            .audio_engine_dispatcher
                            .jump(self.state.selected_deck, -4.0),
                        KeyCode::Char('.') => self
                            .audio_engine_dispatcher
                            .jump(self.state.selected_deck, 16.0),
                        KeyCode::Char('>') => self
                            .audio_engine_dispatcher
                            .jump(self.state.selected_deck, -16.0),
                        KeyCode::Char('/') => self
                            .audio_engine_dispatcher
                            .jump(self.state.selected_deck, 32.0),
                        KeyCode::Char('?') => self
                            .audio_engine_dispatcher
                            .jump(self.state.selected_deck, -32.0),
                        KeyCode::Enter => {
                            if self.state.screen == Screen::Log {
                                debug!("Enter! {:?}", key.kind);
                                self.state
                                    .tui_widget_state
                                    .transition(&tui_logger::TuiWidgetEvent::FocusKey)
                            } else {
                                let selected_library_item =
                                    &self.audio_engine_dispatcher.state.library_state.items
                                        [self.audio_engine_dispatcher.state.library_state.selected];
                                if let LibraryItem::File { path, .. } = selected_library_item {
                                    let deck_index = self.state.selected_deck;

                                    let main_bpm = self.state.beat[4].bpm;
                                    let sync_bpm = if main_bpm == 0.0 {
                                        None
                                    } else {
                                        Some(main_bpm)
                                    };
                                    self.audio_engine_dispatcher
                                        .to_audio_mpsc_tx
                                        .send(GuiToAudioMessage::LoadFile {
                                            deck_index,
                                            path: path.clone(),
                                            sync_bpm,
                                        })
                                        .expect("GUI to audio channel full!");
                                    self.audio_engine_dispatcher.state.decks[deck_index]
                                        .waveform
                                        .take();
                                }
                            }
                        }
                        KeyCode::Char(' ') => {
                            self.state.waveform_mode = match self.state.waveform_mode {
                                WaveformMode::Zoom => WaveformMode::Overview,
                                WaveformMode::Overview => WaveformMode::Zoom,
                            };
                        }
                        KeyCode::Char('g') => {
                            let library_item =
                                &self.audio_engine_dispatcher.state.library_state.items
                                    [self.audio_engine_dispatcher.state.library_state.selected];
                            let file_path = match &library_item {
                                LibraryItem::Dir(_) => continue,
                                LibraryItem::File { path, .. } => path,
                            };

                            edit_metadata_with_editor(file_path);
                            terminal.clear().expect("Failed clearing terminal");
                            self.audio_engine_dispatcher
                                .library
                                .dispatch(LibraryAction::Refresh)
                                .expect("Failed dispatching library action");
                            // Flush events
                            while let Ok(true) = event::poll(Duration::from_millis(125)) {
                                event::read().ok();
                            }
                        }
                        _ => {}
                    }
                }
            }

            if last_tick.elapsed() >= TICK_RATE {
                self.on_tick();
                last_tick = Instant::now();
            }
        }
    }

    fn calculate_state(&mut self) {
        for i in 0..4 {
            let original_bpm = self.audio_engine_dispatcher.state.decks[i].metadata.bpm;
            let tempo = self.audio_engine_dispatcher.state.decks[i]
                .player_state
                .tempo;
            let bpm = (original_bpm * tempo) as f64;
            let sample_rate = self.audio_engine_dispatcher.sample_rate_of_deck(i);
            let position_secs = if let Some(sample_rate) = sample_rate {
                self.audio_engine_dispatcher.state.decks[i]
                    .player_state
                    .playhead_samples as f64
                    / sample_rate as f64
            } else {
                0.0
            };
            self.state.beat[i].bpm = bpm as f32;
            let cue_pos_secs = if let Some(sample_rate) = sample_rate {
                self.audio_engine_dispatcher.state.decks[i]
                    .player_state
                    .cue_pos as f64
                    / sample_rate as f64
            } else {
                0.0
            };
            self.state.positions[i] = BeatPosition {
                position_secs,
                first_beat_secs: cue_pos_secs,
                bpm,
            }
        }

        self.state.beat[4].bpm = self.calculate_main_bpm();
    }

    fn calculate_main_bpm(&self) -> f32 {
        let mut count_bpm = [(0.0, 0); 4];

        for i in 0..4 {
            let is_playing = self.audio_engine_dispatcher.state.decks[i]
                .player_state
                .play;
            if !is_playing {
                continue;
            }

            let original_bpm = self.audio_engine_dispatcher.state.decks[i].metadata.bpm;
            let tempo = self.audio_engine_dispatcher.state.decks[i]
                .player_state
                .tempo;
            let bpm = original_bpm * tempo;
            if bpm == 0.0 {
                continue;
            }
            // We only want and need a precision of 2 decimal places
            let bpm = (bpm * 100.0).round();
            for c in 0..4 {
                if count_bpm[c].0 == bpm {
                    count_bpm[c].1 += 1;
                    break;
                } else if count_bpm[c].0 == 0.0 {
                    count_bpm[c].0 = bpm;
                    count_bpm[c].1 = 1;
                    break;
                }
            }
        }
        count_bpm.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

        if count_bpm[3].1 == 1 && count_bpm[2].1 == 1 {
            0.0
        } else {
            count_bpm.last().unwrap().0 / 100.0
        }
    }
}
