use std::sync::atomic::{AtomicU16, Ordering};

use libmetadata::KeyContainer;
use libplayer::{BeatPosition, LoopState};
use once_cell::sync::Lazy;
use tracing::trace;
use tui::{
    backend::Backend,
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, BorderType, Borders, Clear, Widget},
    Frame,
};
use tui_logger::{TuiLoggerLevelOutput, TuiLoggerSmartWidget, TuiWidgetState};

pub static LIBRARY_HEIGHT: AtomicU16 = AtomicU16::new(0);

pub fn ui<B: Backend>(f: &mut Frame<B>, app: &App) {
    match app.backend.state.screen {
        Screen::Log => ShowLogScreen(f, &app.tui_widget_state),
        Screen::Exit => ShowExitScreen(f),
        Screen::Main => {
            Skeleton {
                top_bar: TopBar::new(app),
                decks: (0..4)
                    .map(|i| DeckWidget::new(app, i))
                    .collect::<Vec<DeckWidget>>()
                    .try_into()
                    .unwrap(),
                library: LibraryWidget::new(app, &app.backend.state.library),
                popup: &app.backend.state.popup,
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
        let chunks_horizontal = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(1), Constraint::Percentage(100)])
            .split(f.size());
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(7),
                Constraint::Length(7),
                Constraint::Length(7),
                Constraint::Length(7),
                Constraint::Length(75),
            ])
            .split(chunks_horizontal[1]);

        f.render_widget(self.top_bar, chunks[0]);

        for (i, deck) in self.decks.into_iter().enumerate() {
            f.render_widget(deck, chunks[i + 1]);
        }
        f.render_widget(self.library, chunks[5]);

        if let Some(popup) = self.popup {
            match popup {
                PopupState::AddToPlaylist(state) => {
                    let area = centered_rect(60, 20, f.size());
                    f.render_widget(Clear, area); //this clears out the background
                    f.render_widget(AddToPlaylistPopup { state }, area)
                }
                PopupState::DeletePlaylistItem(widget) => {
                    let area = centered_rect(60, 20, f.size());
                    f.render_widget(Clear, area); //this clears out the background
                    f.render_widget(widget.clone(), area)
                }
                PopupState::MainMenu => {
                    let area = side_bottom_rect(60, 20, f.size());
                    f.render_widget(Clear, area); //this clears out the background
                    f.render_widget(
                        MainMenuPopup {
                            state: &MainMenuState {},
                        },
                        area,
                    )
                }
            };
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

fn side_bottom_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage(100 - percent_y),
                Constraint::Percentage(percent_y),
            ]
            .as_ref(),
        )
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage(100 - percent_x),
                Constraint::Percentage(percent_x),
            ]
            .as_ref(),
        )
        .split(popup_layout[1])[1]
}
use crate::{
    app::App,
    backend::{AddToPlaylistState, BeatState, Deck, Playlist, PopupState, Screen, WaveformMode},
    colors,
    library::{LibraryItem, LibraryState},
};
#[derive(Default, Debug)]
pub struct DeckWidget {
    is_selected: bool,
    deck: Deck,
    deck_index: usize,
    beat: BeatState,
    position: BeatPosition,
    waveform_mode: WaveformMode,
}

static WAVEFORM_TRESHOLDS: Lazy<Vec<f32>> = Lazy::new(|| {
    [0.0; 128]
        .iter()
        .enumerate()
        .map(|(i, _)| 0.0 - (0.0015 * (i as f32).powi(2)))
        .collect()
});

impl DeckWidget {
    fn new(app: &App, i: usize) -> Self {
        let is_selected = app.backend.selected_deck() == i;
        let deck = app.backend.state.decks[i].clone();
        let beat = app.backend.state.beat[i];
        let position = app.backend.state.positions[i];
        let waveform_mode = app.backend.state.waveform_mode;

        DeckWidget {
            deck,
            is_selected,
            deck_index: i,
            beat,
            position,
            waveform_mode,
        }
    }

