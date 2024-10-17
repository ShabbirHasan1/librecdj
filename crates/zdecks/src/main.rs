use std::path::is_separator;

use eframe::{
    egui::{self, vec2, Color32, Label, Pos2, Rounding, Sense, Stroke, TextBuffer, Ui, Vec2},
    Frame,
};
use libbackend::{
    audio_engine::{AudioEngine, AudioEngineCommand, AudioEngineToGUIMessage},
    backend::Backend,
    jack::JackBackend,
    keyboardbindings::{
        key_event::LCDJKeyEvent, LCDJKeyCode, LCDJKeyCombination, LCDJKeyEventKind,
    },
    library::Library,
};
use tracing::{debug, info};

fn main() {
    tracing_subscriber::fmt::init();

    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "My egui App",
        native_options,
        Box::new(|cc| Box::new(MyEguiApp::new(cc))),
    )
    .expect("Failed starting gui");
}

struct MyEguiApp {
    pub backend: Backend,
    pub jack_backend: JackBackend,
}

impl MyEguiApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_visuals.
        // Restore app state using cc.storage (requires the "persistence" feature).
        // Use the cc.gl (a glow::Context) to create graphics shaders and buffers that you can use
        // for e.g. egui::PaintCallback.
        let (to_gui_tx, from_audio_rx) = rtrb::RingBuffer::<AudioEngineToGUIMessage>::new(2048);
        let (to_audio_tx, from_gui_rx) = rtrb::RingBuffer::<AudioEngineCommand>::new(2048);
        let audio_engine = AudioEngine::new(to_gui_tx, from_gui_rx);
        let jack_backend = JackBackend::new(audio_engine);
        let backend = Backend::new(from_audio_rx, to_audio_tx);
        Self {
            backend,
            jack_backend,
        }
    }
}

impl eframe::App for MyEguiApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            self.backend.calculate_state();

            ui.add(LibraryWidget {
                library_state: &self.backend.state.library,
            });

            ctx.request_repaint();
        });
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        for event in raw_input.events.iter() {
            debug!("event = {event:?}");
            match event {
                egui::Event::Text(text) => {
                    self.backend.on_key(LCDJKeyEvent::new(
                        LCDJKeyCombination::Single(LCDJKeyCode::Char(
                            text.chars().take(1).next().unwrap(),
                        )),
                        LCDJKeyEventKind::Press,
                    ));
                }
                egui::Event::Key {
                    key,
                    physical_key: _,
                    pressed,
                    repeat: _,
                    modifiers,
                } => {
                    let lcdj_key_code = match convert_egui_key_to_lcdj_key_code(key) {
                        Some(key_code) => key_code,
                        None => continue,
                    };
                    let lcdj_key_combination =
                        convert_egui_modifiers_to_lcdj_key(modifiers, lcdj_key_code);
                    let lcdj_key_event = LCDJKeyEvent::new(
                        lcdj_key_combination,
                        if *pressed {
                            LCDJKeyEventKind::Press
                        } else {
                            LCDJKeyEventKind::Release
                        },
                    );

                    self.backend.on_key(lcdj_key_event);
                }
                _ => (),
            }
        }
    }
}

pub fn convert_egui_key_to_lcdj_key_code(key: &egui::Key) -> Option<LCDJKeyCode> {
    Some(match key {
        egui::Key::ArrowDown => LCDJKeyCode::Down,
        egui::Key::ArrowLeft => LCDJKeyCode::Left,
        egui::Key::ArrowRight => LCDJKeyCode::Right,
        egui::Key::ArrowUp => LCDJKeyCode::Up,
        egui::Key::Escape => LCDJKeyCode::Esc,
        egui::Key::Enter => LCDJKeyCode::Enter,
        _ => return None,
    })
}

pub fn convert_egui_modifiers_to_lcdj_key(
    modifiers: &egui::Modifiers,
    key_code: LCDJKeyCode,
) -> LCDJKeyCombination {
    if modifiers.alt && modifiers.ctrl {
        LCDJKeyCombination::CtrlAlt(key_code)
    } else if modifiers.alt {
        LCDJKeyCombination::Alt(key_code)
    } else if modifiers.ctrl {
        LCDJKeyCombination::Ctrl(key_code)
    } else {
        LCDJKeyCombination::Single(key_code)
    }
}

