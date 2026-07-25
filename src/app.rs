use ratatui::prelude::Rect;
use std::path::PathBuf;

/// App State - Semua UI membaca dari sini
#[derive(Clone)]
pub struct App {
    pub playing: bool,
    pub volume: u8,
    pub progress: f32,
    pub selected_song: usize,
    pub current_song_index: usize,
    pub playlist_scroll: usize,
    pub playlist: Vec<SongInfo>,
    pub focused_panel: FocusedPanel,
    pub should_quit: bool,
    pub progress_bar_area: Option<Rect>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FocusedPanel {
    Player,
    Playlist,
    Controls,
}

#[derive(Clone)]
pub struct CoverArt {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone)]
pub struct SongInfo {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: u32, // dalam detik
    pub path: PathBuf,
    pub cover: Option<CoverArt>,
}

impl App {
    pub fn new_with_songs(playlist: Vec<SongInfo>) -> Self {
        Self {
            playing: false,
            volume: 75,
            progress: 0.0,
            selected_song: 0,
            current_song_index: 0,
            playlist_scroll: 0,
            playlist,
            focused_panel: FocusedPanel::Player,
            should_quit: false,
            progress_bar_area: None,
        }
    }

    pub fn next_song(&mut self) {
        if self.current_song_index < self.playlist.len().saturating_sub(1) {
            self.current_song_index += 1;
            self.selected_song = self.current_song_index;
            self.progress = 0.0;
        }
    }

    pub fn prev_song(&mut self) {
        if self.current_song_index > 0 {
            self.current_song_index -= 1;
            self.selected_song = self.current_song_index;
            self.progress = 0.0;
        }
    }

    pub fn toggle_play(&mut self) {
        self.playing = !self.playing;
    }

    pub fn navigate_playlist_down(&mut self) {
        if self.selected_song < self.playlist.len().saturating_sub(1) {
            self.selected_song += 1;
        }
    }

    pub fn navigate_playlist_up(&mut self) {
        if self.selected_song > 0 {
            self.selected_song -= 1;
        }
    }

    pub fn select_song(&mut self) {
        self.current_song_index = self.selected_song;
        self.progress = 0.0;
        self.playing = true;
    }

    pub fn ensure_selected_visible(&mut self, visible_rows: usize) {
        if visible_rows == 0 {
            self.playlist_scroll = 0;
            return;
        }

        if self.selected_song < self.playlist_scroll {
            self.playlist_scroll = self.selected_song;
        } else if self.selected_song >= self.playlist_scroll + visible_rows {
            self.playlist_scroll = self.selected_song + 1 - visible_rows;
        }

        let max_scroll = self.playlist.len().saturating_sub(visible_rows);
        if self.playlist_scroll > max_scroll {
            self.playlist_scroll = max_scroll;
        }
    }

    pub fn cycle_focus(&mut self) {
        self.focused_panel = match self.focused_panel {
            FocusedPanel::Player => FocusedPanel::Playlist,
            FocusedPanel::Playlist => FocusedPanel::Controls,
            FocusedPanel::Controls => FocusedPanel::Player,
        };
    }

    pub fn get_current_song(&self) -> Option<&SongInfo> {
        self.playlist.get(self.current_song_index)
    }

    pub fn get_current_cover(&self) -> Option<&CoverArt> {
        self.get_current_song().and_then(|song| song.cover.as_ref())
    }

    pub fn get_progress_percentage(&self) -> f32 {
        if let Some(song) = self.get_current_song() {
            if song.duration == 0 {
                return 0.0;
            }
            (self.progress / song.duration as f32).min(1.0)
        } else {
            0.0
        }
    }

    pub fn set_progress_bar_area(&mut self, area: Rect) {
        self.progress_bar_area = Some(area);
    }

    pub fn seek_progress(&mut self, progress: f32) {
        self.progress = progress;
    }

    pub fn seek_to_mouse_position(&mut self, x: u16) {
        let Some(area) = self.progress_bar_area else {
            return;
        };

        let relative_x = x.saturating_sub(area.x);
        let ratio = if area.width == 0 {
            0.0
        } else {
            (relative_x as f32 / area.width as f32).clamp(0.0, 1.0)
        };

        if let Some(song) = self.get_current_song() {
            self.progress = (ratio * song.duration as f32 * 1000.0).round();
        }
    }
}