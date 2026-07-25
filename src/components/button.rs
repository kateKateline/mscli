use ratatui::{
    prelude::*,
};

pub struct Button {
    pub label: String,
    pub focused: bool,
}

impl Button {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            focused: false,
        }
    }

    pub fn render(&self, area: Rect, buf: &mut Buffer) {
        let button_width = (self.label.len() + 4).min(area.width as usize) as u16;
        let button_area = Rect {
            x: area.x,
            y: area.y,
            width: button_width,
            height: 1,
        };

        let style = if self.focused {
            Style::default()
                .fg(Color::Black)
                .bg(Color::White)
                .bold()
        } else {
            Style::default()
                .fg(Color::Gray)
                .bg(Color::Black)
        };

        let text = format!("[ {} ]", self.label);
        let line = Line::from(vec![Span::styled(text, style)]);
        line.render(button_area, buf);
    }

    pub fn width(&self) -> u16 {
        (self.label.len() + 4) as u16
    }
}
