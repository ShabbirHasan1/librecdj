use crate::{
    keyboardbindings::{LCDJKeyCode, LCDJKeyCombination, LCDJKeyEventKind},
    library::{LibraryCommand, Position},
};

use super::{PopupResult, PopupTrait, SectionItem};

#[derive(Debug)]
pub struct JumpToSectionState {
    pub selected: usize,

    pub items: Vec<SectionItem>,
}

impl PopupTrait for JumpToSectionState {
    fn on_interaction(
        &mut self,
        backend: &mut crate::backend::Backend,
        event: &crate::keyboardbindings::key_event::LCDJKeyEvent,
    ) -> super::PopupResult {
        if event.kind() == &LCDJKeyEventKind::Press {
            match event.combination() {
                LCDJKeyCombination::Single(LCDJKeyCode::Esc) => {
                    return PopupResult::Close;
                }
                LCDJKeyCombination::Single(LCDJKeyCode::Up) => {
                    self.selected = if self.selected > 0 {
                        self.selected - 1
                    } else {
                        0
                    };
                }
                LCDJKeyCombination::Single(LCDJKeyCode::Down) => {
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
                LCDJKeyCombination::Single(LCDJKeyCode::Enter) => {
                    let selected_section_id = &self.items[self.selected];

                    backend
                        .library_command(LibraryCommand::Move {
                            position: Position::StartOfSection(selected_section_id.1),
                            load: None,
                        })
                        .expect("Failed moving library item");
                    return PopupResult::Close;
                }

                _ => (),
            }
        }

        PopupResult::Continue
    }
}
