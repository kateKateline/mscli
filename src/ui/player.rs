use ratatui::{prelude::*, widgets::*};
use crate::app::{App, FocusedPanel};
use crate::components::AlbumCover;

pub struct Player;

impl Player {
    pub fn render(frame: &mut Frame, app: &App, area: Rect) {
        let is_focused = app.focused_panel == FocusedPanel::Player;
        
        let border_style = if is_focused {
            Style::default().fg(Color::White).bold()
        } else {
            Style::default().fg(Color::DarkGray)
        };

        let block = Block::default()
            .borders(Borders::NONE)
            .border_style(border_style)
            .style(Style::default().fg(Color::White).bg(Color::Black));

        let inner = block.inner(area);
        frame.render_widget(block, area);

        if let Some(song) = app.get_current_song() {
            let chunks = Layout::vertical([
                Constraint::Length(2),
                Constraint::Min(12),
                Constraint::Length(5),
                Constraint::Length(3),
            ])
            .split(inner);

            let eyebrow = Paragraph::new("NOW PLAYING")
                .style(Style::default().fg(Color::Gray).bold())
                .alignment(Alignment::Center);
            frame.render_widget(eyebrow, chunks[0]);

            let cover_area = centered_rect(chunks[1], 32, 14);
            let mut cover_buf = Buffer::empty(cover_area);
            AlbumCover::render(cover_area, &mut cover_buf, app.get_current_cover());
            frame.buffer_mut().merge(&cover_buf);

            let details = vec![
                Line::from(Span::styled(&song.title, Style::default().fg(Color::White).bold())),
                Line::from(Span::styled(&song.artist, Style::default().fg(Color::Gray))),
                Line::from(Span::styled(&song.album, Style::default().fg(Color::DarkGray))),
            ];
            let details = Paragraph::new(details)
                .alignment(Alignment::Center)
                .style(Style::default().fg(Color::White).bg(Color::Black));
            frame.render_widget(details, chunks[2]);

            let state = if app.playing { "PLAYING" } else { "PAUSED" };
            let status = Paragraph::new(state)
                .alignment(Alignment::Center)
                .style(Style::default().fg(Color::White).bold());
            frame.render_widget(status, chunks[3]);
        } else {
            let msg = Line::from(vec![Span::styled(
                "No song selected",
                Style::default().fg(Color::Gray),
            )]);
            frame.render_widget(msg, inner);
        }
    }
}

fn centered_rect(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    }
}
