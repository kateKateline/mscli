use ratatui::{prelude::*, widgets::*};
use crate::app::{App, FocusedPanel};

pub struct Status;

impl Status {
    pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
        let is_focused = app.focused_panel == FocusedPanel::Controls;

        let block = Block::default()
            .borders(Borders::TOP)
            .style(if is_focused {
                Style::default().fg(Color::White).bold().bg(Color::Black)
            } else {
                Style::default().fg(Color::DarkGray).bg(Color::Black)
            });

        let inner = block.inner(area);
        frame.render_widget(block, area);

        let columns = Layout::horizontal([
            Constraint::Percentage(30),
            Constraint::Percentage(40),
            Constraint::Percentage(30),
        ])
        .split(inner);

        if let Some(song) = app.get_current_song() {
            let left = Paragraph::new(vec![
                Line::from(Span::styled(&song.title, Style::default().fg(Color::White).bold())),
                Line::from(Span::styled(&song.artist, Style::default().fg(Color::White))),
            ]);
            frame.render_widget(left, columns[0]);

            let center = Layout::vertical([
                Constraint::Length(2),
                Constraint::Length(2),
            ])
            .split(columns[1]);

            let play = if app.playing { "PAUSE" } else { "PLAY" };
            let controls = Paragraph::new(format!("PREV    {}    NEXT", play))
                .alignment(Alignment::Center)
                .style(Style::default().fg(Color::White).bold());
            frame.render_widget(controls, center[0]);

            frame.render_widget(
                Paragraph::new("").style(Style::default().fg(Color::White)),
                center[1],
            );
        }

        let volume = Paragraph::new(format!("VOL {:>3}%", app.volume))
            .alignment(Alignment::Right)
            .style(Style::default().fg(Color::White));
        frame.render_widget(volume, columns[2]);
    }
}
