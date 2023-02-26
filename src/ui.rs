use tui::{
    backend::Backend,
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, BorderType, Borders, Widget},
    Frame,
};
use tui_logger::{TuiLoggerLevelOutput, TuiLoggerSmartWidget};

use crate::App;

pub fn ui<B: Backend>(f: &mut Frame<B>, app: &App) {
    if app.state.show_log {
        return ShowLogPopup(f);
    }

    Skeleton {
        decks: (0..4)
            .map(|i| DeckWidget::new(app, i))
            .collect::<Vec<DeckWidget>>()
            .try_into()
            .unwrap(),
        library: LibraryWidget {},
    }
    .show(f);
}

#[allow(non_snake_case)]
fn ShowLogPopup<B>(f: &mut Frame<B>)
where
    B: tui::backend::Backend,
{
    let tui_sm = TuiLoggerSmartWidget::default()
        .style_error(Style::default().fg(Color::Red))
        .style_debug(Style::default().fg(Color::Green))
        .style_warn(Style::default().fg(Color::Yellow))
        .style_trace(Style::default().fg(Color::Magenta))
        .style_info(Style::default().fg(Color::Cyan))
        .output_separator(':')
        .output_timestamp(Some("%H:%M:%S".to_string()))
        .output_level(Some(TuiLoggerLevelOutput::Abbreviated))
        .output_target(true)
        .output_file(true)
        .output_line(true);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(100)])
        .split(f.size());
    f.render_widget(tui_sm, chunks[0]);
}

struct Skeleton {
    decks: [DeckWidget; 4],
    library: LibraryWidget,
}

impl Skeleton {
    fn show<B: Backend>(self, f: &mut Frame<B>) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(5),
                Constraint::Length(5),
                Constraint::Length(5),
                Constraint::Length(5),
                Constraint::Length(80),
            ])
            .split(f.size());

        for (i, deck) in self.decks.into_iter().enumerate() {
            f.render_widget(deck, chunks[i]);
        }
        f.render_widget(self.library, chunks[4]);
    }
}

use crate::audio_engine_dispatcher::Deck;
#[derive(Default, Debug)]
pub struct DeckWidget {
    is_selected: bool,
    deck: Deck,
}

impl DeckWidget {
    fn new(app: &App, i: usize) -> Self {
        let is_selected = app.state.selected_deck == i;
        let deck = app.audio_engine_dispatcher.state.decks[i].clone();

        DeckWidget { deck, is_selected }
    }
}

impl Widget for DeckWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let metadata = &self.deck.metadata;
        let title = if metadata.artist.is_empty() && metadata.title.is_empty() {
            " DISCHARGED ".to_string()
        } else {
            format!(" {} - {} ", metadata.artist, metadata.title)
        };
        let block = Block::default()
            .title(title)
            .borders(Borders::TOP | Borders::LEFT)
            .border_type(BorderType::Plain)
            .border_style(if self.is_selected {
                Style::default().fg(Color::Green)
            } else {
                Style::default().fg(Color::Black)
            });

        block.render(area, buf);
        buf.set_string(
            area.x,
            area.y + 2,
            self.deck.deck_short.to_string(),
            Style::default().add_modifier(Modifier::BOLD),
        );

        buf.set_string(
            area.x + 2,
            area.y + 1,
            format!(
                "{} / {}",
                format_time_elapsed(self.deck.playhead),
                format_time_length(self.deck.length)
            ),
            Style::default(),
        );
        buf.set_string(
            area.x + 2,
            area.y + 2,
            format!(
                "{}{:.03}% {} BPM ",
                if self.deck.tempo < 0.0 { '-' } else { '+' },
                self.deck.tempo,
                format_bpm(self.deck.metadata.bpm, self.deck.tempo)
            ),
            Style::default(),
        );

        buf.set_string(
            area.x + 2,
            area.y + 3,
            self.deck.metadata.comment,
            Style::default(),
        );
    }
}

#[derive(Default, Debug)]
pub struct LibraryWidget {}

impl LibraryWidget {
    fn new(app: &App, i: usize) -> Self {
        LibraryWidget {}
    }
    fn render_track_line(&self, selected: bool, name: String) -> String {
        let selected = if selected { ">" } else { " " };
        format!("{} {}", selected, name)
    }
}

impl Widget for LibraryWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default()
            .title(" Search: Setaoc Mass ")
            .borders(Borders::TOP | Borders::LEFT)
            .border_type(BorderType::Plain);
        debug!("area.height: {}", area.height);

        for i in 0..area.height {
            let selected = i == area.height / 2;

            buf.set_string(
                area.x + 2,
                area.y + i,
                self.render_track_line(selected, "Test".to_string()),
                Style::default(),
            );
        }
        block.render(area, buf);
    }
}

/*
 *
 *  61.0 => 01:01.0
 *
 */
pub fn format_time_elapsed(time_sec: f32) -> String {
    let minutes = (time_sec / 60.0) as i32;
    let seconds = (time_sec).rem_euclid(60.0) as i32;
    let miliseconds = (time_sec * 100.0).rem_euclid(100.0) as i32;
    format!("{:02}:{:02}.{:02}", minutes, seconds, miliseconds)
}
pub fn format_time_length(time_sec: f32) -> String {
    let minutes = (time_sec / 60.0) as i32;
    let seconds = (time_sec).rem_euclid(60.0) as i32;
    format!("{:02}:{:02}", minutes, seconds)
}

pub fn format_bpm(bpm: usize, tempo: f32) -> String {
    format!("{:.02}", bpm as f32 * (1.0 / tempo))
}
#[cfg(test)]
mod tests {
    use crate::ui::format_time_elapsed;

    #[test]
    fn test_format_time_elapsed() {
        assert_eq!(format_time_elapsed(1.0), "00:01.00".to_string());
        assert_eq!(format_time_elapsed(1.1), "00:01.10".to_string());
        assert_eq!(format_time_elapsed(60.0), "01:00.00".to_string());
        assert_eq!(format_time_elapsed(61.3), "01:01.30".to_string());
        assert_eq!(format_time_elapsed(61.03), "01:01.03".to_string());
    }
}