    fn render_waveform(&self, area: Rect, buf: &mut Buffer) {
        let mode = self.waveform_mode;
        let margin = 45;
        let waveform_width = area.width - margin - 2;
        let playhead_samples = self.deck.player_state.playhead_samples;
        let playheader_x: Option<i32> =
            if self.deck.waveform.is_some() && mode == WaveformMode::Overview {
                Some(if let Some(file_info) = self.deck.player_state.file_info {
                    if playhead_samples >= file_info.count_samples as i64 {
                        waveform_width as i32
                    } else if playhead_samples == 0 {
                        -1
                    } else if playhead_samples < 0 {
                        -2
                    } else {
                        ((playhead_samples as f32 / file_info.count_samples as f32)
                            * waveform_width as f32) as i32
                    }
                } else {
                    -1
                })
            } else if mode == WaveformMode::Overview {
                None
            } else {
                Some((waveform_width / 2).into())
            };

        if let Some(playheader_x) = playheader_x {
            let playheader_color = Color::Black;
            buf.set_string(
                (area.x as i32 + margin as i32 + playheader_x) as u16,
                area.y,
                tui::symbols::block::SEVEN_EIGHTHS,
                Style::fg(Style::default(), Color::White).bg(playheader_color),
            );
            buf.set_string(
                (area.x as i32 + margin as i32 + playheader_x) as u16,
                area.y + 4,
                tui::symbols::block::SEVEN_EIGHTHS,
                Style::fg(Style::default(), Color::White).bg(playheader_color),
            );
        }
        if let Some(waveform) = &self.deck.waveform {
            let waveform_len = waveform.bands.len();

            let resampled: Vec<[f32; 3]> = if mode == WaveformMode::Overview {
                let summary_chunk_size = waveform_len / waveform_width as usize;
                vec![0.0; waveform_width as usize]
                    .iter()
                    .enumerate()
                    .map(|(i, _)| {
                        let [mut summed_lo, mut summed_mi, mut summed_hi] = [0.0; 3];

                        for c in 0..summary_chunk_size {
                            let chunk_pos = summary_chunk_size * i + c;
                            let chunk_bands = waveform.bands[chunk_pos];
                            for (i, sum) in [&mut summed_lo, &mut summed_mi, &mut summed_hi]
                                .iter_mut()
                                .enumerate()
                            {
                                **sum += chunk_bands[i];
                            }
                        }

                        for sum in [&mut summed_lo, &mut summed_mi, &mut summed_hi] {
                            *sum /= summary_chunk_size as f32;
                        }

                        [summed_lo, summed_mi, summed_hi]
                    })
                    .collect()
            } else if let WaveformMode::Zoom = mode {
                let bpm = if self.deck.metadata.bpm <= 0.0 {
                    128.0
                } else {
                    self.deck.metadata.bpm
                };

                let summary_chunk_size: i64 = (waveform.sample_rate as f32
                    / waveform.window_size as f32
                    / (bpm / 60.0)
                    / 7.0) as i64;

                let waveform_playhead_pos = (playhead_samples / waveform.window_size as i64)
                    .div_euclid(summary_chunk_size)
                    * summary_chunk_size;

                let waveform_start_pos: i64 =
                    waveform_playhead_pos - (waveform_width as i64 / 2) * summary_chunk_size;

                //
                vec![0.0; waveform_width as usize]
                    .iter()
                    .enumerate()
                    .map(|(i, _)| {
                        let [mut summed_lo, mut summed_mi, mut summed_hi] = [0.0; 3];

                        let waveform_sum_pos: i64 =
                            waveform_start_pos + summary_chunk_size * i as i64;

                        if waveform_sum_pos >= 0
                            && waveform_sum_pos < waveform_len as i64 - summary_chunk_size
                        {
                            let waveform_sum_pos = waveform_sum_pos as usize;
                            for c in 0..summary_chunk_size {
                                let chunk_bands = waveform.bands[waveform_sum_pos + c as usize];
                                for (i, sum) in [&mut summed_lo, &mut summed_mi, &mut summed_hi]
                                    .iter_mut()
                                    .enumerate()
                                {
                                    **sum += chunk_bands[i];
                                }
                            }

                            for sum in [&mut summed_lo, &mut summed_mi, &mut summed_hi] {
                                *sum /= summary_chunk_size as f32;
                            }
                        } else {
                            for sum in [&mut summed_lo, &mut summed_mi, &mut summed_hi] {
                                *sum = -70.0;
                            }
                        }

                        [summed_lo, summed_mi, summed_hi]
                    })
                    .collect()
            } else {
                unreachable!();
            };

            for (x, bands) in resampled.iter().enumerate() {
                for y in 0..3 {
                    let summed = bands[2 - y];
                    let b = WAVEFORM_TRESHOLDS
                        .iter()
                        .position(|t| summed >= *t)
                        .unwrap_or(WAVEFORM_TRESHOLDS.len() - 1);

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

                        let background = Color::Black;
                        Style::fg(Style::default(), color).bg(background)
                    };
                    buf.set_string(
                        area.x + margin + (x as u16),
                        area.y + 1 + (y as u16),
                        tui::symbols::block::FULL,
                        style,
                    );
                }
            }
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
        let background = colors::deck_color(self.deck_index);
        let block = Block::default()
            .title(title)
            .borders(Borders::LEFT)
            .border_type(BorderType::Plain)
            .border_style(Style::default().fg(if self.is_selected {
                background
            } else {
                Color::Black
            }));

        block.render(area, buf);
        buf.set_string(
            area.x,
            area.y,
            self.deck.deck_short.to_string(),
            Style::default().fg(Color::Black).bg(background),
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
        let key = format_key(
            &self.deck.metadata.key,
            self.deck.metadata.bpm,
            self.beat.bpm,
        );
        buf.set_string(
            area.x + 4,
            area.y + 3,
            format!(
                "{}{:.03}%     {:.02} BPM {}",
                if self.deck.player_state.tempo < 0.0 {
                    '-'
                } else {
                    '+'
                },
                self.deck.player_state.tempo,
                self.beat.bpm,
                key
            ),
            Style::default(),
        );

        buf.set_string(
            area.x + 4,
            area.y + 4,
            self.deck.metadata.comment.clone(),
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
            if let Some(LoopState { enabled: true, .. }) = self.deck.player_state.looping {
                Style::default().fg(Color::Red)
            } else {
                Style::default()
            },
        );

        self.render_waveform(area, buf);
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
    selected_deck: usize,
    selected_deck_short: char,
    main_beat: BeatState,
}

impl<'a> LibraryWidget<'a> {
    fn new(app: &'a App, library_state: &'a LibraryState) -> Self {
        LibraryWidget {
            library_state,
            selected_deck_short: match app.backend.selected_deck() {
                0 => 'A',
                1 => 'B',
                2 => 'C',
                3 => 'D',
                _ => panic!("Invalid selected deck"),
            },
            selected_deck: app.backend.selected_deck(),
            main_beat: app.backend.state.beat[4],
        }
    }
    fn format_track_line(&self, selected: bool, item: LibraryItem) -> String {
        let selected = if selected {
            format!("  {}>", self.selected_deck_short)
        } else {
            "    ".to_string()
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
                let bpm = metadata.bpm;
                let key = format_key(&metadata.key, bpm, self.main_beat.bpm);

                if artist.is_empty() && title.is_empty() {
                    name
                } else {
                    format!(
                        "{:03} | {: <3.3} |  {: <16.16} | {: <32.32} | {: <12.12} |  {}",
                        bpm, key, metadata.artist, metadata.title, metadata.mood, metadata.comment
                    )
                }
            }
            LibraryItem::Dir(name) => name,
            LibraryItem::Section { name } => {
                format!(" -- {} --", name)
            }
        };
        format!("{} {}", selected, name)
    }
}

pub fn format_key(key: &KeyContainer, initial_bpm: f32, transposed_bpm: f32) -> String {
    match key {
        KeyContainer::Invalid(invalid_key) => invalid_key.to_string(),
        KeyContainer::Key(key) => if initial_bpm == 0.0 || transposed_bpm == 0.0 {
            *key
        } else {
            key.transpose_bpm(initial_bpm, transposed_bpm)
        }
        .lancelot(),
    }
}

impl<'a> Widget for LibraryWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // Little hack to hand out the library height
        LIBRARY_HEIGHT.store(area.height - 1, Ordering::Relaxed);

