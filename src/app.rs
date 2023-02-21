use crate::ui;
use crate::{
    AudioClipPlay, AudioEngine, AudioEngineDispatcher, AudioEngineToGUIMessage, GuiToAudioMessage,
    JackBackend,
};
use crossterm::event::{self, Event, KeyCode};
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
}

pub struct App {
    pub audio_engine_dispatcher: AudioEngineDispatcher,
    pub state: AppState,
    pub jack_backend: JackBackend,
}

impl App {
    pub fn new() -> App {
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

    pub fn on_tick(&mut self) {}

    pub fn run<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> io::Result<()> {
        let mut last_tick = Instant::now();
        loop {
            self.audio_engine_dispatcher.calculate_state();

            terminal.draw(|f| ui(f, self))?;

            let timeout = TICK_RATE
                .checked_sub(last_tick.elapsed())
                .unwrap_or_else(|| Duration::from_secs(0));
            if event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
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
                            self.audio_engine_dispatcher
                                .play_pause(self.state.selected_deck, AudioClipPlay::Trigger);
                        }
                        KeyCode::Char('a') => {
                            self.audio_engine_dispatcher
                                .seek(self.state.selected_deck, -0.1);
                        }
                        KeyCode::Char('s') => {
                            self.audio_engine_dispatcher
                                .seek(self.state.selected_deck, -10.0);
                        }
                        KeyCode::Char('d') => {
                            self.audio_engine_dispatcher
                                .seek(self.state.selected_deck, 0.1);
                        }
                        KeyCode::Char('f') => {
                            self.audio_engine_dispatcher
                                .seek(self.state.selected_deck, 10.0);
                        }
                        KeyCode::Char('k') => {
                            self.audio_engine_dispatcher.load_clip(self.state.selected_deck, "/home/kerle/Musik/Techno/2023/Februar/07-arthur_robert_-_achiever-tr.mp3".to_string());
                        }
                        KeyCode::Char('y') => {
                            self.audio_engine_dispatcher
                                .tempo(self.state.selected_deck, 0.01);
                        }
                        KeyCode::Char('x') => {
                            self.audio_engine_dispatcher
                                .tempo(self.state.selected_deck, 0.001);
                        }
                        KeyCode::Char('c') => {
                            self.audio_engine_dispatcher
                                .tempo(self.state.selected_deck, -0.001);
                        }
                        KeyCode::Char('v') => {
                            self.audio_engine_dispatcher
                                .tempo(self.state.selected_deck, -0.01);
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
}
