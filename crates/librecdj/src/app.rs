use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use libplayer::{BeatPosition, CueKind, Direction, LoopKind, NudgeKind, PlayerAction};
use std::collections::HashMap;
use std::path::Path;
use std::{
    io,
    time::{Duration, Instant},
};
use tracing::{debug, trace};
use tui::Terminal;
use tui_logger::TuiWidgetState;

use crate::audio_engine::{AudioEngine, AudioEngineToGUIMessage, GuiToAudioMessage};
use crate::backend::{AddToPlaylistState, Backend, PopupState, Screen, WaveformMode};
use crate::jack_backend::JackBackend;
use crate::library::{add_to_m3u, LibraryAction, LibraryItem, Position};
use crate::metadata::edit_metadata_with_editor;
use crate::ui::popups::jump_to_section::JumpToSectionState;
use crate::ui::popups::{main_menu::MainMenuState, move_to_section::MoveToSectionState};
use crate::ui::{ui, DeletePlaylistItemPopup, LIBRARY_HEIGHT};
const TICK_RATE: Duration = Duration::from_millis(1000 / 60);

pub struct App {
    pub backend: Backend,
    pub jack_backend: JackBackend,
    pub tui_widget_state: TuiWidgetState,
}

impl Default for App {
    fn default() -> App {
        let (to_gui_tx, from_audio_rx) = rtrb::RingBuffer::<AudioEngineToGUIMessage>::new(2048);
        let (to_audio_tx, from_gui_rx) = rtrb::RingBuffer::<GuiToAudioMessage>::new(2048);
        let audio_engine = AudioEngine::new(to_gui_tx, from_gui_rx);
        let jack_backend = JackBackend::new(audio_engine);
        let backend = Backend::new(from_audio_rx, to_audio_tx);

        App {
            backend,
            jack_backend,
            tui_widget_state: Default::default(),
        }
    }
}
impl App {
    pub fn on_tick(&mut self) {}