        let block = Block::default()
            .title(format!("{} ", self.library_state.path))
            .borders(Borders::LEFT)
            .border_type(BorderType::Plain);
        trace!("area.height: {}", area.height);

        let virtual_list_range = {
            let half_area_height = (area.height) / 2;
            let start = self.library_state.selected as i64 - half_area_height as i64;
            let end = self.library_state.selected as i64 - 1 + half_area_height as i64;
            (start, end)
        };
        for i in 0..(area.height - 1) as usize {
            let track_i = virtual_list_range.0 + i as i64;
            let selected = track_i as usize == self.library_state.selected;

            let track_line = if track_i > self.library_state.items.len() as i64 - 1
                || track_i < 0
                || self.library_state.items.is_empty()
            {
                "     ...".to_string()
            } else {
                let track_i = track_i as usize;
                let item = self.library_state.items[track_i].clone();
                self.format_track_line(selected, item)
            };

            buf.set_string(
                area.x + 2,
                area.y + 1 + (i as u16),
                format!("{: <128.128}", track_line),
                if selected {
                    let background = colors::deck_color(self.selected_deck);
                    Style::default().fg(Color::Black).bg(background)
                } else {
                    Style::default()
                },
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
            main_beat: app.backend.state.beat[4],
        }
    }
}

