use eframe::egui;
use libbackend::keyboardbindings::{
    key_event::LCDJKeyEvent, LCDJKeyCode, LCDJKeyCombination, LCDJKeyEventKind,
};
use tracing::debug;

use crate::app::App;

pub fn on_raw_input_hook(app: &mut App, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
    for event in raw_input.events.iter() {
        debug!("event = {event:?}");
        if let egui::Event::Key {
            key,
            physical_key: _,
            pressed,
            repeat: _,
            modifiers,
        } = event
        {
            let lcdj_key_code = match convert_egui_key_to_lcdj_key_code(key) {
                Some(key_code) => key_code,
                None => continue,
            };
            let lcdj_key_combination = convert_egui_modifiers_to_lcdj_key(modifiers, lcdj_key_code);
            let lcdj_key_event = LCDJKeyEvent::new(
                lcdj_key_combination,
                if *pressed {
                    LCDJKeyEventKind::Press
                } else {
                    LCDJKeyEventKind::Release
                },
            );

            println!("{lcdj_key_event:?}");
            app.backend.on_key(lcdj_key_event);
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
        egui::Key::A => LCDJKeyCode::Char('a'),
        egui::Key::B => LCDJKeyCode::Char('b'),
        egui::Key::C => LCDJKeyCode::Char('c'),
        egui::Key::D => LCDJKeyCode::Char('d'),
        egui::Key::E => LCDJKeyCode::Char('e'),
        egui::Key::F => LCDJKeyCode::Char('f'),
        egui::Key::G => LCDJKeyCode::Char('g'),
        egui::Key::H => LCDJKeyCode::Char('h'),
        egui::Key::I => LCDJKeyCode::Char('i'),
        egui::Key::J => LCDJKeyCode::Char('j'),
        egui::Key::K => LCDJKeyCode::Char('k'),
        egui::Key::L => LCDJKeyCode::Char('l'),
        egui::Key::M => LCDJKeyCode::Char('m'),
        egui::Key::N => LCDJKeyCode::Char('n'),
        egui::Key::O => LCDJKeyCode::Char('o'),
        egui::Key::P => LCDJKeyCode::Char('p'),
        egui::Key::Q => LCDJKeyCode::Char('q'),
        egui::Key::R => LCDJKeyCode::Char('r'),
        egui::Key::S => LCDJKeyCode::Char('s'),
        egui::Key::T => LCDJKeyCode::Char('t'),
        egui::Key::U => LCDJKeyCode::Char('u'),
        egui::Key::V => LCDJKeyCode::Char('v'),
        egui::Key::W => LCDJKeyCode::Char('w'),
        egui::Key::X => LCDJKeyCode::Char('x'),
        egui::Key::Y => LCDJKeyCode::Char('y'),
        egui::Key::Z => LCDJKeyCode::Char('z'),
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
