use crate::app::{CoverArt, SongInfo};
use anyhow::{Context, Result};
use directories::UserDirs;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::picture::{Picture, PictureType};
use lofty::tag::Accessor;
use rodio::{play, DeviceSinkBuilder, MixerDeviceSink, Player};
use std::collections::HashSet;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub struct MusicLibrary {
    pub tracks: Vec<SongInfo>,
}

impl MusicLibrary {
    pub fn scan() -> Result<Self> {
        let mut scanned_paths = HashSet::new();
        let mut tracks = Vec::new();

        for root in Self::default_search_paths() {
            if let Ok(path) = root {
                Self::scan_directory(&path, &mut scanned_paths, &mut tracks)?;
            }
        }

        tracks.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
        Ok(Self { tracks })
    }

    fn default_search_paths() -> Vec<Result<PathBuf>> {
        if let Some(user_dirs) = UserDirs::new() {
            let music = user_dirs.home_dir().to_path_buf().join("Music");
            return vec![Ok(music)];
        }
        Vec::new()
    }

    fn scan_directory(
        path: &Path,
        scanned_paths: &mut HashSet<PathBuf>,
        tracks: &mut Vec<SongInfo>,
    ) -> Result<()> {
        if !path.exists() {
            return Ok(());
        }

        let walker = WalkDir::new(path).max_depth(6).into_iter();
        for entry in walker.filter_map(Result::ok) {
            let path = entry.path();
            if entry.file_type().is_dir() {
                if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                    if name.starts_with('.') {
                        continue;
                    }
                }
                continue;
            }

            if let Some(extension) = path.extension().and_then(|s| s.to_str()) {
                if !Self::is_audio_extension(extension) {
                    continue;
                }
            } else {
                continue;
            }

            let canonical = path
                .canonicalize()
                .with_context(|| format!("Failed to normalize path {}", path.display()))?;
            if !scanned_paths.insert(canonical.clone()) {
                continue;
            }

            if let Ok(song) = Self::parse_track(&canonical) {
                tracks.push(song);
            }
        }

        Ok(())
    }

    fn is_audio_extension(ext: &str) -> bool {
        matches!(
            ext.to_lowercase().as_str(),
            "mp3" | "flac" | "wav" | "ogg" | "m4a" | "aac" | "opus" | "aiff" | "alac" | "wavpack" | "mp4" | "webm"
        )
    }

    fn parse_track(path: &Path) -> Result<SongInfo> {
        let tagged_file = Probe::open(path)
            .with_context(|| format!("Unable to open audio file {}", path.display()))?
            .read()
            .with_context(|| format!("Unable to read audio metadata {}", path.display()))?;

        let properties = tagged_file.properties();
        let duration = properties.duration().as_secs() as u32;

        let tag = tagged_file
            .primary_tag()
            .or_else(|| tagged_file.first_tag());

        let title = tag
            .and_then(|tag| tag.title())
            .map(|value| value.to_string())
            .unwrap_or_else(|| {
                path.file_stem()
                    .and_then(|stem| stem.to_str())
                    .unwrap_or("Unknown Track")
                    .to_string()
            });

        let artist = tag
            .and_then(|tag| tag.artist())
            .map(|value| value.to_string())
            .unwrap_or_else(|| "Unknown Artist".to_string());

        let album = tag
            .and_then(|tag| tag.album())
            .map(|value| value.to_string())
            .unwrap_or_else(|| "Unknown Album".to_string());

        let cover = tag
            .and_then(|tag| {
                tag.pictures()
                    .iter()
                    .find(|picture| picture.pic_type() == PictureType::CoverFront)
                    .or_else(|| tag.pictures().first())
                    .cloned()
            })
            .and_then(|picture| CoverArt::from_picture(&picture));

        Ok(SongInfo {
            title,
            artist,
            album,
            duration,
            path: path.to_path_buf(),
            cover,
        })
    }

}

pub struct AudioPlayer {
    sink: MixerDeviceSink,
    player: Option<Player>,
    current_path: Option<PathBuf>,
    paused: bool,
    volume: f32,
}

impl AudioPlayer {
    pub fn new() -> Result<Self> {
        let sink = DeviceSinkBuilder::open_default_sink()?;
        Ok(Self {
            sink,
            player: None,
            current_path: None,
            paused: false,
            volume: 0.75,
        })
    }

    pub fn load(&mut self, song: &SongInfo, play_immediately: bool) -> Result<()> {
        let file = File::open(&song.path)
            .with_context(|| format!("Unable to open audio file {}", song.path.display()))?;
        let reader = BufReader::new(file);
        let player = play(self.sink.mixer(), reader)?;
        player.set_volume(self.volume);

        if play_immediately {
            player.play();
            self.paused = false;
        } else {
            player.pause();
            self.paused = true;
        }

        self.player = Some(player);
        self.current_path = Some(song.path.clone());
        Ok(())
    }

    pub fn toggle_pause(&mut self) {
        if let Some(player) = &self.player {
            if player.is_paused() {
                player.play();
                self.paused = false;
            } else {
                player.pause();
                self.paused = true;
            }
        }
    }

    pub fn pause(&mut self) {
        if let Some(player) = &self.player {
            player.pause();
            self.paused = true;
        }
    }

    pub fn resume(&mut self) {
        if let Some(player) = &self.player {
            player.play();
            self.paused = false;
        }
    }

    pub fn stop(&mut self) {
        if let Some(player) = self.player.take() {
            player.stop();
        }
        self.current_path = None;
        self.paused = false;
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if let Some(player) = &self.player {
            player.set_volume(self.volume);
        }
    }

    pub fn is_paused(&self) -> bool {
        self.player.as_ref().map(|player| player.is_paused()).unwrap_or(true)
    }

    pub fn is_finished(&self) -> bool {
        self.player.as_ref().map(|player| player.empty()).unwrap_or(true)
    }

    pub fn current_path(&self) -> Option<&PathBuf> {
        self.current_path.as_ref()
    }
}

impl CoverArt {
    pub fn from_picture(picture: &Picture) -> Option<Self> {
        let image = image::load_from_memory(picture.data().as_ref()).ok()?;
        let rgba = image.to_rgba8();
        Some(Self {
            width: rgba.width(),
            height: rgba.height(),
            rgba: rgba.into_vec(),
        })
    }
}
