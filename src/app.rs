use crate::Deck;
use crate::JackBackend;
use crate::AudioEngine;
use crate::AudioEngineDispatcher;
use crate::AudioClipPlay;
use crate::AudioEngineToGUIMessage;
use crate::GuiToAudioMessage;
use tui::widgets::Block;
use tui::buffer::Buffer;
use tui::layout::Rect;
use tui::widgets::Widget;
use tui_logger::TuiLoggerSmartWidget;
use tui_logger::TuiLoggerLevelOutput;
use crossterm::event::{self, Event, KeyCode};
use tui_logger;


use std::{
    io,
    time::{Duration, Instant},
};
use tui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Borders, BorderType},
    Frame, Terminal,
};


pub struct AppState {
    show_log: bool,
    selected_deck: usize
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            show_log: false,
            selected_deck: 0
        }
    }
}

pub struct App {
    garbage_collector: basedrop::Handle,
    audio_engine_dispatcher: AudioEngineDispatcher,
    state: AppState,
    jack_backend: JackBackend
}

impl App {
    pub fn new(garbage_collector: basedrop::Handle) -> App {
        let (to_gui_tx, from_audio_rx) = rtrb::RingBuffer::<AudioEngineToGUIMessage>::new(2048);
        let (to_audio_tx, from_gui_rx) = rtrb::RingBuffer::<GuiToAudioMessage>::new(2048);
        let audio_engine = AudioEngine::new(to_gui_tx, from_gui_rx);
        let jack_backend = JackBackend::new(audio_engine);
        let audio_engine_dispatcher = AudioEngineDispatcher::new(from_audio_rx, to_audio_tx);

        App {
            garbage_collector,
            audio_engine_dispatcher,
            state: AppState::default(),
            jack_backend
        }
    }

    pub fn on_tick(&mut self) {
    }
}

pub fn run_app_loop<B: Backend>(
    terminal: &mut Terminal<B>,
    mut app: App,
    tick_rate: Duration,
) -> io::Result<()> {
    let mut last_tick = Instant::now();
    loop {
        app.audio_engine_dispatcher.calculate_state();

        terminal.draw(|f| ui(f, &app))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Esc => {
                        return Ok(());
                    },
                    KeyCode::F(1) => {
                        app.state.selected_deck = 0;
                    },
                    KeyCode::F(2) => {
                        app.state.selected_deck = 1;
                    },
                    KeyCode::F(3) => {
                        app.state.selected_deck = 2;
                    },
                    KeyCode::F(4) => {
                        app.state.selected_deck = 3;
                    },
                    KeyCode::F(12) => {
                        app.state.show_log = !app.state.show_log;
                    },
                    KeyCode::Char('w') => {
                        app.audio_engine_dispatcher.play_pause(app.state.selected_deck, AudioClipPlay::Trigger);
                    }
                    KeyCode::Char('a') => {
                        app.audio_engine_dispatcher.seek(app.state.selected_deck, -0.1);
                    }
                    KeyCode::Char('s') => {
                        app.audio_engine_dispatcher.seek(app.state.selected_deck, -10.0);
                    }
                    KeyCode::Char('d') => {
                        app.audio_engine_dispatcher.seek(app.state.selected_deck, 0.1);
                    }
                    KeyCode::Char('f') => {
                        app.audio_engine_dispatcher.seek(app.state.selected_deck, 10.0);
                    }
                    KeyCode::Char('k') => {
                        app.audio_engine_dispatcher.load_clip(app.state.selected_deck, "/home/kerle/Musik/Techno/5th/Blenk - Dubjam.mp3".to_string());

                    },
                    KeyCode::Char('y') => {
                        app.audio_engine_dispatcher.tempo(app.state.selected_deck, 0.01);
                    },
                    KeyCode::Char('x') => {
                        app.audio_engine_dispatcher.tempo(app.state.selected_deck, 0.001);
                    },
                    KeyCode::Char('c') => {
                        app.audio_engine_dispatcher.tempo(app.state.selected_deck, -0.001);
                    },
                    KeyCode::Char('v') => {
                        app.audio_engine_dispatcher.tempo(app.state.selected_deck, -0.01);
                    },
                    _ => {}
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            app.on_tick();
            last_tick = Instant::now();
        }
    }
}

