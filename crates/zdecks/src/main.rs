use eframe::{
    egui::{self, vec2, Color32, Pos2, Sense, Stroke, Ui, Vec2},
    Frame,
};
use libbackend::{
    audio_engine::{AudioEngine, AudioEngineCommand, AudioEngineToGUIMessage},
    backend::Backend,
    jack::JackBackend,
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

            draw_tracklist(&self.backend, ui);

            ctx.request_repaint();
        });
    }
}

pub fn draw_tracklist(backend: &Backend, ui: &mut eframe::egui::Ui) {
    use egui_extras::{Column, TableBuilder};
    TableBuilder::new(ui)
        .column(Column::auto().resizable(true))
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
                pub fn render_library_item(
                    row: &mut egui_extras::TableRow,
                    artist: &str,
                    track_title: &str,
                ) {
                    row.col(|ui| {
                        ui.label(artist);
                    });
                    row.col(|ui| {
                        ui.label(track_title);
                    });
                }
                match library_item {
                    libbackend::library::LibraryItem::Dir(dir_name) => {
                        render_library_item(&mut row, &dir_name, "")
                    }
                    libbackend::library::LibraryItem::File {
                        name,
                        path,
                        metadata,
                    } => render_library_item(&mut row, &name, ""),
                    libbackend::library::LibraryItem::Section { name } => {
                        render_library_item(&mut row, &name, "")
                    }
                }
            });
        });
}
