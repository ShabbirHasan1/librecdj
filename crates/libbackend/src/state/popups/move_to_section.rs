use crate::{
    backend::{Backend, MenuKind},
    library::{LibraryCommand, Position},
};

use super::{PopupResult, PopupTrait, SectionItem};

#[derive(Debug)]
pub struct MoveToSectionState {
    pub selected: usize,

    pub items: Vec<SectionItem>,
}

impl PopupTrait for MoveToSectionState {
    fn on_interaction(&mut self, backend: &mut Backend, kind: MenuKind) -> PopupResult {
        match kind {
            MenuKind::Up => {
                self.selected = if self.selected > 0 {
                    self.selected - 1
                } else {
                    0
                };
            }
            MenuKind::Down => {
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
            MenuKind::Left => (),
            MenuKind::Right => (),
            MenuKind::Select => {
                let selected_section_id = self.items[self.selected].clone();

                backend
                    .library_command(LibraryCommand::MoveItem(Position::EndOfSection(
                        selected_section_id.1,
                    )))
                    .ok();
                return PopupResult::Close;
            }
            MenuKind::Close => return PopupResult::Close,
        }
        PopupResult::Continue
    }
}
