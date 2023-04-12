use std::sync::atomic::{AtomicU16, Ordering};

use libplayer::{BeatPosition, LoopState};
use tracing::{debug, trace};
use tui::{
    backend::Backend,
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, BorderType, Borders, Clear, Widget},
    Frame,
};
use tui_logger::{TuiLoggerLevelOutput, TuiLoggerSmartWidget, TuiWidgetState};

use crate::{App, BeatState, LibraryItem, LibraryState, PopupState, Screen};

pub static LIBRARY_HEIGHT: AtomicU16 = AtomicU16::new(0);

pub fn ui<B: Backend>(f: &mut Frame<B>, app: &App) {
    match app.state.screen {
        Screen::Log => ShowLogScreen(f, &app.state.tui_widget_state),
        Screen::Exit => ShowExitScreen(f),
        Screen::Main => {
            Skeleton {
                top_bar: TopBar::new(&app),
                decks: (0..4)
                    .map(|i| DeckWidget::new(app, i))
                    .collect::<Vec<DeckWidget>>()
                    .try_into()
                    .unwrap(),
                library: LibraryWidget::new(app, &app.state.library_state),
                popup: &app.state.popup,
            }
            .show(f);
        }
    };
}
#[allow(non_snake_case)]
fn ShowExitScreen<B>(f: &mut Frame<B>)
where
    B: tui::backend::Backend,
{
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Length(5),
            Constraint::Percentage(33),
        ])
        .split(f.size());

    f.render_widget(ExitPopupWidget {}, chunks[1]);
}

struct ExitPopupWidget {}

impl Widget for ExitPopupWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default()
            .title(" QUIT ")
            .borders(Borders::TOP | Borders::LEFT | Borders::BOTTOM | Borders::RIGHT)
            .border_type(BorderType::Plain)
            .border_style(Style::default().fg(Color::Black));

        block.render(area, buf);
        buf.set_string(
            area.x + 2,
            area.y + 2,
            "Press END again to exit",
            Style::default(),
        );
    }
}

#[allow(non_snake_case)]
fn ShowLogScreen<B>(f: &mut Frame<B>, tui_state: &TuiWidgetState)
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
        .output_line(true)
        .state(tui_state);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(100)])
        .split(f.size());
    f.render_widget(tui_sm, chunks[0]);
}

struct Skeleton<'a> {
    top_bar: TopBar,
    decks: [DeckWidget; 4],
    library: LibraryWidget<'a>,
    popup: &'a Option<PopupState>,
}

impl<'a> Skeleton<'a> {
    fn show<B: Backend>(self, f: &mut Frame<B>) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(6),
                Constraint::Length(6),
                Constraint::Length(6),
                Constraint::Length(6),
                Constraint::Length(75),
            ])
            .split(f.size());

        f.render_widget(self.top_bar, chunks[0]);

        for (i, deck) in self.decks.into_iter().enumerate() {
            f.render_widget(deck, chunks[i + 1]);
        }
        f.render_widget(self.library, chunks[5]);

        if let Some(popup) = self.popup {
            match popup {
                PopupState::AddToPlaylist { items, selected } => {
                    let block = Block::default()
                        .title(" Add to Playlist")
                        .borders(Borders::ALL);
                    let area = centered_rect(60, 20, f.size());
                    f.render_widget(Clear, area); //this clears out the background
                    let mut buf = Buffer::empty(area);
                    buf.set_string(area.x + 2, area.y + 2, "Test", Style::default());
                    //block.render(area, &mut buf);
                    f.render_widget(block, area);
                }
            }
        }
    }
}

/// helper function to create a centered rect using up certain percentage of the available rect `r`
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ]
            .as_ref(),
        )
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]
            .as_ref(),
        )
        .split(popup_layout[1])[1]
}
use crate::audio_engine_dispatcher::Deck;
#[derive(Default, Debug)]
pub struct DeckWidget {
    is_selected: bool,
    deck: Deck,
    beat: BeatState,
    position: BeatPosition,
}

