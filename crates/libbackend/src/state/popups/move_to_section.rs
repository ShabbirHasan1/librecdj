use crate::{
    backend::Backend,
    keyboardbindings::{key_event::LCDJKeyEvent, LCDJKeyCode, LCDJKeyCombination},
    library::{LibraryCommand, Position},
};

use super::{PopupResult, PopupTrait, SectionItem};

#[derive(Debug)]
pub struct MoveToSectionState {
    pub selected: usize,

    pub items: Vec<SectionItem>,
}

impl PopupTrait for MoveToSectionState {
    fn on_interaction(&mut self, backend: &mut Backend, key: &LCDJKeyEvent) -> PopupResult {
        match key.combination() {
            LCDJKeyCombination::Single(LCDJKeyCode::Esc) if key.is_press() => {
                return PopupResult::Close;
            }
            LCDJKeyCombination::Single(LCDJKeyCode::Up) if key.is_press() => {
                self.selected = if self.selected > 0 {
                    self.selected - 1
                } else {
                    0
                };
            }
            LCDJKeyCombination::Single(LCDJKeyCode::Down) if key.is_press() => {
                self.selected = if self.items.is_empty() {
                    0
                } else if self.items.len() >= 2 && self.selected < self.items.len() - 2 {
                    self.selected + 1
                } else if !self.items.is_empty() {
                    self.items.len() - 1
                } else {
                    0
                };
            }
            LCDJKeyCombination::Single(LCDJKeyCode::Enter) if key.is_press() => {
                let selected_section_id = &self.items[self.selected];

                backend.library_command(LibraryCommand::MoveItem(Position::EndOfSection(
                    selected_section_id.1,
                )));
                return PopupResult::Close;
            }
            _ => (),
        }
        PopupResult::Continue
    }
}
