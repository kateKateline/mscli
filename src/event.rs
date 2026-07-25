use crossterm::event::{self, Event, KeyCode, KeyEvent, MouseButton, MouseEventKind};
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum InputEvent {
    // Navigation
    Up,
    Down,
    Left,
    Right,
    
    // Actions
    Play,
    Pause,
    PlayPause,
    Next,
    Previous,
    Select,
    
    // UI Control
    Tab,
    Quit,
    VolumeUp,
    VolumeDown,
    MouseClick { x: u16, y: u16 },
    Unknown,
}

pub struct EventHandler;

impl EventHandler {
    pub fn new() -> Self {
        Self
    }

    pub fn poll_event(&self) -> anyhow::Result<Option<InputEvent>> {
        if event::poll(Duration::from_millis(100))? {
            match event::read()? {
                Event::Key(key) => return Ok(Some(self.parse_key_event(key))),
                Event::Mouse(mouse) => {
                    if matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left) | MouseEventKind::Up(MouseButton::Left)) {
                        return Ok(Some(InputEvent::MouseClick {
                            x: mouse.column,
                            y: mouse.row,
                        }));
                    }
                }
                _ => {}
            }
        }
        Ok(None)
    }

    fn parse_key_event(&self, key: KeyEvent) -> InputEvent {
        match key.code {
            // Navigation
            KeyCode::Up => InputEvent::Up,
            KeyCode::Down => InputEvent::Down,
            KeyCode::Left => InputEvent::Left,
            KeyCode::Right => InputEvent::Right,

            // Actions
            KeyCode::Char('n') => InputEvent::Next,
            KeyCode::Char('p') => InputEvent::Previous,
            KeyCode::Char(' ') => InputEvent::PlayPause,
            KeyCode::Enter => InputEvent::Select,

            // UI Control
            KeyCode::Tab => InputEvent::Tab,
            KeyCode::Char('q') => InputEvent::Quit,
            KeyCode::Char('=') | KeyCode::Char('+') => InputEvent::VolumeUp,
            KeyCode::Char('-') => InputEvent::VolumeDown,

            // Mouse or other
            _ => InputEvent::Unknown,
        }
    }
}
