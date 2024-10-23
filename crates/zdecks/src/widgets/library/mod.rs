use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::{Arc, LazyLock};

use eframe::egui::{
    self, Align, Color32, Label, Layout, Rect, Rounding, Sense, TextWrapMode, Ui, UiBuilder, Vec2,
};
use eframe::wgpu::core::hal_api;
use libbackend::library;

const LIBRARY_PADDING_LEFT: f32 = 28.0;
const LIBRARY_COLUMN_SPACING: f32 = 28.0;
const LIBRARY_MIN_ITEM_HEIGHT: f32 = 20.0;

const COLOR_DECK_A: Color32 = Color32::LIGHT_BLUE;
const COLOR_DECK_B: Color32 = Color32::LIGHT_GREEN;
const COLOR_DECK_C: Color32 = Color32::LIGHT_YELLOW;
const COLOR_DECK_D: Color32 = Color32::LIGHT_RED;

pub fn selected_deck_to_color(deck: usize) -> Color32 {
    match deck {
        0 => COLOR_DECK_A,
        1 => COLOR_DECK_B,
        2 => COLOR_DECK_C,
        3 => COLOR_DECK_D,
        _ => COLOR_DECK_A,
    }
}

pub static SIGNAL_LIBRARY_CURRENT_AMOUNT_ITEMS: LazyLock<Arc<AtomicU16>> =
    LazyLock::new(|| Arc::new(AtomicU16::new(0)));

pub struct LibraryWidget<'a> {
    pub library_state: &'a libbackend::library::LibraryState,
    pub selected_deck: usize,
}

use libbackend::backend::Backend;
impl<'a> LibraryWidget<'a> {
    pub fn new(backend: &'a Backend) -> Self {
        Self {
            library_state: &backend.state.library,
            selected_deck: backend.selected_deck(),
        }
    }
}

impl<'a> egui::Widget for LibraryWidget<'a> {
    fn ui(mut self, ui: &mut Ui) -> egui::Response {
        let clip_rect = ui.clip_rect();
        ui.style_mut().spacing.item_spacing = Vec2::new(0.0, 0.0);
        ui.painter()
            .rect_filled(clip_rect, Rounding::default(), Color32::WHITE);

        let mut response = ui.allocate_rect(clip_rect, egui::Sense::click());

        ui.allocate_ui_at_rect(clip_rect, |ui| {
            let height = clip_rect.height();
            let width = clip_rect.width();
            use egui::{Align, Layout};
            ui.horizontal(|ui| {
                let (rect, mut response) =
                    ui.allocate_exact_size(Vec2::new(width, 40.0), egui::Sense::click());
                ui.allocate_ui_at_rect(rect, |ui| {
                    ui.add_space(LIBRARY_PADDING_LEFT);
                    ui.label(&self.library_state.path)
                });
            });
            let height = height - 40.0;
            let count_fitting_items = (height / LIBRARY_MIN_ITEM_HEIGHT).floor() as usize;
            SIGNAL_LIBRARY_CURRENT_AMOUNT_ITEMS.store(
                TryInto::<u16>::try_into(count_fitting_items).expect("U16 to small") + 1,
                Ordering::Relaxed,
            );

            let virtual_list_range = {
                let half_fitting_items = count_fitting_items / 2;
                let selected = self.library_state.selected as i64;
                let start = selected - half_fitting_items as i64;
                let end = selected - 1 + half_fitting_items as i64;
                (start, end)
            };
            let real_item_height = height / (count_fitting_items as f32);

            let first_item_display = self
                .library_state
                .selected
                .saturating_sub(count_fitting_items.saturating_sub(1) / 2);

            let last_item_display = first_item_display + (count_fitting_items - 1);
            for library_item_index in virtual_list_range.0..=virtual_list_range.1 {
                ui.horizontal(|ui| {
                    let (rect, mut response) = ui.allocate_exact_size(
                        Vec2::new(width, real_item_height),
                        egui::Sense::click(),
                    );
                    ui.allocate_ui_at_rect(rect, |ui| {
                        self.item(ui, library_item_index);
                    });
                });
            }
        });

        response
    }
}

