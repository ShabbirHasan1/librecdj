use eframe::egui::{self, Vec2};
use libbackend::{libplayer::BeatPosition, state::Deck};

use crate::egui_extension::LibreCDJUI;

pub struct DeckWidget<'a> {
    decks: &'a [Deck; 4],
    positions: &'a [BeatPosition; 5],
}

impl<'a> DeckWidget<'a> {
    pub fn new(decks: &'a [Deck; 4], positions: &'a [BeatPosition; 5]) -> Self {
        Self { decks, positions }
    }

    pub fn add_single_deck(&mut self, ui: &mut egui::Ui, deck_index: usize) -> egui::Response {
        let deck = &self.decks[deck_index];
        let deck_position = &self.positions[deck_index];
        let metadata = &deck.metadata;

        // Label
        let title = if metadata.artist.is_empty() && metadata.title.is_empty() {
            " DISCHARGED ".to_string()
        } else {
            format!(" {} - {} ", metadata.artist, metadata.title)
        };
        ui.label(title);

        // Position
        let (position, duration) = if let Some(file_info) = deck.player_state.file_info {
            let position = deck.player_state.playhead_samples as f32 / file_info.sample_rate as f32;
            let duration = file_info.count_samples as f32 / file_info.sample_rate as f32;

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

        ui.label(format!("{}", metadata.comment))
        // ui.label(format!("{:?}", self.decks[deck_index].metadata))
    }
}

impl egui::Widget for DeckWidget<'_> {
    fn ui(mut self, ui: &mut egui::Ui) -> egui::Response {
        let single_deck_height = ui.available_height() / 4.0;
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
