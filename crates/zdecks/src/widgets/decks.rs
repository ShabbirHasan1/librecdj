use std::marker::PhantomData;

use eframe::egui::{self, Vec2};
use libbackend::{libplayer::PlayerState, state::Deck};

use crate::egui_extension::LibreCDJUI;

pub struct DeckWidget<'a> {
    decks: &'a [Deck; 4],
}

impl<'a> DeckWidget<'a> {
    pub fn new(decks: &'a [Deck; 4]) -> Self {
        Self { decks }
    }
}

impl<'a> egui::Widget for DeckWidget<'a> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let decks_width = ui.available_size().x;
        let decks_height = ui.available_size().y / 2.0;
        let size = Vec2::new(decks_width, decks_height);
        ui.add_min_space(size, |ui| {
            ui.label(format!("xxx {}", self.decks[0].deck_short));
        })
        .response
    }
}
