mod app;
mod event;
mod music;
mod tui;
mod ui;
mod components;

use app::App;
use event::{EventHandler, InputEvent};
use music::{AudioPlayer, MusicLibrary};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use tui::Tui;
use ui::Layout;

fn main() -> anyhow::Result<()> {
    // Setup
    let mut tui = Tui::new()?;
    let mut app = App::new_with_songs(Vec::new());
    let mut scanning = true;
    let (scan_tx, scan_rx) = mpsc::channel();

    thread::spawn(move || {
        let playlist = match MusicLibrary::scan() {
            Ok(library) => library.tracks,
            Err(err) => {
                eprintln!("Music scan failed: {err}");
                Vec::new()
            }
        };
        let _ = scan_tx.send(playlist);
    });

    let mut audio_player = match AudioPlayer::new() {
        Ok(player) => Some(player),
        Err(err) => {
            eprintln!("Audio init failed: {err}");
            None
        }
    };

    let event_handler = EventHandler::new();

    // Game loop - ~60 FPS (16ms per frame)
    let frame_duration = Duration::from_millis(16);
    let mut last_frame = Instant::now();
    let mut update_timer = Instant::now();

    loop {
        if scanning {
            if let Ok(playlist) = scan_rx.try_recv() {
                app.playlist = playlist;
                app.selected_song = 0;
                app.current_song_index = 0;
                app.playlist_scroll = 0;
                scanning = false;

                if let Some(song) = app.get_current_song() {
                    if let Some(player) = audio_player.as_mut() {
                        let _ = player.load(song, false);
                    }
                }
            }
        }

        if let Some(event) = event_handler.poll_event()? {
            handle_input(&mut app, event);
            if let Some(player) = audio_player.as_mut() {
                sync_audio_state(&mut app, player)?;
            }
        }

        if app.should_quit {
            break;
        }

        if update_timer.elapsed() >= Duration::from_millis(100) {
            if app.playing {
                app.progress += 100.0; // Simulate progress
                if let Some(song) = app.get_current_song() {
                    if app.progress >= song.duration as f32 * 1000.0 {
                        let previous_index = app.current_song_index;
                        app.next_song();
                        app.progress = 0.0;
                        if let Some(player) = audio_player.as_mut() {
                            if app.current_song_index != previous_index {
                                if let Some(next_song) = app.get_current_song() {
                                    player.load(next_song, true)?;
                                }
                            } else {
                                app.playing = false;
                            }
                        }
                    }
                }
            }
            update_timer = Instant::now();
        }

        tui.draw(|frame| {
            Layout::render(frame, &mut app, scanning);
        })?;

        let elapsed = last_frame.elapsed();
        if elapsed < frame_duration {
            std::thread::sleep(frame_duration - elapsed);
        }
        last_frame = Instant::now();
    }

    Ok(())
}

fn handle_input(app: &mut App, event: InputEvent) {
    match event {
        InputEvent::Quit => app.should_quit = true,

        InputEvent::Up => {
            match app.focused_panel {
                app::FocusedPanel::Playlist => app.navigate_playlist_up(),
                _ => {}
            }
        }

        InputEvent::Down => {
            match app.focused_panel {
                app::FocusedPanel::Playlist => app.navigate_playlist_down(),
                _ => {}
            }
        }

        InputEvent::PlayPause => app.toggle_play(),

        InputEvent::Select => {
            match app.focused_panel {
                app::FocusedPanel::Playlist => app.select_song(),
                _ => {}
            }
        }

        InputEvent::Next => app.next_song(),

        InputEvent::Previous => app.prev_song(),

        InputEvent::Tab => app.cycle_focus(),

        InputEvent::VolumeUp => {
            if app.volume < 100 {
                app.volume = (app.volume + 5).min(100);
            }
        }

        InputEvent::VolumeDown => {
            if app.volume > 0 {
                app.volume = app.volume.saturating_sub(5);
            }
        }

        InputEvent::MouseClick { x, y } => {
            if let Some(area) = app.progress_bar_area {
                if y >= area.y && y < area.y + area.height && x >= area.x && x < area.x + area.width {
                    app.seek_to_mouse_position(x);
                }
            }
        }

        InputEvent::Unknown => {},
        _ => {},
    }
}

fn sync_audio_state(app: &mut App, audio_player: &mut AudioPlayer) -> anyhow::Result<()> {
    audio_player.set_volume(app.volume as f32 / 100.0);

    if let Some(song) = app.get_current_song() {
        let should_load = audio_player
            .current_path()
            .map(|current| current != &song.path)
            .unwrap_or(true);

        if should_load {
            audio_player.load(song, app.playing)?;
        } else if app.playing {
            audio_player.resume();
        } else {
            audio_player.pause();
        }
    } else {
        audio_player.stop();
    }

    Ok(())
}
