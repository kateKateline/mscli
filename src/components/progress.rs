use ratatui::{
    prelude::*,
};

pub struct ProgressBar {
    pub current: u64,
    pub total: u64,
}

impl ProgressBar {
    pub fn new(current: u64, total: u64) -> Self {
        Self { current, total }
    }

    pub fn render(&self, area: Rect, buf: &mut Buffer) {
        let percentage = if self.total == 0 {
            0.0
        } else {
            (self.current as f64 / self.total as f64).min(1.0)
        };

        let filled = (area.width as f64 * percentage) as u16;
        let empty = area.width.saturating_sub(filled);

        let mut content = String::new();
        content.push_str(&"█".repeat(filled as usize));
        content.push_str(&"░".repeat(empty as usize));

        let line = Line::from(vec![Span::styled(
            content,
            Style::default().fg(Color::White),
        )]);

        line.render(area, buf);
    }

    pub fn render_with_time(&self, area: Rect, buf: &mut Buffer, current_sec: u32, total_sec: u32) {
        let current_time = format_time(current_sec);
        let total_time = format_time(total_sec);
        let time_str = format!(" {}/{}", current_time, total_time);
        let bar_width = area.width.saturating_sub(time_str.len() as u16).max(2);

        let percentage = if total_sec == 0 {
            0.0
        } else {
            (current_sec as f64 / total_sec as f64).min(1.0)
        };

        let filled = ((bar_width.saturating_sub(2)) as f64 * percentage) as u16;
        let empty = bar_width.saturating_sub(2).saturating_sub(filled);

        let mut content = String::from("[");
        content.push_str(&"█".repeat(filled as usize));
        content.push_str(&"░".repeat(empty as usize));
        content.push(']');

        let line = Line::from(vec![
            Span::styled(content, Style::default().fg(Color::White)),
            Span::styled(time_str, Style::default().fg(Color::Gray)),
        ]);

        line.render(area, buf);
    }
}

fn format_time(seconds: u32) -> String {
    let mins = seconds / 60;
    let secs = seconds % 60;
    format!("{}:{:02}", mins, secs)
}
