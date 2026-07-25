use ratatui::{layout::Layout as RatatuiLayout, prelude::*, widgets::*};
use crate::app::App;
use super::{footer::Footer, player::Player, playlist::Playlist, status::Status};

pub struct Layout;

impl Layout {
    pub fn render(frame: &mut Frame, app: &mut App, scanning: bool) {
        let size = frame.area();

        frame.render_widget(
            Block::default().style(Style::default().fg(Color::White).bg(Color::Black)),
            size,
        );

        let columns = RatatuiLayout::horizontal([
            Constraint::Length(60),
            Constraint::Min(44),
        ])
        .split(size);

        let content = RatatuiLayout::vertical([
            Constraint::Min(12),
            Constraint::Length(5),
            Constraint::Length(3),
        ])
        .split(columns[1]);

        Playlist::render(frame, app, columns[0], scanning);
        Player::render(frame, app, content[0]);
        Status::render(frame, app, content[1]);
        Footer::render(frame, app, content[2]);
    }
}
