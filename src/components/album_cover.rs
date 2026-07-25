use crate::app::CoverArt;
use ratatui::{prelude::*, style::Color};

pub struct AlbumCover;

impl AlbumCover {
    pub fn render(area: Rect, buf: &mut Buffer, cover: Option<&CoverArt>) {
        if let Some(cover) = cover {
            Self::render_cover_art(area, buf, cover);
        } else {
            Self::render_placeholder(area, buf);
        }
    }

    fn render_placeholder(area: Rect, buf: &mut Buffer) {
        let cover_art = vec![
            "████████████████████████████",
            "████████████████████████████",
            "███████████░░░░░░███████████",
            "█████████░░████░░░░█████████",
            "███████████████░░███████████",
            "█████████████░░█████████████",
            "███████████░░███████████████",
            "███████████░░███████████████",
            "████████████████████████████",
            "████████████░░██████████████",
            "████████████████████████████",
            "████████████████████████████",
        ];

        for (i, line) in cover_art.into_iter().enumerate() {
            if i as u16 >= area.height {
                break;
            }

            let row = Line::from(Span::styled(
                line,
                Style::default().fg(Color::White).bg(Color::Black).bold(),
            ));
            row.render(
                Rect {
                    x: area.x,
                    y: area.y + i as u16,
                    width: area.width,
                    height: 1,
                },
                buf,
            );
        }
    }

    fn render_cover_art(area: Rect, buf: &mut Buffer, cover: &CoverArt) {
        let width = area.width as usize;
        let height = area.height as usize;
        if width == 0 || height == 0 {
            return;
        }

        let x_scale = cover.width as f32 / width as f32;
        let y_scale = cover.height as f32 / height as f32;

        for y in 0..height {
            let mut spans = Vec::with_capacity(width);
            let src_y = ((y as f32 + 0.5) * y_scale).floor() as u32;
            let src_y = src_y.min(cover.height.saturating_sub(1));

            for x in 0..width {
                let src_x = ((x as f32 + 0.5) * x_scale).floor() as u32;
                let src_x = src_x.min(cover.width.saturating_sub(1));
                let index = ((src_y * cover.width + src_x) * 4) as usize;

                let r = cover.rgba[index];
                let g = cover.rgba[index + 1];
                let b = cover.rgba[index + 2];
                let alpha = cover.rgba[index + 3];

                let style = if alpha < 64 {
                    Style::default().bg(Color::Black)
                } else {
                    Style::default().bg(Color::Rgb(r, g, b))
                };

                spans.push(Span::styled(" ", style));
            }

            let row = Line::from(spans);
            row.render(
                Rect {
                    x: area.x,
                    y: area.y + y as u16,
                    width: area.width,
                    height: 1,
                },
                buf,
            );
        }
    }

    pub fn get_width() -> u16 {
        15
    }

    pub fn get_height() -> u16 {
        5
    }
}
