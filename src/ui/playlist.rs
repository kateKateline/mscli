use ratatui::{prelude::*, widgets::*};
use crate::app::{App, FocusedPanel};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Playlist;

impl Playlist {
    pub fn render(frame: &mut Frame, app: &mut App, area: Rect, scanning: bool) {
        let is_focused = app.focused_panel == FocusedPanel::Playlist;

        let block = Block::default()
            .title(" MUSICA ")
            .title_alignment(Alignment::Center)
            .borders(Borders::RIGHT)
            .border_type(BorderType::Plain)
            .style(if is_focused {
                Style::default().fg(Color::White).bold().bg(Color::Black)
            } else {
                Style::default().fg(Color::DarkGray).bg(Color::Black)
            });

        let inner = block.inner(area);
        frame.render_widget(block, area);

        let sections = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(4),
        ])
        .split(inner);

        let time = Paragraph::new(current_time_label())
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::White).bold().bg(Color::Black));
        frame.render_widget(time, sections[0]);

        let heading = Paragraph::new("QUEUE")
            .style(Style::default().fg(Color::White).bold());
        frame.render_widget(heading, sections[1]);

        let columns = Paragraph::new("  COV  TITLE                ARTIST        ALBUM        TIME")
            .style(Style::default().fg(Color::White));
        frame.render_widget(columns, sections[2]);

        let list_area = sections[3];

        if app.playlist.is_empty() {
            let message = if scanning {
                "Scanning ~/Music..."
            } else {
                "No songs found in ~/Music"
            };
            let empty = Paragraph::new(message)
                .style(Style::default().fg(Color::Gray))
                .alignment(Alignment::Center);
            frame.render_widget(empty, list_area);
            return;
        }

        let visible_rows = list_area.height as usize;
        app.ensure_selected_visible(visible_rows);

        let start = app.playlist_scroll;
        let end = usize::min(start + visible_rows, app.playlist.len());
        let tick = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() / 300)
            .unwrap_or_default();

        for (row, idx) in (start..end).enumerate() {
            let song = &app.playlist[idx];
            let is_selected = idx == app.selected_song;
            let is_playing = idx == app.current_song_index;

            let prefix = if is_playing {
                " >>"
            } else if is_selected {
                "> "
            } else {
                "  "
            };

            let style = if is_selected {
                Style::default().fg(Color::Black).bg(Color::White).bold()
            } else if is_playing {
                Style::default().fg(Color::White).bold()
            } else {
                Style::default().fg(Color::Gray)
            };

            let cover = if is_playing { "[##]" } else { "[  ]" };
            let duration = format_time(song.duration);
            let title_text = if is_selected || is_playing {
                marquee_text(&song.title, 19, tick)
            } else {
                pad_text(&song.title, 19)
            };
            let artist_text = if is_selected || is_playing {
                marquee_text(&song.artist, 12, tick)
            } else {
                pad_text(&song.artist, 12)
            };
            let album_text = if is_selected || is_playing {
                marquee_text(&song.album, 12, tick)
            } else {
                pad_text(&song.album, 12)
            };
            let line = Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(format!("{cover} "), style),
                Span::styled(title_text, style),
                Span::styled(" ", style),
                Span::styled(artist_text, style),
                Span::styled(" ", style),
                Span::styled(album_text, style),
                Span::styled(" ", style),
                Span::styled(duration, style),
            ]);

            if let Some(y) = list_area.y.checked_add(row as u16) {
                frame.render_widget(
                    line,
                    Rect {
                        x: list_area.x,
                        y,
                        width: list_area.width,
                        height: 1,
                    },
                );
            }
        }
    }
}

fn marquee_text(value: &str, width: usize, tick: u128) -> String {
    let chars: Vec<char> = value.chars().collect();
    if chars.len() <= width {
        return pad_text(value, width);
    }

    let cycle = chars.len().saturating_sub(width).saturating_add(1);
    let start = (tick as usize) % cycle;
    let mut text = String::new();

    for ch in chars.iter().cycle().skip(start).take(width) {
        text.push(*ch);
    }

    if text.chars().count() < width {
        text.push_str(&" ".repeat(width - text.chars().count()));
    }

    text
}

fn pad_text(value: &str, width: usize) -> String {
    let mut text: String = value.chars().take(width).collect();
    let len = text.chars().count();
    if len < width {
        text.push_str(&" ".repeat(width - len));
    }
    text
}

fn format_time(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn current_time_label() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    let jakarta_seconds = (seconds + 7 * 60 * 60) % (24 * 60 * 60);
    let hours = jakarta_seconds / 3600;
    let minutes = (jakarta_seconds % 3600) / 60;
    format!("{hours:02}:{minutes:02}")
}
