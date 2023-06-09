use crate::{
    add_to_m3u, edit_metadata_with_editor, ui, AddToPlaylistState, DeletePlaylistItemPopup,
    LibraryAction, LibraryItem, PopupState, Position, Screen, WaveformMode,
};
use crate::{AudioEngine, AudioEngineToGUIMessage, Backend, GuiToAudioMessage, JackBackend};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use libplayer::{BeatPosition, CueKind, Direction, LoopKind, NudgeKind, PlayerAction};
use std::env;
use std::path::{Path, PathBuf};
use std::{
    io,
    time::{Duration, Instant},
};
use tracing::{debug, trace};
use tui::Terminal;
use tui_logger::TuiWidgetState;

const TICK_RATE: Duration = Duration::from_millis(1000 / 60);

pub struct AppConfig {
    library_path: PathBuf,
    playlist_path: PathBuf,
}
impl Default for AppConfig {
    fn default() -> Self {
        let library_path = env::var("LIBRECDJ_LIBRARY")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                home::home_dir()
                    .expect("Failed to get user's home directory, please set LIBRECDJS_LIBRARY environment variable")
                    .join("LibreCDJ")
            });
        let playlist_path = env::var("LIBRECDJ_PLAYLIST")
            .map(PathBuf::from)
            .unwrap_or_else(|_| library_path.join("Playlists"));
        Self {
            library_path,
            playlist_path,
        }
    }
}

pub struct App {
    pub config: AppConfig,
    pub backend: Backend,
    pub jack_backend: JackBackend,
    pub tui_widget_state: TuiWidgetState,
}

impl Default for App {
    fn default() -> App {
        Self::new(Default::default())
    }
}
impl App {
    pub fn new(config: AppConfig) -> Self {
        let (to_gui_tx, from_audio_rx) = rtrb::RingBuffer::<AudioEngineToGUIMessage>::new(2048);
        let (to_audio_tx, from_gui_rx) = rtrb::RingBuffer::<GuiToAudioMessage>::new(2048);
        let audio_engine = AudioEngine::new(to_gui_tx, from_gui_rx);
        let jack_backend = JackBackend::new(audio_engine);
        let backend = Backend::new(from_audio_rx, to_audio_tx, config.library_path.clone());

        App {
            config,
            backend,
            jack_backend,
            tui_widget_state: Default::default(),
        }
    }

    pub fn on_tick(&mut self) {}

