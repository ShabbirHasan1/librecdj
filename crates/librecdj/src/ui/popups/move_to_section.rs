use tui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, Widget},
};
use tui_logger::{TuiLoggerLevelOutput, TuiLoggerSmartWidget, TuiWidgetState};

pub type SectionItem = (String, usize);

#[derive(Debug)]
pub struct MoveToSectionState {
    pub selected: usize,

    pub items: Vec<SectionItem>,
}

pub struct MoveToSectionPopup<'a> {
    pub state: &'a MoveToSectionState,
}

impl<'a> MoveToSectionPopup<'a> {
    fn format_section_line(&self, selected: bool, item: SectionItem) -> String {
        let selected = if selected {
            " >".to_string()
        } else {
            "  ".to_string()
        };
        format!("{} {}", selected, item.0)
    }
}

impl<'a> Widget for MoveToSectionPopup<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default()
            .title(" Move to Section")
            .borders(Borders::ALL);

        block.render(area, buf);

        // Somehow the area we get for the popup is too big
        let real_area_y = area.height / 2;

        let virtual_list_range = {
            let half_area_height = (real_area_y) / 2;
            let start = self.state.selected as i64 - half_area_height as i64;
            let end = self.state.selected as i64 - 1 + half_area_height as i64;
            (start, end)
        };

        for i in 0..(area.y) / 2 - 2 {
            let section_i = virtual_list_range.0 + i as i64;
            let selected = section_i as usize == self.state.selected;
            let section_line = if section_i > self.state.items.len() as i64 - 1
                || section_i < 0
                || self.state.items.is_empty()
            {
                "   ...".to_string()
            } else {
                let section_i = section_i as usize;
                let item = self.state.items[section_i].clone();
                self.format_section_line(selected, item)
            };

            buf.set_string(
                area.x + 2,
                area.y + 1 + i,
                format!("{: <128.128}", section_line),
                if selected {
                    Style::default().fg(Color::Black).bg(Color::Gray)
                } else {
                    Style::default()
                },
            );
        }
    }
}