pub fn draw_tracklist(backend: &Backend, ui: &mut eframe::egui::Ui) {
    use egui_extras::{Column, TableBuilder};
    let table_width = ui.available_width();

    ui.label(backend.state.library.path.to_string());
    TableBuilder::new(ui)
        .scroll_to_row(backend.state.library.selected, None)
        .column(
            Column::initial(table_width * 0.3)
                .resizable(true)
                .clip(true),
        )
        .column(Column::remainder())
        .header(20.0, |mut header| {
            header.col(|ui| {
                ui.heading("Artist");
            });
            header.col(|ui| {
                ui.heading("Title");
            });
        })
        .body(|mut body| {
            let row_height = 18.0;
            let library_state = &backend.state.library;
            let num_rows = library_state.items.len();
            body.rows(row_height, num_rows, |mut row| {
                let row_index = row.index();
                let library_item = &library_state.items[row_index];
                let is_selected = backend.state.library.selected == row_index;
                pub fn render_library_item(
                    row: &mut egui_extras::TableRow,
                    artist: &str,
                    track_title: &str,
                    is_selected: bool,
                ) {
                    row.set_selected(is_selected);
                    row.col(|ui| {
                        ui.label(artist);
                    });
                    row.col(|ui| {
                        ui.label(track_title);
                    });
                }
                match library_item {
                    libbackend::library::LibraryItem::Dir(dir_name) => {
                        render_library_item(&mut row, &dir_name, "", is_selected)
                    }
                    libbackend::library::LibraryItem::File {
                        name,
                        path,
                        metadata,
                    } => {
                        let artist = metadata
                            .as_ref()
                            .map(|m| m.artist.clone().to_string())
                            .unwrap_or(name.to_string());
                        let title = metadata
                            .as_ref()
                            .map(|m| m.title.clone().to_string())
                            .unwrap_or("".to_string());
                        render_library_item(&mut row, &artist, &title, is_selected)
                    }

                    libbackend::library::LibraryItem::Section { name } => {
                        render_library_item(&mut row, &name, "", is_selected)
                    }
                }
            });
        });
}

struct LibraryWidget<'a> {
    library_state: &'a libbackend::library::LibraryState,
}

impl<'a> egui::Widget for LibraryWidget<'a> {
    fn ui(self, ui: &mut Ui) -> egui::Response {
        let desired_size = ui.available_size();

        let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());

        ui.allocate_ui_at_rect(rect, |ui| {
            egui::Grid::new("some_unique_id")
                .striped(true)
                .show(ui, |ui| {
                    for item in self.library_state.items.iter() {
                        ui.horizontal(|ui| {
                            let is_selected = false;

                            // ui.painter().rect_filled(
                            //     ui.clip_rect(),
                            //     Rounding::default(),
                            //     Color32::RED,
                            // );
                            let mut render_library_item =
                                |artist: &str, track_title: &str, is_selected: bool| {
                                    ui.label(artist);
                                    ui.label(track_title);
                                };
                            match item {
                                libbackend::library::LibraryItem::Dir(dir_name) => {
                                    render_library_item(&dir_name, "", is_selected)
                                }
                                libbackend::library::LibraryItem::File {
                                    name,
                                    path,
                                    metadata,
                                } => {
                                    let artist = metadata
                                        .as_ref()
                                        .map(|m| m.artist.clone().to_string())
                                        .unwrap_or(name.to_string());
                                    let title = metadata
                                        .as_ref()
                                        .map(|m| m.title.clone().to_string())
                                        .unwrap_or("".to_string());
                                    render_library_item(&artist, &title, is_selected)
                                }

                                libbackend::library::LibraryItem::Section { name } => {
                                    render_library_item(&name, "", is_selected)
                                }
                            }
                        });
                        ui.end_row();
                    }
                });
        });

        response
    }
}
