use std::path::Path;
use crate::AudioClip;
use crate::AudioClipPlay;
use crate::AudioEngineToGUIMessage;
use rtrb::Consumer;
use crate::GuiToAudioMessage;
use tui::widgets::Block;
use tui::buffer::Buffer;
use tui::layout::Rect;
use tui::widgets::Widget;
use tui_logger::TuiLoggerSmartWidget;
use tui_logger::TuiLoggerLevelOutput;
use crossterm::{
    event::{self, Event, KeyCode},
};
use tui_logger;


use std::{
    io,
    time::{Duration, Instant},
};
use tui::{
    backend::{Backend},
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Borders, BorderType},
    Frame, Terminal,
};



pub struct App {
    show_log: bool,
    to_audio_tx: rtrb::Producer<GuiToAudioMessage>,
    from_audio_rx: Consumer<AudioEngineToGUIMessage>,
    garbage_collector: basedrop::Handle,
    sample_rate: usize,
    buffer_size_frames: usize,
    time_elapsed: f32,
    decks: [Deck; 4]
}

impl App {
    pub fn new(to_audio_tx: rtrb::Producer<GuiToAudioMessage>, from_audio_rx: Consumer<AudioEngineToGUIMessage>, garbage_collector: basedrop::Handle) -> App {

        let deck_a = Deck {
            deck_short: 'A',
            artist: "Rene Wise".to_string(),
            title: "Loud Colors".to_string(),
            bpm: 128.0,
            key: "b#".to_string(),
            tempo: 0.0,
            length: (5*60+50) as f32,
            playhead: 0.0
        };
        let deck_b = Deck {
            deck_short: 'B',
            artist: "Setaoc Mass".to_string(),
            title: "Test".to_string(),
            bpm: 128.0,
            key: "b#".to_string(),
            tempo: 0.0,
            length: (5*60+50) as f32,
            playhead: 0.0
        };
        let deck_c = Deck {
            deck_short: 'C',
            artist: "Setaoc Mass".to_string(),
            title: "Test".to_string(),
            bpm: 128.0,
            key: "b#".to_string(),
            tempo: 0.0,
            length: (5*60+50) as f32,
            playhead: 0.0
        };
        let deck_d = Deck {
            deck_short: 'D',
            artist: "Setaoc Mass".to_string(),
            title: "Test".to_string(),
            bpm: 128.0,
            key: "b#".to_string(),
            tempo: 0.0,
            length: (5*60+50) as f32,
            playhead: 0.0
        };
        App {
            show_log: false,
            to_audio_tx,
            from_audio_rx,
            garbage_collector,
            sample_rate: 0,
            buffer_size_frames: 0,
            time_elapsed: 0.0,
            decks: [deck_a, deck_b, deck_c, deck_d]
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
        while let Ok(message) = app.from_audio_rx.pop() {
            match message {
                AudioEngineToGUIMessage::BufferSizeChanged(buffer_size_frames) => {
                    debug!("BufferSizeChanged: {}", buffer_size_frames);
                    app.buffer_size_frames = buffer_size_frames;
                },
                AudioEngineToGUIMessage::SampleRateChanged(sample_rate) => {
                    debug!("SampleRateChanged: {}", sample_rate);
                    app.sample_rate = sample_rate;
                },
                AudioEngineToGUIMessage::ElapsedTime(time) => {
                    app.time_elapsed = time;
                    //info!("ElapsedTime: {}", time);
                },
                AudioEngineToGUIMessage::Playheads(playheads) => {
                    for i in 0..playheads.len() {
                        app.decks[i].playhead = playheads[i];
                    }
                }
            }

        }
        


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
                    KeyCode::F(12) => {
                        app.show_log = !app.show_log;
                    },
                    KeyCode::Char('w') => {
                        app.to_audio_tx.push(
                            GuiToAudioMessage::PlayPauseClip {
                                deck_index: 0,
                                play: AudioClipPlay::Trigger
                            }
                        )
                        .expect("GUI to audio channel full!");
                    }
                    KeyCode::Char('a') => {
                        app.to_audio_tx.push(
                            GuiToAudioMessage::ClipMoved {
                                deck_index: 0,
                                diff_seconds: -0.1

                            }
                        )
                        .expect("GUI to audio channel full!");
                    }
                    KeyCode::Char('s') => {
                        app.to_audio_tx.push(
                            GuiToAudioMessage::ClipMoved {
                                deck_index: 0,
                                diff_seconds: -0.05

                            }
                        )
                        .expect("GUI to audio channel full!");
                    }
                    KeyCode::Char('d') => {
                        app.to_audio_tx.push(
                            GuiToAudioMessage::ClipMoved {
                                deck_index: 0,
                                diff_seconds: 0.05

                            }
                        )
                        .expect("GUI to audio channel full!");
                    }
                    KeyCode::Char('f') => {
                        app.to_audio_tx.push(
                            GuiToAudioMessage::ClipMoved {
                                deck_index: 0,
                                diff_seconds: 0.1

                            }
                        )
                        .expect("GUI to audio channel full!");
                    }
                    KeyCode::Char('k') => {
                        let dialog_opened = std::time::Instant::now();
                        let start_on_timeline_seconds = app.time_elapsed + dialog_opened.elapsed().as_secs_f32();
                        let audio_clip = AudioClip::new(
                           Path::new("/home/kerle/Musik/Techno/5th/Blenk - Dubjam.mp3".into()),
                           app.sample_rate,
                           app.buffer_size_frames,
                            start_on_timeline_seconds,
                            0.0,
                            None,
                        );

                        app.to_audio_tx.push(GuiToAudioMessage::LoadClip {
                            deck_index: 0,
                            clip: audio_clip,
                        })
                        .expect("GUI to audio channel full!");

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


    if app.show_log {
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
    f.render_widget(app.decks[0].clone(), chunks[0]); 
    f.render_widget(app.decks[1].clone(), chunks[1]); 
    f.render_widget(app.decks[2].clone(), chunks[2]); 
    f.render_widget(app.decks[3].clone(), chunks[3]); 
}


#[derive(Clone)]
struct Deck {
    deck_short: char,
    artist: String,
    title: String,
    bpm: f32,
    key: String,
    tempo: f32,
    length: f32,
    playhead: f32
}

impl Widget for Deck {
    fn render(self, area: Rect, mut buf: &mut Buffer) {
        let block = Block::default()
            .title(format!(" {} - {} ", self.artist, self.title))
            .borders(Borders::TOP | Borders::LEFT)
            .border_style(Style::default().fg(Color::Black))
            .border_type(BorderType::Plain)
            .style(Style::default());

        block.render(area, &mut buf);
        buf.set_string(area.x, area.y + 2, self.deck_short.to_string(), Style::default());

        buf.set_string(area.x + 2, area.y + 1, format!("{} / {}", format_time_elapsed(self.playhead), format_time_length(self.length)), Style::default());
        buf.set_string(area.x + 2, area.y + 2, format!("{}{}% {} BPM ", if self.tempo < 0.0 { '-' } else { '+' }, self.tempo, self.bpm), Style::default());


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
