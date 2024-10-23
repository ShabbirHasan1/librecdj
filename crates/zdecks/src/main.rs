mod widgets;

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
use widgets::library::{LibraryWidget, SIGNAL_LIBRARY_CURRENT_AMOUNT_ITEMS};

fn main() {
    tracing_subscriber::fmt::init();

    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "My egui App",
        native_options,
        Box::new(|cc| Ok(Box::new(MyEguiApp::new(cc)))),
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
        let mut backend = Backend::new(from_audio_rx, to_audio_tx);
        backend
            .library
            .set_ui_height_arc(Some(SIGNAL_LIBRARY_CURRENT_AMOUNT_ITEMS.clone()));
        Self {
            backend,
            jack_backend,
        }
    }
}

impl eframe::App for MyEguiApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.backend.calculate_state();
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add(LibraryWidget::new(&self.backend));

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
        egui::Key::PageUp => LCDJKeyCode::PageUp,
        egui::Key::PageDown => LCDJKeyCode::PageDown,
        egui::Key::F1 => LCDJKeyCode::F(1),
        egui::Key::F2 => LCDJKeyCode::F(2),
        egui::Key::F3 => LCDJKeyCode::F(3),
        egui::Key::F4 => LCDJKeyCode::F(4),
        egui::Key::F5 => LCDJKeyCode::F(5),
        egui::Key::F6 => LCDJKeyCode::F(6),
        egui::Key::F7 => LCDJKeyCode::F(7),
        egui::Key::F8 => LCDJKeyCode::F(8),
        egui::Key::F9 => LCDJKeyCode::F(9),
        egui::Key::F10 => LCDJKeyCode::F(10),
        egui::Key::F11 => LCDJKeyCode::F(11),
        egui::Key::F12 => LCDJKeyCode::F(12),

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
