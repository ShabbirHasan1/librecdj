use std::path::Path;

use crate::{
    keyboardbindings::{LCDJKeyCode, LCDJKeyCombination, LCDJKeyEventKind},
    library::{add_to_m3u, LibraryItem},
    state::Playlist,
};

use super::{PopupResult, PopupTrait};

#[derive(Debug)]
pub struct AddToPlaylistState {
    pub selected: usize,

    pub items: Vec<Playlist>,
}

impl PopupTrait for AddToPlaylistState {
    fn on_interaction(
        &mut self,
        backend: &mut crate::backend::Backend,
        event: &crate::keyboardbindings::key_event::LCDJKeyEvent,
    ) -> PopupResult {
        if event.kind() == &LCDJKeyEventKind::Press {
            match event.combination() {
                LCDJKeyCombination::Single(LCDJKeyCode::Esc) => return PopupResult::Close,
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
                    let selected_library_item =
                        &backend.state.library.items[backend.state.library.selected];
                    let selected_playlist = &self.items[self.selected];

                    let library_item_path = match selected_library_item {
                        LibraryItem::Dir(_) => return PopupResult::Continue,
                        LibraryItem::File { path, .. } => path,
                        LibraryItem::Section { name: _ } => return PopupResult::Continue,
                    };

                    add_to_m3u(
                        Path::new(&selected_playlist.path),
                        Path::new(&library_item_path),
                    )
                    .ok();
                    return PopupResult::Close;
                }
                _ => (),
            }
        }
        PopupResult::Continue
    }
}