impl DeckWidget {
    fn new(app: &App, i: usize) -> Self {
        let is_selected = app.state.selected_deck == i;
        let deck = app.audio_engine_dispatcher.state.decks[i].clone();
        let beat = app.state.beat[i].clone();
        let position = app.state.positions[i].clone();

        DeckWidget {
            deck,
            is_selected,
            beat,
            position,
        }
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
            .borders(Borders::LEFT)
            .border_type(BorderType::Plain)
            .border_style(Style::default().fg(Color::Black));

        block.render(area, buf);
        buf.set_string(
            area.x,
            area.y + 2,
            self.deck.deck_short.to_string(),
            if self.is_selected {
                Style::default().add_modifier(Modifier::BOLD).fg(Color::Red)
            } else {
                Style::default()
                    .add_modifier(Modifier::BOLD)
                    .fg(Color::Black)
            },
        );

        let (position, duration) = if let Some(file_info) = self.deck.player_state.file_info {
            let position =
                self.deck.player_state.playhead_samples as f32 / file_info.sample_rate as f32;
            let duration = file_info.count_samples as f32 / file_info.sample_rate as f32;

            (Some(position), Some(duration))
        } else {
            (None, None)
        };

        buf.set_string(
            area.x + 4,
            area.y + 1,
            format!(
                "{} / {}",
                if let Some(position) = position {
                    format_time_elapsed(position)
                } else {
                    " --:--:--".to_string()
                },
                if let Some(duration) = duration {
                    format_time_length(duration)
                } else {
                    "--:--".to_string()
                }
            ),
            Style::default(),
        );
        buf.set_string(
            area.x + 4,
            area.y + 2,
            format_beat_position(self.position),
            Style::default(),
        );
        buf.set_string(
            area.x + 4,
            area.y + 3,
            format!(
                "{}{:.03}%     {:.02} BPM ",
                if self.deck.player_state.tempo < 0.0 {
                    '-'
                } else {
                    '+'
                },
                self.deck.player_state.tempo,
                self.beat.bpm,
            ),
            Style::default(),
        );

        buf.set_string(
            area.x + 4,
            area.y + 4,
            self.deck.metadata.comment,
            Style::default(),
        );

        let sample_rate = if let Some(file_info) = self.deck.player_state.file_info {
            file_info.sample_rate
        } else {
            0
        };
        buf.set_string(
            area.x + 28,
            area.y + 1,
            format_deck_looping(
                self.deck.player_state.playhead_samples,
                self.deck.player_state.looping,
                self.beat.bpm,
                sample_rate as f32,
            ),
            Style::default(),
        );

        let margin = 45;
        let waveform_width = area.width - margin - 2;
        let playhead_samples = self.deck.player_state.playhead_samples;

        if let Some(waveform) = &self.deck.waveform {
            let zoom = 16;

            let waveform_width_playheader: i32 = if zoom == 1 {
                if let Some(file_info) = self.deck.player_state.file_info {
                    if playhead_samples >= file_info.count_samples as i64 {
                        waveform_width as i32
                    } else if playhead_samples <= 0 {
                        -1
                    } else if playhead_samples < 0 {
                        -2
                    } else {
                        ((playhead_samples as f32 / file_info.count_samples as f32)
                            * waveform_width as f32) as i32
                    }
                } else {
                    -1
                }
            } else {
                (waveform_width / 2).into()
            };

            let waveform_len = waveform.bands.len();

            let mut max_sum_lo: f32 = -70.0;
            let mut max_sum_mi: f32 = -70.0;
            let mut max_sum_hi: f32 = -70.0;
            let resampled: Vec<[f32; 3]> = if zoom == 1 {
                let summary_chunk_size = waveform_len / waveform_width as usize;
                vec![0.0; waveform_width as usize]
                    .iter()
                    .enumerate()
                    .map(|(i, _)| {
                        let mut summed_lo = 0.0;
                        let mut summed_mi = 0.0;
                        let mut summed_hi = 0.0;
                        for c in 0..summary_chunk_size {
                            let chunk_bands = waveform.bands[(summary_chunk_size * i) + c];
                            summed_lo += chunk_bands[0];
                            summed_mi += chunk_bands[1];
                            summed_hi += chunk_bands[2];
                        }

                        let summed_lo = summed_lo / summary_chunk_size as f32;
                        let summed_mi = summed_mi / summary_chunk_size as f32;
                        let summed_hi = summed_hi / summary_chunk_size as f32;

                        max_sum_lo = max_sum_lo.max(summed_lo);
                        max_sum_mi = max_sum_mi.max(summed_mi);
                        max_sum_hi = max_sum_hi.max(summed_hi);
                        [summed_lo, summed_mi, summed_hi]
                    })
                    .collect()
            } else {
                let summary_chunk_size = waveform_len / waveform_width as usize / zoom;
                let waveform_playhead_index =
                    playhead_samples.div_euclid(waveform.window_size as i64) as i64;
                let waveform_start_index: i64 = waveform_playhead_index
                    - (waveform_width / 2) as i64 * summary_chunk_size as i64;
                vec![0.0; waveform_width as usize]
                    .iter()
                    .enumerate()
                    .map(|(i, _)| {
                        let mut summed_lo = 0.0;
                        let mut summed_mi = 0.0;
                        let mut summed_hi = 0.0;
                        let waveform_sum_index: i64 =
                            waveform_start_index + summary_chunk_size as i64 * i as i64;
                        debug!(
                            "waveform_sum_index: {} waveform_len: {}",
                            waveform_sum_index, waveform_len
                        );
                        if waveform_sum_index >= 0
                            && waveform_sum_index < waveform_len as i64 - summary_chunk_size as i64
                        {
                            let waveform_sum_index = waveform_sum_index as usize;
                            for c in 0..summary_chunk_size {
                                let chunk_bands = waveform.bands[waveform_sum_index + c];
                                summed_lo += chunk_bands[0];
                                summed_mi += chunk_bands[1];
                                summed_hi += chunk_bands[2];
                            }
                            summed_lo = summed_lo / summary_chunk_size as f32;
                            summed_mi = summed_mi / summary_chunk_size as f32;
                            summed_hi = summed_hi / summary_chunk_size as f32;

                            max_sum_lo = max_sum_lo.max(summed_lo);
                            max_sum_mi = max_sum_mi.max(summed_mi);
                            max_sum_hi = max_sum_hi.max(summed_hi);
                        } else {
                            summed_lo = -70.0;
                            summed_mi = -70.0;
                            summed_hi = -70.0;
                        }

                        [summed_lo, summed_mi, summed_hi]
                    })
                    .collect()
            };

            let gain_lo = if max_sum_lo > -70.0 {
                0.0 - max_sum_lo
            } else {
                0.0
            };
            let gain_mi = if max_sum_mi > -70.0 {
                0.0 - max_sum_mi
            } else {
                0.0
            };
            let gain_hi = if max_sum_hi > -70.0 {
                0.0 - max_sum_hi
            } else {
                0.0
            };
            debug!("max_sum_lo: {} {}", max_sum_lo, gain_lo);
            debug!("max_sum_hi: {} {}", max_sum_hi, gain_hi);
            let resampled: Vec<[f32; 3]> = resampled
                .iter()
                .map(|[l, m, h]| [l + gain_lo, m + gain_mi, h + 66.6])
                .collect();

            let bars = [
                tui::symbols::block::FULL,
                tui::symbols::block::SEVEN_EIGHTHS,
                tui::symbols::block::THREE_QUARTERS,
                tui::symbols::block::FIVE_EIGHTHS,
                tui::symbols::block::HALF,
                tui::symbols::block::THREE_EIGHTHS,
                tui::symbols::block::ONE_QUARTER,
                tui::symbols::block::ONE_EIGHTH,
            ];

            let tresholds: Vec<f32> = [0.0; 128]
                .iter()
                .enumerate()
                .map(|(i, _)| 0.0 - (0.0015 * (i as f32).powi(2)))
                .collect();

            debug!("treshold min: {}", tresholds.last().unwrap());

            for (x, bands) in resampled.iter().enumerate() {
                for y in 0..3 {
                    let summed = bands[2 - y];
                    let mut b: usize = tresholds.len() - 1;
                    for i in 0..tresholds.len() {
                        if summed >= tresholds[i] {
                            b = i;
                            break;
                        }
                    }

                    if x as i32 == waveform_width_playheader {
                        trace!(
                            "x: {} lo: {} mi: {} hi: {}",
                            x,
                            bands[0],
                            bands[1],
                            bands[2]
                        );
                    }

                    let mut block_type = if x as i32 == waveform_width_playheader {
                        2
                    } else {
                        0
                    };
                    let style = {
                        let brightness = 128 + b as u8;
                        let color = if b == 127 {
                            Color::Rgb(255, 255, 255)
                        } else if y == 0 {
                            Color::Rgb(0, 0, brightness)
                        } else if y == 1 {
                            Color::Rgb(0, brightness, 0)
                        } else {
                            Color::Rgb(brightness, 0, 0)
                        };
                        Style::fg(Style::default(), color).bg(if b == 127 {
                            Color::Black
                        } else {
                            Color::White
                        })
                    };

                    buf.set_string(
                        area.x + margin + (x as u16),
                        area.y + 1 + (y as u16),
                        bars[block_type],
                        style,
                    );
                }
            }
            if waveform_width_playheader == -1 {
                for y in 0..3 {
                    buf.set_string(
                        area.x + margin - 1,
                        area.y + 1 + (y as u16),
                        bars[2],
                        Style::fg(Style::default(), Color::White).bg(Color::Black),
                    )
                }
            }
        }
    }
}

