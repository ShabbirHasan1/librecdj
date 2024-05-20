use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use libbackend::{backend::Playlist, state::MainMenuState};

use tui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Borders, Widget},
};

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
