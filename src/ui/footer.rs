use ratatui::{prelude::*, widgets::*};
use crate::app::App;

pub struct Footer;

impl Footer {
    pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
        let sections = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(area);

        if let Some(song) = app.get_current_song() {
            let progress_sec = (app.progress / 1000.0) as u32;
            let song_duration = song.duration;

            // Time display
            let time_str = format!(
                "{}:{:02}/{}:{:02}",
                progress_sec / 60,
                progress_sec % 60,
                song_duration / 60,
                song_duration % 60
            );
            let time_line = Line::from(Span::styled(
                time_str,
                Style::default().fg(Color::White),
            ));
            let time_para = Paragraph::new(time_line).alignment(Alignment::Center);
            frame.render_widget(time_para, sections[0]);

            // Progress bar with gaps
            let progress_area = sections[1];
            app.progress_bar_area = Some(progress_area);

            let mut spans = vec![];
            spans.push(Span::styled(" ", Style::default().fg(Color::White)));

            let bar_width = (progress_area.width as usize).saturating_sub(2).max(1);
            let filled = if song_duration == 0 {
                0.0
            } else {
                (progress_sec as f32 / song_duration as f32 * bar_width as f32).round() as f32
            };

            for i in 0..bar_width {
                if (i as f32) < filled {
                    spans.push(Span::styled("═", Style::default().fg(Color::White)));
                } else {
                    spans.push(Span::styled("─", Style::default().fg(Color::DarkGray)));
                }
            }

            spans.push(Span::styled(" ", Style::default().fg(Color::White)));

            let progress_line = Line::from(spans);
            frame.render_widget(progress_line, progress_area);
        } else {
            app.progress_bar_area = None;
        }

        let text = "q quit | arrows navigate | enter select | space play/pause | tab focus | +/- volume";
        let line = Line::from(vec![
            Span::styled(
                text,
                Style::default()
                    .fg(Color::White)
                    .bg(Color::Black),
            ),
        ]);

        let centered = Paragraph::new(line)
            .alignment(Alignment::Center);

        frame.render_widget(centered, sections[2]);
    }
}