    pub fn run<B: tui::backend::Backend>(&mut self, terminal: &mut Terminal<B>) -> io::Result<()> {
        let mut last_tick = Instant::now();

        let mut enter_is_press = false;
        loop {
            self.backend.calculate_state();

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
                    trace!(
                        "Key: {:?} {:?} {:?} {:?}",
                        key.code,
                        key.kind,
                        key.state,
                        key.modifiers
                    );

                    // Handle canceling exit screen
                    if self.backend.state.screen == Screen::Exit && key.code != KeyCode::End {
                        self.backend.state.screen = Screen::Main;
                        continue;
                    }

                    // Handle AddToPlaylist popup
                    if let Some(PopupState::AddToPlaylist(AddToPlaylistState { selected, items })) =
                        &mut self.backend.state.popup
                    {
                        if key.code == KeyCode::Esc && key.kind == KeyEventKind::Press {
                            self.backend.state.popup = None;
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
                            let selected_library_item = &self.backend.state.library.items
                                [self.backend.state.library.selected];
                            let selected_playlist = &items[*selected];

                            let library_item_path = match selected_library_item {
                                LibraryItem::Dir(_) => continue,
                                LibraryItem::File { path, .. } => path,
                                LibraryItem::Section { name } => continue,
                            };

                            add_to_m3u(
                                Path::new(&selected_playlist.path),
                                Path::new(library_item_path),
                            )
                            .ok();
                            self.backend.state.popup = None;
                            continue;
                        };
                        continue;
                    }

                    // Handle DeletePlaylistItemPopup
                    if let Some(PopupState::DeletePlaylistItem(DeletePlaylistItemPopup {
                        selected,
                        filename,
                    })) = &self.backend.state.popup
                    {
                        match key.code {
                            KeyCode::Enter => {
                                self.backend.library.dispatch(LibraryAction::RemoveItem);
                                self.backend.state.popup = None;
                            }
                            KeyCode::Esc => {
                                self.backend.state.popup = None;
                            }
                            _ => {}
                        }
                        continue;
                    }

                    if key.code == KeyCode::Char('Q') && key.kind == KeyEventKind::Press {
                        self.backend.deck_action(
                            self.backend.state.selected_deck,
                            PlayerAction::Cue(CueKind::Reset, None),
                        );
                        continue;
                    } else if key.code == KeyCode::Char('q') {
                        self.backend.deck_action(
                            self.backend.state.selected_deck,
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
                            self.backend.deck_action(
                                self.backend.state.selected_deck,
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
                        self.backend.deck_action(
                            self.backend.state.selected_deck,
                            PlayerAction::Nudge(NudgeKind::Enable {
                                direction,
                                tempo_playing,
                                tempo_paused,
                            }),
                        );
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
                        if self.backend.state.screen == Screen::Log {
                            let transition = match key.code {
                                KeyCode::Left => tui_logger::TuiWidgetEvent::LeftKey,
                                KeyCode::Right => tui_logger::TuiWidgetEvent::RightKey,
                                KeyCode::Up => tui_logger::TuiWidgetEvent::UpKey,
                                KeyCode::Down => tui_logger::TuiWidgetEvent::DownKey,
                                KeyCode::PageUp => tui_logger::TuiWidgetEvent::PrevPageKey,
                                KeyCode::PageDown => tui_logger::TuiWidgetEvent::NextPageKey,
                                _ => unreachable!(),
                            };
                            self.tui_widget_state.transition(&transition)
                        } else {
                            let action = match key.code {
                                KeyCode::Left => LibraryAction::Back,
                                KeyCode::Right => LibraryAction::Select,
                                KeyCode::Up => {
                                    if key.modifiers == KeyModifiers::ALT {
                                        LibraryAction::MoveItem(Position::Relative(-1))
                                    } else if key.modifiers == KeyModifiers::CONTROL {
                                        LibraryAction::Move {
                                            position: Position::Relative(-1),
                                            load: Some((self.backend.state.selected_deck, true)),
                                        }
                                    } else {
                                        LibraryAction::Move {
                                            position: Position::Relative(-1),
                                            load: None,
                                        }
                                    }
                                }
                                KeyCode::Down => {
                                    if key.modifiers == KeyModifiers::ALT {
                                        LibraryAction::MoveItem(Position::Relative(1))
                                    } else if key.modifiers == KeyModifiers::CONTROL {
                                        LibraryAction::Move {
                                            position: Position::Relative(1),
                                            load: Some((self.backend.state.selected_deck, true)),
                                        }
                                    } else {
                                        LibraryAction::Move {
                                            position: Position::Relative(1),
                                            load: None,
                                        }
                                    }
                                }
                                KeyCode::PageUp => {
                                    if key.modifiers == KeyModifiers::ALT {
                                        LibraryAction::MoveItem(Position::Start)
                                    } else {
                                        let library_height = crate::LIBRARY_HEIGHT
                                            .load(std::sync::atomic::Ordering::Relaxed)
                                            as i32;
                                        LibraryAction::Move {
                                            position: Position::Relative(-(library_height - 2) / 2),
                                            load: None,
                                        }
                                    }
                                }
                                KeyCode::PageDown => {
                                    if key.modifiers == KeyModifiers::ALT {
                                        LibraryAction::MoveItem(Position::End)
                                    } else {
                                        let library_height = crate::LIBRARY_HEIGHT
                                            .load(std::sync::atomic::Ordering::Relaxed)
                                            as i32;
                                        LibraryAction::Move {
                                            position: Position::Relative((library_height - 2) / 2),
                                            load: None,
                                        }
                                    }
                                }
                                _ => unreachable!(),
                            };
                            self.backend
                                .library
                                .dispatch(action)
                                .expect("Dispatch failed");
                        }
                        continue;
                    }

                    match key.code {
                        KeyCode::Char('z')
                        | KeyCode::Char('x')
                        | KeyCode::Char('c')
                        | KeyCode::Char('v') => {
                            if key.kind == KeyEventKind::Press || key.kind == KeyEventKind::Repeat {
                                let tempo = if key.code == KeyCode::Char('z')
                                    || key.code == KeyCode::Char('v')
                                {
                                    0.01
                                } else {
                                    0.0001
                                };
                                let tempo = if key.code == KeyCode::Char('z')
                                    || key.code == KeyCode::Char('x')
                                {
                                    tempo * -1.0
                                } else {
                                    tempo
                                };
                                let deck_index = if key.modifiers == KeyModifiers::SUPER {
                                    None
                                } else {
                                    Some(self.backend.state.selected_deck)
                                };
                                self.backend.tempo(deck_index, tempo);
                                continue;
                            }
                        }
                        _ => {}
                    }

                    if key.kind != KeyEventKind::Press {
                        continue;
                    }
                    match key.code {
                        KeyCode::End => {
                            self.backend.state.screen = match self.backend.state.screen {
                                Screen::Exit => return Ok(()),
                                _ => Screen::Exit,
                            }
                        }
                        KeyCode::Delete => {
                            if let Some((
                                selected,
                                LibraryItem::File {
                                    name,
                                    path,
                                    metadata,
                                },
                            )) = self.backend.state.library.selected()
                            {
                                self.backend.state.popup =
                                    Some(PopupState::DeletePlaylistItem(DeletePlaylistItemPopup {
                                        selected,
                                        filename: name.clone(),
                                    }));
                            }
                        }
                        KeyCode::F(1 | 2 | 3 | 4) => {
                            let deck = if let KeyCode::F(num) = key.code {
                                num - 1
                            } else {
                                unreachable!();
                            } as usize;
                            if key.modifiers == KeyModifiers::CONTROL {
                                let from = self.backend.state.selected_deck;
                                let to = deck;
                                self.backend.clone_deck(from, to);
                            } else {
                                self.backend.state.selected_deck = deck;
                            }
                        }
                        KeyCode::F(12) => {
                            self.backend.state.screen = match self.backend.state.screen {
                                Screen::Log => Screen::Main,
                                _ => Screen::Log,
                            }
                        }
                        KeyCode::Esc => {
                            self.backend.state.popup = None;
                        }
                        KeyCode::Char('b') => {
                            self.backend.state.popup =
                                PopupState::open_add_to_playlist(&self.config.playlist_path)
                        }
                        KeyCode::Char('w') => {
                            self.backend.deck_action(
                                self.backend.state.selected_deck,
                                PlayerAction::Play(None, None),
                            );
                        }
                        KeyCode::Char('u') => {
                            debug!("U: {:?}", key.state);
                        }
                        KeyCode::Char('h') => {
                            if self.backend.state.screen == Screen::Log {
                                self.tui_widget_state
                                    .transition(&tui_logger::TuiWidgetEvent::HideKey)
                            }
                        }
                        KeyCode::Char('f') => if self.backend.state.screen == Screen::Log {},
                        KeyCode::Char('i') => self
                            .backend
                            .relative_loop(self.backend.state.selected_deck, 1.0),
                        KeyCode::Char('o') => self
                            .backend
                            .relative_loop(self.backend.state.selected_deck, 2.0),
                        KeyCode::Char('p') => self
                            .backend
                            .relative_loop(self.backend.state.selected_deck, 4.0),
                        KeyCode::Char('[') => self
                            .backend
                            .relative_loop(self.backend.state.selected_deck, 8.0),
                        KeyCode::Char(']') => self
                            .backend
                            .relative_loop(self.backend.state.selected_deck, 16.0),
                        KeyCode::Char('I') => self
                            .backend
                            .relative_loop(self.backend.state.selected_deck, -1.0),
                        KeyCode::Char('O') => self
                            .backend
                            .relative_loop(self.backend.state.selected_deck, -2.0),
                        KeyCode::Char('P') => self
                            .backend
                            .relative_loop(self.backend.state.selected_deck, -4.0),
                        KeyCode::Char('{') => self
                            .backend
                            .relative_loop(self.backend.state.selected_deck, -8.0),
                        KeyCode::Char('}') => self
                            .backend
                            .relative_loop(self.backend.state.selected_deck, -16.0),
                        KeyCode::Char('\\') => self.backend.deck_action(
                            self.backend.state.selected_deck,
                            PlayerAction::Loop(LoopKind::Enable(None)),
                        ),
                        KeyCode::Char('m') => {
                            self.backend.jump(self.backend.state.selected_deck, 1.0)
                        }
                        KeyCode::Char('M') => {
                            self.backend.jump(self.backend.state.selected_deck, -1.0)
                        }
                        KeyCode::Char(',') => {
                            self.backend.jump(self.backend.state.selected_deck, 4.0)
                        }
                        KeyCode::Char('<') => {
                            self.backend.jump(self.backend.state.selected_deck, -4.0)
                        }
                        KeyCode::Char('.') => {
                            self.backend.jump(self.backend.state.selected_deck, 16.0)
                        }
                        KeyCode::Char('>') => {
                            self.backend.jump(self.backend.state.selected_deck, -16.0)
                        }
                        KeyCode::Char('/') => {
                            self.backend.jump(self.backend.state.selected_deck, 32.0)
                        }
                        KeyCode::Char('?') => {
                            self.backend.jump(self.backend.state.selected_deck, -32.0)
                        }
                        KeyCode::Enter => {
                            if self.backend.state.screen == Screen::Log {
                                debug!("Enter! {:?}", key.kind);
                                self.tui_widget_state
                                    .transition(&tui_logger::TuiWidgetEvent::FocusKey);
                            } else {
                                self.backend.library.dispatch(LibraryAction::Move {
                                    load: Some((self.backend.state.selected_deck, false)),
                                    position: Position::Relative(0),
                                });
                            }
                        }
                        KeyCode::Char(' ') => {
                            self.backend.state.waveform_mode =
                                match self.backend.state.waveform_mode {
                                    WaveformMode::Zoom => WaveformMode::Overview,
                                    WaveformMode::Overview => WaveformMode::Zoom,
                                };
                        }
                        KeyCode::Char('g') => {
                            let library_item = &self.backend.state.library.items
                                [self.backend.state.library.selected];
                            let file_path = match &library_item {
                                LibraryItem::Dir(_) => continue,
                                LibraryItem::File { path, .. } => path,
                                LibraryItem::Section { .. } => continue,
                            };

                            edit_metadata_with_editor(file_path);
                            terminal.clear().expect("Failed clearing terminal");
                            self.backend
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
            let original_bpm = self.backend.state.decks[i].metadata.bpm;
            let tempo = self.backend.state.decks[i].player_state.tempo;
            let bpm = (original_bpm * tempo) as f64;
            let sample_rate = self.backend.sample_rate_of_deck(i);
            let position_secs = if let Some(sample_rate) = sample_rate {
                self.backend.state.decks[i].player_state.playhead_samples as f64
                    / sample_rate as f64
            } else {
                0.0
            };
            self.backend.state.beat[i].bpm = bpm as f32;
            let cue_pos_secs = if let Some(sample_rate) = sample_rate {
                self.backend.state.decks[i].player_state.cue_pos as f64 / sample_rate as f64
            } else {
                0.0
            };
            self.backend.state.positions[i] = BeatPosition {
                position_secs,
                first_beat_secs: cue_pos_secs,
                bpm,
            }
        }

        self.backend.state.beat[4].bpm = self.calculate_main_bpm();
    }

    fn calculate_main_bpm(&self) -> f32 {
        let mut count_bpm = [(0.0, 0); 4];

        for i in 0..4 {
            let is_playing = self.backend.state.decks[i].player_state.play;
            if !is_playing {
                continue;
            }

            let original_bpm = self.backend.state.decks[i].metadata.bpm;
            let tempo = self.backend.state.decks[i].player_state.tempo;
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