pub fn format_deck_looping(
    playhead_samples: i64,
    looping: Option<LoopState>,
    bpm: f32,
    sample_rate: f32,
) -> String {
    match looping {
        None => "Loop: 00 OFF".to_string(),
        Some(LoopState {
            enabled,
            start,
            end,
        }) => {
            if sample_rate == 0.0 {
                return "Loop: 00 OFF".to_string();
            }
            let loop_size_secs = (end - start) as f32 / sample_rate;
            let loop_size_beats = (loop_size_secs * (bpm / 60.0)).round();
            let enabled = enabled && playhead_samples >= start && playhead_samples <= end;
            format!(
                "Loop: {:02} {}",
                loop_size_beats,
                if enabled { "ON" } else { "OFF" }
            )
        }
    }
}

#[derive(Debug)]
pub struct LibraryWidget<'a> {
    library_state: &'a LibraryState,
    selected_deck_short: char,
}

impl<'a> LibraryWidget<'a> {
    fn new(app: &'a App, library_state: &'a LibraryState) -> Self {
        LibraryWidget {
            library_state,
            selected_deck_short: match app.state.selected_deck {
                0 => 'A',
                1 => 'B',
                2 => 'C',
                3 => 'D',
                _ => panic!("Invalid selected deck"),
            },
        }
    }
    fn render_track_line(&self, selected: bool, item: LibraryItem) -> String {
        let selected = if selected {
            format!("{}>", self.selected_deck_short).to_string()
        } else {
            "  ".to_string()
        };
        let name = match item {
            LibraryItem::File {
                name,
                path: _,
                metadata: None,
            } => name,
            LibraryItem::File {
                name,
                path: _,
                metadata: Some(metadata),
            } => {
                let (artist, title) = (&metadata.artist, &metadata.title);
                if artist.is_empty() && title.is_empty() {
                    name
                } else {
                    format!(
                        "{} - {} | {}bpm | {}",
                        metadata.artist, metadata.title, metadata.bpm, metadata.comment
                    )
                }
            }
            LibraryItem::Dir(name) => name,
        };
        format!("{} {}", selected, name)
    }
}

