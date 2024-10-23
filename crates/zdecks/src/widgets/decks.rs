use std::marker::PhantomData;

use eframe::egui::{self, Color32, Rounding, TextWrapMode, UiBuilder, Vec2};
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
        println!("decksize = {size}");
        {
            let this = &mut *ui;
            let (id, rect) = this.allocate_space(size);
            println!("rect={rect:?}");
            this.allocate_new_ui(UiBuilder::new().max_rect(rect), |ui| {
                println!("hello");
                ui.set_min_width(size.x);
                ui.set_min_height(size.y);
                ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
                ui.label(format!("{:?}", self.decks[0].metadata));
                ui.label(format!("{:?}", self.decks[1].metadata));
                ui.label(format!("{:?}", self.decks[2].metadata));
                ui.label(format!("{:?}", self.decks[3].metadata));
            })
        }
        .response
    }
}