pub fn ui<B: Backend>(f: &mut Frame<B>, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Length(5),
            Constraint::Length(5),
            Constraint::Length(5),
            Constraint::Length(80)
        ])
        .split(f.size());


    if app.state.show_log {
        let tui_sm = TuiLoggerSmartWidget::default()
            .style_error(Style::default().fg(Color::Red))
            .style_debug(Style::default().fg(Color::Green))
            .style_warn(Style::default().fg(Color::Yellow))
            .style_trace(Style::default().fg(Color::Magenta))
            .style_info(Style::default().fg(Color::Cyan))
            .output_separator(':')
            .output_timestamp(Some("%H:%M:%S".to_string()))
            .output_level(Some(TuiLoggerLevelOutput::Abbreviated))
            .output_target(true)
            .output_file(true)
            .output_line(true);
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(100)
            ])
        .split(f.size());
        f.render_widget(tui_sm, chunks[0]);
        return;
    }
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Length(5),
            Constraint::Length(5),
            Constraint::Length(5),
            Constraint::Length(80)
        ])
        .split(f.size());

    for i in 0..4 {
        let deck = app.audio_engine_dispatcher.state.decks[i].clone();
        let render_deck = RenderDeck::from_and_is_selected(deck, app.state.selected_deck == i);
        f.render_widget(render_deck, chunks[i]); 
    }
}


/*
 *
 *  61.0 => 01:01.0
 *
 */
pub fn format_time_elapsed(time_sec: f32) -> String {
    let minutes = (time_sec / 60.0) as i32;
    let seconds = (time_sec).rem_euclid(60.0) as i32;
    let miliseconds = (time_sec * 100.0).rem_euclid(100.0) as i32;
    format!("{:02}:{:02}.{:02}", minutes, seconds, miliseconds)
}
pub fn format_time_length(time_sec: f32) -> String {
    let minutes = (time_sec / 60.0) as i32;
    let seconds = (time_sec).rem_euclid(60.0) as i32;
    format!("{:02}:{:02}", minutes, seconds)
}

pub fn format_bpm(bpm: usize, tempo: f32) -> String {
    format!("{:.02}", bpm as f32 * (1.0 / tempo))
}

pub struct RenderDeck {
    is_selected: bool,
    deck: Deck
}

impl RenderDeck {
    fn from_and_is_selected(deck: Deck, is_selected: bool) -> Self {
        Self {
            is_selected,
            deck
        }
    }
}

impl From<Deck> for RenderDeck {
    fn from(deck: Deck) -> Self {
        Self {
            is_selected: false,
            deck
        }
    }
}

impl Widget for RenderDeck {
    fn render(self, area: Rect, mut buf: &mut Buffer) {
        let mut block = Block::default()
            
            .title(format!(" {} - {} ", self.deck.metadata.artist, self.deck.metadata.title))
            .borders(Borders::TOP | Borders::LEFT)

            .border_type(BorderType::Plain)
            .style(Style::default());

        if self.is_selected {
            block = block.border_style(Style::default().fg(Color::Green));
        } else {
            block = block.border_style(Style::default().fg(Color::Black));
        }

        block.render(area, &mut buf);
        buf.set_string(area.x, area.y + 2, self.deck.deck_short.to_string(), Style::default());

        buf.set_string(area.x + 2, area.y + 1, format!("{} / {}", format_time_elapsed(self.deck.playhead), format_time_length(self.deck.length)), Style::default());
        buf.set_string(area.x + 2, area.y + 2, format!("{}{:.03}% {} BPM ", if self.deck.tempo < 0.0 { '-' } else { '+' }, self.deck.tempo, format_bpm(self.deck.metadata.bpm, self.deck.tempo)), Style::default());

        buf.set_string(area.x + 2, area.y + 3, format!("{}", self.deck.metadata.comment), Style::default());


    }
}

#[cfg(test)]
mod tests {
    use crate::format_time_elapsed;

    #[test]
    fn test_format_time_elapsed() {
        assert_eq!(format_time_elapsed(1.0), "00:01.00".to_string());
        assert_eq!(format_time_elapsed(1.1), "00:01.10".to_string());
        assert_eq!(format_time_elapsed(60.0), "01:00.00".to_string());
        assert_eq!(format_time_elapsed(61.3), "01:01.30".to_string());
        assert_eq!(format_time_elapsed(61.03), "01:01.03".to_string());
    }
}