impl<'a> LibraryWidget<'a> {
    pub fn item(&mut self, ui: &mut Ui, library_item_index: i64) {
        let item_space = ui.available_rect_before_wrap();

        if library_item_index > self.library_state.items.len() as i64 - 1
            || library_item_index < 0
            || self.library_state.items.is_empty()
        {
            ui.painter()
                .rect_filled(item_space, Rounding::default(), Color32::WHITE);
            ui.add_space(LIBRARY_PADDING_LEFT);
            ui.add_sized([30.0, item_space.height()], Label::new("..."));
            return;
        }
        let library_item_index: usize = library_item_index as usize;
        if let Some(item) = self.library_state.items.get(library_item_index) {
            let is_selected = library_item_index == self.library_state.selected;

            ui.painter().rect_filled(
                item_space,
                Rounding::default(),
                if is_selected {
                    selected_deck_to_color(self.selected_deck)
                } else {
                    Color32::WHITE
                },
            );

            let mut render_library_item =
                |bpm: f32, key: &str, artist: &str, track_title: &str, comment: &str| {
                    ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
                    ui.style_mut().override_text_valign = Some(egui::Align::Min);
                    ui.add_space(LIBRARY_PADDING_LEFT);
                    ui.allocate_ui_with_layout(
                        Vec2::new(40.0, item_space.height()),
                        Layout::top_down(Align::Min),
                        |ui| ui.label(format!("{:.2}", bpm)),
                    );
                    ui.add_space(LIBRARY_COLUMN_SPACING);
                    ui.allocate_ui_with_layout(
                        Vec2::new(100.0, item_space.height()),
                        Layout::top_down(Align::Min),
                        |ui| ui.label(key),
                    );
                    ui.add_space(LIBRARY_COLUMN_SPACING);
                    ui.allocate_ui_with_layout(
                        Vec2::new(200.0, item_space.height()),
                        Layout::top_down(Align::Min),
                        |ui| ui.label(artist),
                    );
                    ui.add_space(LIBRARY_COLUMN_SPACING);
                    ui.allocate_ui_with_layout(
                        Vec2::new(200.0, item_space.height()),
                        Layout::top_down(Align::Min),
                        |ui| ui.label(track_title),
                    );
                    ui.add_space(LIBRARY_COLUMN_SPACING);
                    ui.allocate_ui_with_layout(
                        Vec2::new(200.0, item_space.height()),
                        Layout::top_down(Align::Min),
                        |ui| ui.add(Label::new(comment).truncate()),
                    );
                };
            match item {
                libbackend::library::LibraryItem::Dir(dir_name) => {
                    ui.add_space(LIBRARY_PADDING_LEFT);
                    ui.add_sized([40.0, item_space.height()], Label::new(dir_name));
                }
                libbackend::library::LibraryItem::File {
                    name,
                    path,
                    metadata,
                } => {
                    let bpm = metadata.as_ref().map(|m| m.bpm.clone()).unwrap_or(0.0);
                    let key = metadata
                        .as_ref()
                        .map(|m| m.key.clone())
                        .unwrap_or("".into());
                    let artist = metadata
                        .as_ref()
                        .map(|m| m.artist.clone().to_string())
                        .unwrap_or(name.to_string());
                    let title = metadata
                        .as_ref()
                        .map(|m| m.title.clone().to_string())
                        .unwrap_or("".to_string());
                    let comment = metadata
                        .as_ref()
                        .map(|m| m.comment.clone().to_string())
                        .unwrap_or("".to_string());
                    render_library_item(bpm, &key, &artist, &title, &comment);
                }

                libbackend::library::LibraryItem::Section { name } => {
                    ui.add_space(LIBRARY_PADDING_LEFT);
                    ui.add_sized(
                        [40.0, item_space.height()],
                        Label::new(format!("-- {} --", name)),
                    );
                }
            }
        } else {
            ui.painter()
                .rect_filled(item_space, Rounding::default(), Color32::WHITE);
        }
    }
}
