use eframe::egui::{self, Vec2};
use libbackend::state::Deck;

use crate::egui_extension::LibreCDJUI;

pub struct DeckWidget<'a> {
    decks: &'a [Deck; 4],
}

impl<'a> DeckWidget<'a> {
    pub fn new(decks: &'a [Deck; 4]) -> Self {
        Self { decks }
    }

    pub fn add_single_deck(&mut self, ui: &mut egui::Ui, deck_index: usize) -> egui::Response {
        ui.label(format!("{:?}", self.decks[deck_index].metadata))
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
