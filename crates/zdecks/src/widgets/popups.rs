use eframe::egui::{
    self, pos2, vec2, Color32, Rect, RichText, Rounding, Sense, Shape, Stroke, TextWrapMode, Vec2,
};
use libbackend::state::PopupState;

use crate::egui_extension::LibreCDJUI;

pub struct Popup<'a> {
    popup_state: &'a PopupState,
}

impl<'a> Popup<'a> {
    pub fn new(popup_state: &'a PopupState) -> Self {
        Self { popup_state }
    }
}

impl egui::Widget for Popup<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let MAX_WIDTH = 300.0;
        let MAX_HEIGHT = 200.0;
        let MARGIN = 5.0;
        let MIN_ITEM_HEIGHT = 10.0;

        let pos = egui::pos2(
            ui.window_width() - MAX_WIDTH - MARGIN,
            ui.window_height() - MAX_HEIGHT - MARGIN,
        );
        egui::Area::new(egui::Id::new("popup"))
            .fixed_pos(pos)
            .show(ui.ctx(), |ui| {
                ui.label(RichText::new("Main Menu").background_color(Color32::WHITE));
                egui::Frame::new()
                    .fill(egui::Color32::WHITE)
                    .stroke(Stroke::new(1.0, Color32::BLACK))
                    .show(ui, |ui| {
                        ui.add_full_space(vec2(MAX_WIDTH, MAX_HEIGHT), |ui| {
                            match self.popup_state {
                                PopupState::AddToPlaylist(add_to_playlist_state) => {
                                    let available_height = ui.available_height();
                                    println!("available_height={available_height}");
                                    let height = available_height - 40.0;
                                    let count_fitting_items =
                                        (height / MIN_ITEM_HEIGHT).floor() as usize;
                                    println!("count_fitting_items={count_fitting_items}");

                                    let virtual_list_range = {
                                        let half_fitting_items = count_fitting_items / 2;
                                        let selected = add_to_playlist_state.vlist.selected as i64;
                                        let start = selected - half_fitting_items as i64;
                                        let end = selected - 1 + half_fitting_items as i64;
                                        println!("selected={selected} start={start} end={end}");
                                        (start, end)
                                    };

                                    let real_item_height = height / (count_fitting_items as f32);
                                    let width = ui.available_width();
                                    for library_item_index in
                                        virtual_list_range.0..=virtual_list_range.1
                                    {
                                        ui.add_horizontal_full_space(
                                            Vec2::new(width, real_item_height),
                                            |ui| {
                                                ui.add_full_space(
                                                    Vec2::new(width, real_item_height),
                                                    |ui| {
                                                        // ui.set_min_width(width);
                                                        ui.style_mut().wrap_mode =
                                                            Some(TextWrapMode::Truncate);
                                                        if library_item_index < 0
                                                            || library_item_index
                                                                >= add_to_playlist_state
                                                                    .vlist
                                                                    .items
                                                                    .len()
                                                                    as i64
                                                        {
                                                            ui.label("...");
                                                        } else {
                                                            let playlist_name =
                                                                &add_to_playlist_state.vlist.items
                                                                    [library_item_index as usize]
                                                                    .name;
                                                            let mut rich_text =
                                                                RichText::new(playlist_name);
                                                            let is_selected = library_item_index
                                                                == add_to_playlist_state
                                                                    .vlist
                                                                    .selected
                                                                    as i64;
                                                            if is_selected {
                                                                rich_text =
                                                                    rich_text.color(Color32::RED)
                                                            }
                                                            ui.label(rich_text);
                                                        }
                                                    },
                                                );
                                            },
                                        );
                                    }

                                    println!("available_height={available_height}");
                                }
                                PopupState::DeletePlaylistItem(delete_playlist_item_state) => {
                                    todo!()
                                }
                                PopupState::MainMenu(main_menu_state) => {
                                    ui.label("[a] add to playlist");
                                    ui.label("[d] delete playlist item");
                                    ui.label("[j] Jump to Playlist Section");
                                    ui.label("[m] Move to Section");
                                    ui.label("[q] quit");
                                }
                                PopupState::MoveToM3USection(move_to_section_state) => todo!(),
                                PopupState::JumpToM3USection(jump_to_section_state) => todo!(),
                            }
                        });
                    });
            });
        ui.response()
    }
}