    pub fn run<B: tui::backend::Backend>(&mut self, terminal: &mut Terminal<B>) -> io::Result<()> {
        let mut last_tick = Instant::now();

        let mut is_press: HashMap<KeyCode, bool> = HashMap::new();
        is_press.insert(KeyCode::Enter, false);
        is_press.insert(KeyCode::Esc, false);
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
                    let key = if is_press.contains_key(&key.code) {
                        let press = !is_press.get(&key.code).unwrap();
                        is_press.insert(key.code, press);
                        KeyEvent {
                            code: key.code,
                            modifiers: key.modifiers,
                            kind: if press {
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
                                LibraryItem::Section { name: _ } => continue,
                            };

                            add_to_m3u(
                                Path::new(&selected_playlist.path),
                                Path::new(&library_item_path),
                            )
                            .ok();
                            self.backend.state.popup = None;
                            continue;
                        };
                        continue;
                    }

                    {
                        if let Some(PopupState::MoveToM3USection(MoveToSectionState {
                            selected,
                            items,
                        })) = &mut self.backend.state.popup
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
                            }
                        }
                        if let Some(PopupState::MoveToM3USection(MoveToSectionState {
                            selected,
                            items,
                        })) = &self.backend.state.popup
                        {
                            if key.code == KeyCode::Enter && key.kind == KeyEventKind::Press {
                                let selected_section_id = &items[*selected];

                                self.backend.library_action(LibraryAction::MoveItem(
                                    Position::EndOfSection(selected_section_id.1),
                                ));
                                self.backend.state.popup = None;
                                continue;
                            };
                            continue;
                        }
                    }

                    {
                        if let Some(PopupState::JumpToM3USection(JumpToSectionState {
                            selected,
                            items,
                        })) = &mut self.backend.state.popup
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
                            }
                        }
                        if let Some(PopupState::JumpToM3USection(JumpToSectionState {
                            selected,
                            items,
                        })) = &self.backend.state.popup
                        {
                            if key.code == KeyCode::Enter && key.kind == KeyEventKind::Press {
                                let selected_section_id = &items[*selected];

                                self.backend.library_action(LibraryAction::Move {
                                    position: Position::StartOfSection(selected_section_id.1),
                                    load: None,
                                });
                                self.backend.state.popup = None;
                                continue;
                            };
                            continue;
                        }
                    }

                    if let Some(PopupState::MainMenu(main_menu_state)) =
                        &mut self.backend.state.popup
                    {
                        if !main_menu_state.on_key(key) {
                            self.backend.state.popup = None;
                        }

                        continue;
                    }

                    // Handle DeletePlaylistItemPopup
                    if let Some(PopupState::DeletePlaylistItem(DeletePlaylistItemPopup {
                        selected: _,
                        filename: _,
                    })) = &self.backend.state.popup
                    {
                        match key.code {
                            KeyCode::Enter => {
                                self.backend.library_action(LibraryAction::RemoveItem);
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
                            self.backend.selected_deck(),
                            PlayerAction::Cue(CueKind::Reset, None),
                        );
                        continue;
                    } else if key.code == KeyCode::Char('q') {
                        self.backend.deck_action(
                            self.backend.selected_deck(),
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
                                self.backend.selected_deck(),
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
                            self.backend.selected_deck(),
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
                                            load: Some((self.backend.selected_deck(), true)),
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
                                            load: Some((self.backend.selected_deck(), true)),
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
                                        let library_height = LIBRARY_HEIGHT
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
                                        let library_height = LIBRARY_HEIGHT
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
                        KeyCode::Char('y')
                        | KeyCode::Char('x')
                        | KeyCode::Char('c')
                        | KeyCode::Char('v') => {
                            if key.kind == KeyEventKind::Press || key.kind == KeyEventKind::Repeat {
                                let tempo = match key.code {
                                    KeyCode::Char('y') | KeyCode::Char('v') => 0.01,
                                    _ => 0.0001,
                                };
                                let tempo = match key.code {
                                    KeyCode::Char('y') | KeyCode::Char('x') => tempo * -1.0,
                                    _ => tempo,
                                };
                                let deck_index = if key.modifiers == KeyModifiers::SUPER {
                                    Some(self.backend.selected_deck())
                                } else {
                                    None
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
                                    path: _,
                                    metadata: _,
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
                                let from = self.backend.selected_deck();
                                let to = deck;
                                self.backend.clone_deck(from, to);
                            } else {
                                self.backend
                                    .set_selected_deck(deck)
                                    .expect("Failed setting selected deck");
                            }
                        }
                        KeyCode::F(12) => {
                            self.backend.state.screen = match self.backend.state.screen {
                                Screen::Log => Screen::Main,
                                _ => Screen::Log,
                            }
                        }
                        KeyCode::Esc => {
                            if self.backend.state.popup.is_none() {
                                self.backend.state.popup =
                                    Some(PopupState::MainMenu(MainMenuState::default()));
                            } else {
                                self.backend.state.popup = None;
                            }
                        }
                        KeyCode::Char('b') => {
                            self.backend.state.popup = PopupState::open_add_to_playlist()
                        }
                        KeyCode::Char('w') => {
                            self.backend.deck_action(
                                self.backend.selected_deck(),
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
                            .relative_loop(self.backend.selected_deck(), 1.0),
                        KeyCode::Char('o') => self
                            .backend
                            .relative_loop(self.backend.selected_deck(), 2.0),
                        KeyCode::Char('p') => self
                            .backend
                            .relative_loop(self.backend.selected_deck(), 4.0),
                        KeyCode::Char('ü') => self
                            .backend
                            .relative_loop(self.backend.selected_deck(), 8.0),
                        KeyCode::Char('+') => self
                            .backend
                            .relative_loop(self.backend.selected_deck(), 16.0),
                        KeyCode::Char('I') => self
                            .backend
                            .relative_loop(self.backend.selected_deck(), -1.0),
                        KeyCode::Char('O') => self
                            .backend
                            .relative_loop(self.backend.selected_deck(), -2.0),
                        KeyCode::Char('P') => self
                            .backend
                            .relative_loop(self.backend.selected_deck(), -4.0),
                        KeyCode::Char('Ü') => self
                            .backend
                            .relative_loop(self.backend.selected_deck(), -8.0),
                        KeyCode::Char('*') => self
                            .backend
                            .relative_loop(self.backend.selected_deck(), -16.0),
                        KeyCode::Char('´') => self.backend.deck_action(
                            self.backend.selected_deck(),
                            PlayerAction::Loop(LoopKind::Enable(None)),
                        ),
                        KeyCode::Char('m') => self.backend.jump(self.backend.selected_deck(), 1.0),
                        KeyCode::Char('M') => self.backend.jump(self.backend.selected_deck(), -1.0),
                        KeyCode::Char(',') => self.backend.jump(self.backend.selected_deck(), 4.0),
                        KeyCode::Char(';') => self.backend.jump(self.backend.selected_deck(), -4.0),
                        KeyCode::Char('.') => self.backend.jump(self.backend.selected_deck(), 16.0),
                        KeyCode::Char(':') => {
                            self.backend.jump(self.backend.selected_deck(), -16.0)
                        }
                        KeyCode::Char('-') => self.backend.jump(self.backend.selected_deck(), 32.0),
                        KeyCode::Char('_') => {
                            self.backend.jump(self.backend.selected_deck(), -32.0)
                        }
                        KeyCode::Enter => {
                            if self.backend.state.screen == Screen::Log {
                                debug!("Enter! {:?}", key.kind);
                                self.tui_widget_state
                                    .transition(&tui_logger::TuiWidgetEvent::FocusKey);
                            } else {
                                self.backend.library_action(LibraryAction::Move {
                                    load: Some((self.backend.selected_deck(), false)),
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
                        KeyCode::Char('t') => {
                            if self.backend.state.library.sections.is_empty() {
                                continue;
                            }
                            self.backend.state.popup = PopupState::open_move_to_section(
                                &self.backend.state.library.items,
                                &self.backend.state.library.sections,
                            )
                        }
                        KeyCode::Char('z') => {
                            if self.backend.state.library.sections.is_empty() {
                                continue;
                            }
                            self.backend.state.popup = PopupState::open_jump_to_section(
                                &self.backend.state.library.items,
                                &self.backend.state.library.sections,
                            )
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
            #[allow(clippy::needless_range_loop)]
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
