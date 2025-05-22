use eframe::egui::{self, Color32, Frame, RichText, Stroke, TextWrapMode, Ui};
use libbackend::state::{virtual_list::VirtualList, PopupState};

use crate::{
    colors::{COLOR_ROW_A, COLOR_ROW_B, COLOR_ROW_SELECTED, COLOR_TEXT_LIGHT},
    egui_extension::LibreCDJUI,
};

macro_rules! tx {
    ($($key: ident: $value: tt),+) => {
        pub mod tx {
            $(
                pub const $key: &str = $value;
            )*
        }
    }
}

tx! {
    ADD_TO_PLAYLIST: "Add to playlist",
    DELETE_PLAYLIST_ITEM: "Delete playlist item",
    MAIN: "Main",
    JUMP_TO_SECTION: "Jump to section",
    MOVE_TO_SECTION: "Move to section",
    QUIT: "Quit",
    CANCEL: "Cancel",
    ESC: "ESC"
}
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
        let available_width = ui.available_width();
        let row_height: f32 = ui.row_height();
        let height = available_height;
        let count_fitting_items = (height / row_height).floor() as usize;

        for library_item_index in vlist.range(count_fitting_items) {
            // ui.set_min_width(width);
            ui.fill(
                available_width,
                row_height,
                if library_item_index == vlist.selected as i64 {
                    COLOR_ROW_SELECTED
                } else if library_item_index % 2 == 0 {
                    COLOR_ROW_A
                } else {
                    COLOR_ROW_B
                },
            );
            ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
            if library_item_index < 0 || library_item_index >= vlist.len() as i64 {
                ui.label("...");
            } else {
                let label = label_fn(&vlist.items[library_item_index as usize]);
                ui.label(label);
            }
        }
    }
}

impl egui::Widget for Popup<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        const MAX_WIDTH: f32 = 300.0;
        const MAX_HEIGHT: f32 = 200.0;
        const TITLE_HEIGHT: f32 = 30.0;
        const INNER_MARGIN: f32 = 3.0;
        const MARGIN: f32 = 20.0;

        let row_height = ui.row_height();

        let pos = egui::pos2(
            ui.window_width() - MAX_WIDTH - MARGIN,
            ui.window_height() - MAX_HEIGHT - MARGIN,
        );
        egui::Area::new(egui::Id::new("popup"))
            .fixed_pos(pos)
            .show(ui.ctx(), |ui| {
                ui.container(Some(MAX_WIDTH), Some(MAX_HEIGHT), |ui| {
                    Frame {
                        fill: Color32::WHITE,
                        stroke: Stroke::new(1.0, Color32::BLACK),
                        inner_margin: INNER_MARGIN.into(),
                        ..Default::default()
                    }
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.container(MAX_WIDTH / 2., TITLE_HEIGHT, |ui| {
                                ui.label(RichText::new(tx::ESC).color(COLOR_TEXT_LIGHT));
                            });
                            ui.container(MAX_WIDTH / 2., TITLE_HEIGHT, |ui| {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let menu_name = match &self.popup_state {
                                            PopupState::AddToPlaylist(_) => tx::ADD_TO_PLAYLIST,
                                            PopupState::DeletePlaylistItem(_) => {
                                                tx::DELETE_PLAYLIST_ITEM
                                            }
                                            PopupState::MainMenu(_) => tx::MAIN,
                                            PopupState::MoveToM3USection(_) => tx::MOVE_TO_SECTION,
                                            PopupState::JumpToM3USection(_) => tx::JUMP_TO_SECTION,
                                        };
                                        ui.label(
                                            RichText::new(menu_name)
                                                .background_color(Color32::WHITE),
                                        );
                                    },
                                );
                            });
                        });
                    });

                    egui::Frame {
                        fill: Color32::WHITE,
                        stroke: Stroke::new(1.0, Color32::BLACK),
                        inner_margin: INNER_MARGIN.into(),
                        ..Default::default()
                    }
                    .show(ui, |ui| {
                        ui.container(None, None, |ui| match self.popup_state {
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
                                let mut draw_menu_item =
                                    |key_combo: &str, label: &str, background_color: Color32| {
                                        ui.horizontal(|ui| {
                                            ui.fill(MAX_WIDTH, 20.0, background_color);
                                            ui.container(MAX_WIDTH / 2., row_height, |ui| {
                                                ui.label(label);
                                            });
                                            ui.container(MAX_WIDTH / 2., row_height, |ui| {
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        ui.label(
                                                            RichText::new(key_combo)
                                                                .color(COLOR_TEXT_LIGHT),
                                                        )
                                                    },
                                                );
                                            })
                                        })
                                    };
                                draw_menu_item("a", tx::ADD_TO_PLAYLIST, COLOR_ROW_A);
                                draw_menu_item("d", tx::DELETE_PLAYLIST_ITEM, COLOR_ROW_B);
                                draw_menu_item("j", tx::JUMP_TO_SECTION, COLOR_ROW_A);
                                draw_menu_item("m", tx::MOVE_TO_SECTION, COLOR_ROW_B);
                                draw_menu_item("q", tx::QUIT, COLOR_ROW_A);
                                draw_menu_item("ESC", tx::CANCEL, COLOR_ROW_B);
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
                        });
                    });
                });
            });
        ui.response()
    }
}
