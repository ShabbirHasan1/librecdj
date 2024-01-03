use crate::backend::Playlist;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

use tui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Borders, Widget},
};

#[derive(Debug, PartialEq, Clone)]
pub struct MainMenuState {}

impl MainMenuState {
    pub fn on_key(&mut self, key: KeyEvent) -> bool {
        if key.code == KeyCode::F(1) && key.kind == KeyEventKind::Press {
            return false;
        }
        true
    }
}

impl Default for MainMenuState {
    fn default() -> Self {
        Self {}
    }
}

pub struct MainMenuPopup<'a> {
    pub state: &'a MainMenuState,
}

impl<'a> MainMenuPopup<'a> {
    pub fn format_playlist_line(&self, selected: bool, item: Playlist) -> String {
        let selected = if selected {
            " >".to_string()
        } else {
            "  ".to_string()
        };
        format!("{} {}", selected, item.name)
    }
}

impl<'a> Widget for MainMenuPopup<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default().title(" Menu  ").borders(Borders::ALL);

        block.render(area, buf);

        // Somehow the area we get for the popup is too big
        let real_area_y = area.height / 2;
    }
}