impl<'a> Widget for LibraryWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // Little hack to hand out the library height
        LIBRARY_HEIGHT.store(area.height, Ordering::Relaxed);

        let block = Block::default()
            .title(format!(" {} ", self.library_state.path))
            .borders(Borders::LEFT)
            .border_type(BorderType::Plain);
        trace!("area.height: {}", area.height);

        let virtual_list_range = {
            let half_area_height = (area.height) / 2;
            let start = self.library_state.selected as i64 - half_area_height as i64;
            let end = self.library_state.selected as i64 - 1 + half_area_height as i64;
            (start, end)
        };
        for i in 0..area.height as usize {
            let track_i = virtual_list_range.0 + i as i64;

            let track_line = if track_i > self.library_state.items.len() as i64 - 1
                || track_i < 0
                || self.library_state.items.is_empty()
            {
                "   ...".to_string()
            } else {
                let track_i = track_i as usize;
                let item = self.library_state.items[track_i].clone();
                let selected = track_i == self.library_state.selected;
                self.render_track_line(selected, item)
            };

            buf.set_string(
                area.x + 2,
                area.y + (i as u16),
                track_line,
                Style::default(),
            );
        }
        block.render(area, buf);
    }
}

#[derive(Debug)]
pub struct TopBar {
    main_beat: BeatState,
}

