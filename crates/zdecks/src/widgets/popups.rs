use eframe::egui::{self, vec2, Color32, FontId, RichText, Stroke, TextWrapMode, Ui, Vec2};
use libbackend::state::{move_to_section, virtual_list::VirtualList, PopupState};

use crate::egui_extension::LibreCDJUI;

pub struct Popup<'a> {
    popup_state: &'a PopupState,
}

impl<'a> Popup<'a> {
    pub fn new(popup_state: &'a PopupState) -> Self {
        Self { popup_state }
    }

    fn draw_vlist<T>(
        ui: &mut Ui,
        max_height: f32,
        vlist: &VirtualList<T>,
        label_fn: impl Fn(&T) -> String,
    ) {
        let available_height = max_height;
        let row_height: f32 = ui.fonts(|fonts| fonts.row_height(&FontId::default()));
        let height = available_height;
        let count_fitting_items = (height / row_height).floor() as usize;

        let real_item_height = height / (count_fitting_items as f32);
        let width = ui.available_width();
        for library_item_index in vlist.range(count_fitting_items) {
            ui.add_horizontal_full_space(Vec2::new(width, real_item_height), |ui| {
                ui.add_full_space(Vec2::new(width, real_item_height), |ui| {
                    // ui.set_min_width(width);
                    ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
                    if library_item_index < 0 || library_item_index >= vlist.len() as i64 {
                        ui.label("...");
                    } else {
                        let playlist_name = label_fn(&vlist.items[library_item_index as usize]);
                        let mut rich_text = RichText::new(playlist_name);
                        let is_selected = library_item_index == vlist.selected as i64;
                        if is_selected {
                            rich_text = rich_text.color(Color32::RED)
                        }
                        ui.label(rich_text);
                    }
                });
            });
        }
    }
}

impl egui::Widget for Popup<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        const MAX_WIDTH: f32 = 300.0;
        const MAX_HEIGHT: f32 = 200.0;
        const MARGIN: f32 = 5.0;

        let pos = egui::pos2(
            ui.window_width() - MAX_WIDTH - MARGIN,
            ui.window_height() - MAX_HEIGHT - MARGIN,
        );
        egui::Area::new(egui::Id::new("popup"))
            .fixed_pos(pos)
            .show(ui.ctx(), |ui| {
                let menu_name = match &self.popup_state {
                    PopupState::AddToPlaylist(_) => "Add to Playlist",
                    PopupState::DeletePlaylistItem(_) => "Delete Playlist item",
                    PopupState::MainMenu(_) => "Main Menu",
                    PopupState::MoveToM3USection(_) => "Move to section",
                    PopupState::JumpToM3USection(_) => "Jump to section",
                };
                ui.label(RichText::new(menu_name).background_color(Color32::WHITE));
                egui::Frame::new()
                    .fill(egui::Color32::WHITE)
                    .stroke(Stroke::new(1.0, Color32::BLACK))
                    .show(ui, |ui| {
                        ui.add_full_space(vec2(MAX_WIDTH, MAX_HEIGHT), |ui| {
                            match self.popup_state {
                                PopupState::AddToPlaylist(add_to_playlist_state) => {
                                    Popup::draw_vlist(
                                        ui,
                                        MAX_HEIGHT,
                                        &add_to_playlist_state.vlist,
                                        |item| item.name.to_string(),
                                    );
                                }
                                PopupState::DeletePlaylistItem(delete_playlist_item_state) => {
                                    ui.label(format!(
                                        "Do you really want to remove {} ?",
                                        delete_playlist_item_state.filename
                                    ));
                                }
                                PopupState::MainMenu(_main_menu_state) => {
                                    ui.label("[a] add to playlist");
                                    ui.label("[d] delete playlist item");
                                    ui.label("[j] Jump to Playlist Section");
                                    ui.label("[m] Move to Section");
                                    ui.label("[q] quit");
                                }
                                PopupState::MoveToM3USection(move_to_section_state) => {
                                    Popup::draw_vlist(
                                        ui,
                                        MAX_HEIGHT,
                                        &move_to_section_state.vlist,
                                        |item| item.0.to_string(),
                                    );
                                }
                                PopupState::JumpToM3USection(jump_to_section_state) => {
                                    Popup::draw_vlist(
                                        ui,
                                        MAX_HEIGHT,
                                        &jump_to_section_state.vlist,
                                        |item| item.0.to_string(),
                                    );
                                }
                            }
                        });
                    });
            });
        ui.response()
    }
}
