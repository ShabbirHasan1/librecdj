use eframe::egui::{self, Color32, Layout, Pos2, Rect, Rounding, Sense, UiBuilder, Vec2};
use libbackend::{
    libplayer::BeatPosition,
    state::{Deck, WaveformMode},
};

use crate::egui_extension::LibreCDJUI;

pub struct DeckWidget<'a> {
    decks: &'a [Deck; 4],
    positions: &'a [BeatPosition; 5],
    waveform_mode: &'a WaveformMode,
}

const DECK_PADDING_LEFT: f32 = 28.0;
const DECK_HEIGHT: f32 = 100.0;

impl<'a> DeckWidget<'a> {
    pub fn new(
        decks: &'a [Deck; 4],
        positions: &'a [BeatPosition; 5],
        waveform_mode: &'a WaveformMode,
    ) -> Self {
        Self {
            decks,
            positions,
            waveform_mode,
        }
    }

    pub fn add_single_deck(&mut self, ui: &mut egui::Ui, deck_index: usize) {
        let deck = &self.decks[deck_index];
        let deck_position = &self.positions[deck_index];
        let metadata = &deck.metadata;

        let INFO_WIDTH = ui.available_width() * 0.2;

        ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
            // ui.label(format!("{:?}", self.decks[deck_index].metadata))
            ui.with_layout(Layout::top_down(egui::Align::Min), |ui| {
                let (_id, rect) = ui.allocate_space(Vec2::new(INFO_WIDTH, ui.available_height()));
                ui.allocate_new_ui(UiBuilder::new().max_rect(rect), |ui| {
                    // Label
                    let title = if metadata.artist.is_empty() && metadata.title.is_empty() {
                        " DISCHARGED ".to_string()
                    } else {
                        format!(" {} - {} ", metadata.artist, metadata.title)
                    };
                    ui.label(title);

                    // Position
                    let (position, duration) = if let Some(file_info) = deck.player_state.file_info
                    {
                        let position = deck.player_state.playhead_samples as f32
                            / file_info.sample_rate as f32;
                        let duration =
                            file_info.count_samples as f32 / file_info.sample_rate as f32;

                        (Some(position), Some(duration))
                    } else {
                        (None, None)
                    };
                    ui.label(format!(
                        "{} / {}",
                        if let Some(position) = position {
                            format_time_elapsed(position)
                        } else {
                            " --:--:--".to_string()
                        },
                        if let Some(duration) = duration {
                            format_time_length(duration)
                        } else {
                            "--:--".to_string()
                        }
                    ));

                    // Beat Position And Beat Size
                    ui.label(format_beat_position_and_beat_size(
                        deck_position.to_owned(),
                        deck.player_state.beat_size,
                    ));

                    // Tempo
                    let tempo = deck.player_state.tempo + deck.player_state.jogwheel_tempo;
                    ui.label(format!(
                        "{}{:.03}%     {:.02} BPM {}",
                        if tempo < 0.0 { '-' } else { '+' },
                        tempo,
                        deck.player_state.bpm().unwrap_or(0.0),
                        deck.metadata.key
                    ));

                    ui.label(format!("{}", metadata.comment));
                });
            });
            ui.add_full_space(
                Vec2::new(ui.available_width(), ui.available_height()),
                |ui| {
                    self.render_waveform(ui, deck_index);
                },
            );
        });
    }

    pub fn render_waveform(&mut self, ui: &mut egui::Ui, deck_index: usize) -> egui::Response {
        ui.painter()
            .rect_filled(ui.available_rect(), Rounding::default(), Color32::RED);
    }
}

impl egui::Widget for DeckWidget<'_> {
    fn ui(mut self, ui: &mut egui::Ui) -> egui::Response {
        let single_deck_height = DECK_HEIGHT;
        let single_deck_size = Vec2::new(ui.available_width(), single_deck_height);
        // println!("decksize = {size}");
        ui.vertical(|ui| {
            for deck_index in 0..4 {
                ui.add_full_space(single_deck_size, |ui| {
                    self.add_single_deck(ui, deck_index);
                });
            }
        })
        .response
    }
}

pub fn format_time_elapsed(time_sec: f32) -> String {
    let sign = if time_sec >= 0.0 { "+" } else { "-" };
    let time_sec = time_sec.abs();
    let minutes = (time_sec / 60.0) as i32;
    let seconds = (time_sec).rem_euclid(60.0) as i32;
    let miliseconds = (time_sec * 100.0).rem_euclid(100.0) as i32;
    format!("{}{:02}:{:02}.{:02}", sign, minutes, seconds, miliseconds)
}

pub fn format_time_length(time_sec: f32) -> String {
    let minutes = (time_sec / 60.0) as i32;
    let seconds = (time_sec).rem_euclid(60.0) as i32;
    format!("{:02}:{:02}", minutes, seconds)
}

pub fn format_beat_position_and_beat_size(beat_position: BeatPosition, beat_size: f32) -> String {
    let mut beat = format!("{:.01}", beat_position.beat());
    if beat == "5.0" {
        beat = "1.0".to_string();
    }
    format!(
        " {}      / {:.00}           Size: {:.00}",
        beat,
        beat_position.bar(4.0),
        beat_size
    )
}
