use crossterm::event::{self, KeyCode};
use std::{
    collections::HashMap,
    io,
    time::{Duration, Instant},
};
use tui::Terminal;
use tui_logger::TuiWidgetState;

use crate::{key::HandleKeyEvent, ui::ui};
use libbackend::{
    audio_engine::{AudioEngine, AudioEngineToGUIMessage, GuiToAudioMessage},
    backend::Backend,
    jack::JackBackend,
    libplayer::BeatPosition,
};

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
                match self.handle_key(&mut is_press, terminal)? {
                    HandleKeyEvent::Continue => continue,
                    HandleKeyEvent::Noop => (),
                    HandleKeyEvent::Break => break Ok(()),
                };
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
