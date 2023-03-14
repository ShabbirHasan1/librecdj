use crate::{ui, Library, LibraryAction, LibraryItem, LibraryState};
use crate::{
    AudioEngine, AudioEngineDispatcher, AudioEngineToGUIMessage, GuiToAudioMessage, JackBackend,
};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use libplayer::{Direction, FileInfo};
use std::path::Path;
use std::{
    io,
    time::{Duration, Instant},
};
use tui::{backend::Backend, Terminal};

const TICK_RATE: Duration = Duration::from_millis(1000 / 30);

#[derive(Default)]
pub struct AppState {
    pub show_log: bool,
    pub selected_deck: usize,
    pub library_state: LibraryState,
}

pub struct App {
    pub audio_engine_dispatcher: AudioEngineDispatcher,
    pub state: AppState,
    pub jack_backend: JackBackend,
    pub library: Library,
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
            library: Library::new(),
        }
    }
}
impl App {
    pub fn on_tick(&mut self) {}

    pub fn run<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> io::Result<()> {
        let mut last_tick = Instant::now();
        loop {
            self.audio_engine_dispatcher.calculate_state();

            self.library.update(&mut self.state.library_state);

            terminal.draw(|f| ui(f, self))?;

            let timeout = TICK_RATE
                .checked_sub(last_tick.elapsed())
                .unwrap_or_else(|| Duration::from_secs(0));
            if event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
                    debug!("Key press: {:?} {:?}", key.code, key.kind);
                    if key.code == KeyCode::Char('Q') && key.kind == KeyEventKind::Press {
                        self.audio_engine_dispatcher.deck_action(
                            self.state.selected_deck,
                            libplayer::PlayerAction::Cue(libplayer::CueKind::Reset, None),
                        );
                        continue;
                    } else if key.code == KeyCode::Char('q') {
                        self.audio_engine_dispatcher.deck_action(
                            self.state.selected_deck,
                            libplayer::PlayerAction::Cue(
                                if key.kind == KeyEventKind::Press {
                                    libplayer::CueKind::Press
                                } else {
                                    libplayer::CueKind::Release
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
                                libplayer::PlayerAction::Nudge(libplayer::NudgeKind::Disable),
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
                                0.1
                            } else {
                                0.2
                            };
                        let tempo_paused =
                            if key.code == KeyCode::Char('a') || key.code == KeyCode::Char('f') {
                                0.01
                            } else {
                                0.2
                            };
                        self.audio_engine_dispatcher.deck_action(
                            self.state.selected_deck,
                            libplayer::PlayerAction::Nudge(libplayer::NudgeKind::Enable {
                                direction,
                                tempo_playing,
                                tempo_paused,
                            }),
                        );
                    }
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }
                    match key.code {
                        KeyCode::Esc => {
                            return Ok(());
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
                            self.state.show_log = !self.state.show_log;
                        }
                        KeyCode::Char('w') => {
                            self.audio_engine_dispatcher.deck_action(
                                self.state.selected_deck,
                                libplayer::PlayerAction::Play(None, None),
                            );
                        }
                        KeyCode::Char('y') | KeyCode::Char('z') => {
                            self.audio_engine_dispatcher
                                .tempo(self.state.selected_deck, 0.01);
                        }
                        KeyCode::Char('x') => {
                            self.audio_engine_dispatcher
                                .tempo(self.state.selected_deck, 0.0001);
                        }
                        KeyCode::Char('c') => {
                            self.audio_engine_dispatcher
                                .tempo(self.state.selected_deck, -0.0001);
                        }
                        KeyCode::Char('v') => {
                            self.audio_engine_dispatcher
                                .tempo(self.state.selected_deck, -0.01);
                        }
                        KeyCode::Char('u') => {
                            debug!("U: {:?}", key.state);
                        }
                        KeyCode::Char('<') => {
                            let bpm = self.audio_engine_dispatcher.state.decks
                                [self.state.selected_deck]
                                .metadata
                                .bpm;
                            {
                                self.audio_engine_dispatcher.jump(
                                    self.state.selected_deck,
                                    -32.0,
                                    bpm as f32,
                                )
                            }
                        }
                        KeyCode::Char('>') => {
                            let bpm = self.audio_engine_dispatcher.state.decks
                                [self.state.selected_deck]
                                .metadata
                                .bpm;
                            {
                                self.audio_engine_dispatcher.jump(
                                    self.state.selected_deck,
                                    32.0,
                                    bpm as f32,
                                )
                            }
                        }
                        KeyCode::Char(',') => {
                            let bpm = self.audio_engine_dispatcher.state.decks
                                [self.state.selected_deck]
                                .metadata
                                .bpm;
                            {
                                self.audio_engine_dispatcher.jump(
                                    self.state.selected_deck,
                                    -1.0,
                                    bpm as f32,
                                )
                            }
                        }
                        KeyCode::Char('.') => {
                            let bpm = self.audio_engine_dispatcher.state.decks
                                [self.state.selected_deck]
                                .metadata
                                .bpm;
                            {
                                self.audio_engine_dispatcher.jump(
                                    self.state.selected_deck,
                                    1.0,
                                    bpm as f32,
                                )
                            }
                        }
                        KeyCode::Enter => {
                            let selected_library_item =
                                &self.state.library_state.items[self.state.library_state.selected];
                            if let LibraryItem::File(name) = selected_library_item {
                                let path =
                                    Path::new(&self.state.library_state.path).join(name.clone());
                                self.audio_engine_dispatcher.load_clip(
                                    self.state.selected_deck,
                                    path.to_string_lossy().to_string(),
                                );
                            }
                        }
                        KeyCode::Up => {
                            self.library
                                .dispatch(LibraryAction::Up)
                                .expect("Dispatch failed");
                        }
                        KeyCode::Down => {
                            self.library
                                .dispatch(LibraryAction::Down)
                                .expect("Dispatch failed");
                        }
                        KeyCode::Right => {
                            self.library
                                .dispatch(LibraryAction::Select)
                                .expect("Dispatch failed");
                        }
                        KeyCode::Left => {
                            self.library
                                .dispatch(LibraryAction::Back)
                                .expect("Dispatch failed");
                        }
                        _ => {}
                    }
                }
            }

            //trace!("{:?}", self.audio_engine_dispatcher.state);
            if last_tick.elapsed() >= TICK_RATE {
                self.on_tick();
                last_tick = Instant::now();
            }
        }
    }
}