impl TopBar {
    fn new(app: &App) -> Self {
        TopBar {
            main_beat: app.state.beat[4],
        }
    }
}

impl Widget for TopBar {
    fn render(self, area: Rect, buf: &mut Buffer) {
        trace!("area.height: {}", area.height);

        let bpm_text = format!("bpm: {:3.02}", self.main_beat.bpm);

        let block = Block::default()
            .borders(Borders::LEFT)
            .border_type(BorderType::Plain);

        block.render(area, buf);
        buf.set_string(
            area.x + area.width - bpm_text.len() as u16 - 2,
            area.y,
            bpm_text,
            Style::default(),
        );
    }
}

/*
 *
 *  61.0 => 01:01.0
 *
 */
pub fn format_time_elapsed(time_sec: f32) -> String {
    let sign = if time_sec >= 0.0 { "+" } else { "-" };
    let time_sec = time_sec.abs();
    let minutes = (time_sec / 60.0) as i32;
    let seconds = (time_sec).rem_euclid(60.0) as i32;
    let miliseconds = (time_sec * 100.0).rem_euclid(100.0) as i32;
    format!("{}{:02}:{:02}.{:02}", sign, minutes, seconds, miliseconds)
}
pub fn format_time_length(time_sec: f32) -> String {
    let minutes = (time_sec / 60.0) as i32;
    let seconds = (time_sec).rem_euclid(60.0) as i32;
    format!("{:02}:{:02}", minutes, seconds)
}

pub fn format_bpm(bpm: f32, tempo: f32) -> String {
    format!("{:.02}", bpm * tempo)
}

pub fn format_beat_position(beat_position: BeatPosition) -> String {
    let mut beat = format!("{:.01}", beat_position.beat());
    if beat == "5.0" {
        beat = "1.0".to_string();
    }
    format!(" {}      / {:.00}", beat, beat_position.bar(4.0),)
}
#[cfg(test)]
mod tests {
    use crate::ui::format_time_elapsed;

    #[test]
    fn test_format_time_elapsed() {
        assert_eq!(format_time_elapsed(1.0), "+00:01.00".to_string());
        assert_eq!(format_time_elapsed(1.1), "+00:01.10".to_string());
        assert_eq!(format_time_elapsed(60.0), "+01:00.00".to_string());
        assert_eq!(format_time_elapsed(61.3), "+01:01.30".to_string());
        assert_eq!(format_time_elapsed(61.03), "+01:01.03".to_string());
        assert_eq!(format_time_elapsed(-61.03), "-01:01.03".to_string());
    }
}
