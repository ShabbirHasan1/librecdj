use eframe::egui;
use libbackend::keyboardbindings::{
    key_event::LCDJKeyEvent, LCDJKeyCode, LCDJKeyCombination, LCDJKeyEventKind,
};
use tracing::debug;

use crate::app::App;

pub fn on_raw_input_hook(app: &mut App, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
    for event in raw_input.events.iter() {
        debug!("event = {event:?}");
        match event {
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

                app.backend.on_key(lcdj_key_event);
            }
            egui::Event::Text(text) => {
                app.backend.on_key(LCDJKeyEvent::new(
                    LCDJKeyCombination::Single(LCDJKeyCode::Char(
                        text.chars().take(1).next().unwrap(),
                    )),
                    LCDJKeyEventKind::Press,
                ));
            }
            _ => (),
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