impl Widget for TopBar {
    fn render(self, area: Rect, buf: &mut Buffer) {
        trace!("area.height: {}", area.height);

        let bpm_text = format!("bpm: {:3.02}", self.main_beat.bpm);

        let block = Block::default();

        block.render(area, buf);
        buf.set_string(
            area.x + area.width - bpm_text.len() as u16 - 2,
            area.y,
            bpm_text,
            Style::default(),
        );
    }
}

struct AddToPlaylistPopup<'a> {
    state: &'a AddToPlaylistState,
}

impl<'a> AddToPlaylistPopup<'a> {
    fn format_playlist_line(&self, selected: bool, item: Playlist) -> String {
        let selected = if selected {
            " >".to_string()
        } else {
            "  ".to_string()
        };
        format!("{} {}", selected, item.name)
    }
}

impl<'a> Widget for AddToPlaylistPopup<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default()
            .title(" Add to Playlist")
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
            let playlist_i = virtual_list_range.0 + i as i64;
            let selected = playlist_i as usize == self.state.selected;
            let track_line = if playlist_i > self.state.items.len() as i64 - 1
                || playlist_i < 0
                || self.state.items.is_empty()
            {
                "   ...".to_string()
            } else {
                let playlist_i = playlist_i as usize;
                let item = self.state.items[playlist_i].clone();
                self.format_playlist_line(selected, item)
            };

            buf.set_string(
                area.x + 2,
                area.y + 1 + i,
                format!("{: <128.128}", track_line),
                if selected {
                    Style::default().fg(Color::Black).bg(Color::Gray)
                } else {
                    Style::default()
                },
            );
        }
    }
}

#[derive(Debug, Clone)]
pub struct DeletePlaylistItemPopup {
    pub selected: usize,
    pub filename: String,
}

impl Widget for DeletePlaylistItemPopup {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default()
            .title(" Remove from Playlist")
            .borders(Borders::ALL);

        block.render(area, buf);
        buf.set_string(
            area.x + 2,
            area.y + 1,
            format!("Do you really want to remove {} ?", self.filename),
            Style::default(),
        );
    }
}

struct MainMenuState {}
struct MainMenuPopup<'a> {
    state: &'a MainMenuState,
}

impl<'a> MainMenuPopup<'a> {
    fn format_playlist_line(&self, selected: bool, item: Playlist) -> String {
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
