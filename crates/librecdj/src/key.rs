use std::{collections::HashMap, io, path::Path, time::Duration};

use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    terminal,
};
use libbackend::{
    libplayer::{CueKind, Direction, LoopKind, NudgeKind, PlayerAction},
    library::{add_to_m3u, LibraryAction, LibraryItem, Position},
    state::{
        AddToPlaylistState, DeletePlaylistItemState, JumpToSectionState, MainMenuState,
        MoveToSectionState, PopupState, Screen, WaveformMode,
    },
};
use tracing::{debug, trace};
use tui::Terminal;

use crate::{app::App, metadata::edit_metadata_with_editor, ui::LIBRARY_HEIGHT};

pub enum HandleKeyEvent {
    Continue,
    Noop,
    Break,
}

impl App {
    pub fn handle_key<B: tui::backend::Backend>(
        &mut self,
        is_press: &mut HashMap<KeyCode, bool>,
        terminal: &mut Terminal<B>,
    ) -> io::Result<HandleKeyEvent> {
        macro_rules! cont {
            () => {
                return Ok(HandleKeyEvent::Continue)
            };
        }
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
                return Ok(HandleKeyEvent::Break);
            }

            // Handle AddToPlaylist popup
            if let Some(PopupState::AddToPlaylist(AddToPlaylistState { selected, items })) =
                &mut self.backend.state.popup
            {
                if key.code == KeyCode::Esc && key.kind == KeyEventKind::Press {
                    self.backend.state.popup = None;
                    cont!();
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
                        &self.backend.state.library.items[self.backend.state.library.selected];
                    let selected_playlist = &items[*selected];

                    let library_item_path = match selected_library_item {
                        LibraryItem::Dir(_) => cont!(),
                        LibraryItem::File { path, .. } => path,
                        LibraryItem::Section { name: _ } => cont!(),
                    };

                    add_to_m3u(
                        Path::new(&selected_playlist.path),
                        Path::new(&library_item_path),
                    )
                    .ok();
                    self.backend.state.popup = None;
                    cont!();
                };
                cont!();
            }

            {
                if let Some(PopupState::MoveToM3USection(MoveToSectionState { selected, items })) =
                    &mut self.backend.state.popup
                {
                    if key.code == KeyCode::Esc && key.kind == KeyEventKind::Press {
                        self.backend.state.popup = None;
                        cont!();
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
                if let Some(PopupState::MoveToM3USection(MoveToSectionState { selected, items })) =
                    &self.backend.state.popup
                {
                    if key.code == KeyCode::Enter && key.kind == KeyEventKind::Press {
                        let selected_section_id = &items[*selected];

                        self.backend.library_action(LibraryAction::MoveItem(
                            Position::EndOfSection(selected_section_id.1),
                        ));
                        self.backend.state.popup = None;
                        cont!();
                    };
                    cont!();
                }
            }

            {
                if let Some(PopupState::JumpToM3USection(JumpToSectionState { selected, items })) =
                    &mut self.backend.state.popup
                {
                    if key.code == KeyCode::Esc && key.kind == KeyEventKind::Press {
                        self.backend.state.popup = None;
                        cont!();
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
                if let Some(PopupState::JumpToM3USection(JumpToSectionState { selected, items })) =
                    &self.backend.state.popup
                {
                    if key.code == KeyCode::Enter && key.kind == KeyEventKind::Press {
                        let selected_section_id = &items[*selected];

                        self.backend.library_action(LibraryAction::Move {
                            position: Position::StartOfSection(selected_section_id.1),
                            load: None,
                        });
                        self.backend.state.popup = None;
                        cont!();
                    };
                    cont!();
                }
            }

            if let Some(PopupState::MainMenu(_main_menu_state)) = &mut self.backend.state.popup {
                // TODO: Fix
                if key.code == KeyCode::F(1) && key.kind == KeyEventKind::Press {
                    cont!();
                }
                self.backend.state.popup = None;
            }

            // Handle DeletePlaylistItemPopup
            if let Some(PopupState::DeletePlaylistItem(DeletePlaylistItemState {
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
                cont!();
            }

            if key.code == KeyCode::Char('Q') && key.kind == KeyEventKind::Press {
                self.backend.deck_action(
                    self.backend.selected_deck(),
                    PlayerAction::Cue(CueKind::Reset, None),
                );
                cont!();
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
                cont!();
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
                    cont!();
                }
                let direction = if key.code == KeyCode::Char('a') || key.code == KeyCode::Char('s')
                {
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
                cont!();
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
                        cont!();
                    }
                }
                _ => {}
            }

            if key.kind != KeyEventKind::Press {
                cont!();
            }
            match key.code {
                KeyCode::End => {
                    self.backend.state.screen = match self.backend.state.screen {
                        Screen::Exit => return Ok(HandleKeyEvent::Break),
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
                            Some(PopupState::DeletePlaylistItem(DeletePlaylistItemState {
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
                KeyCode::Char('b') => self.backend.state.popup = PopupState::open_add_to_playlist(),
                KeyCode::Char('w') => {
                    self.backend
                        .deck_action(self.backend.selected_deck(), PlayerAction::Play(None, None));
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
                KeyCode::Char(':') => self.backend.jump(self.backend.selected_deck(), -16.0),
                KeyCode::Char('-') => self.backend.jump(self.backend.selected_deck(), 32.0),
                KeyCode::Char('_') => self.backend.jump(self.backend.selected_deck(), -32.0),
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
                    self.backend.state.waveform_mode = match self.backend.state.waveform_mode {
                        WaveformMode::Zoom => WaveformMode::Overview,
                        WaveformMode::Overview => WaveformMode::Zoom,
                    };
                }
                KeyCode::Char('g') => {
                    let library_item =
                        &self.backend.state.library.items[self.backend.state.library.selected];
                    let file_path = match &library_item {
                        LibraryItem::Dir(_) => cont!(),
                        LibraryItem::File { path, .. } => path,
                        LibraryItem::Section { .. } => cont!(),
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
                        cont!();
                    }
                    self.backend.state.popup = PopupState::open_move_to_section(
                        &self.backend.state.library.items,
                        &self.backend.state.library.sections,
                    )
                }
                KeyCode::Char('z') => {
                    if self.backend.state.library.sections.is_empty() {
                        cont!();
                    }
                    self.backend.state.popup = PopupState::open_jump_to_section(
                        &self.backend.state.library.items,
                        &self.backend.state.library.sections,
                    )
                }
                _ => {}
            }
        }
        Ok(HandleKeyEvent::Noop)
    }
}
