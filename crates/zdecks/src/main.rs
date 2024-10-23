mod app;
mod egui_extension;
mod key_handling;
mod widgets;

use std::path::is_separator;

use app::App;
use eframe::{
    egui::{self, vec2, Color32, Label, Pos2, Rounding, Sense, Stroke, TextBuffer, Ui, Vec2},
    Frame,
};
use key_handling::on_raw_input_hook;
use tracing::{debug, info};
use widgets::{
    decks::DeckWidget,
    library::{LibraryWidget, SIGNAL_LIBRARY_CURRENT_AMOUNT_ITEMS},
};

fn main() {
    tracing_subscriber::fmt::init();

    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "librecdj",
        native_options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
    .expect("Failed starting gui");
}
