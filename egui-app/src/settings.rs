//! What the app remembers between runs: window size and theme. Stored as TOML in the OS config
//! folder (`%APPDATA%` on Windows, `~/.config` on Linux) under `{{project-name}}/settings.toml`.
//! Loaded at start, saved on exit. Plain data without egui, so tests need no window.
//!
//! A missing or broken file means defaults; a broken one is reported on stderr and overwritten on
//! the next save.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Smaller sizes are not a real window (a minimized window reports 0x0).
const MIN_SIZE: f32 = 100.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Inner window size in logical pixels.
    pub width: f32,
    pub height: f32,
    pub theme: Theme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Dark,
    Light,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            width: 800.0,
            height: 600.0,
            theme: Theme::Dark,
        }
    }
}

impl Settings {
    /// Reads the settings file. Never fails: a missing or broken file gives defaults.
    pub fn load(path: &Path) -> Self {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Self::default(),
            Err(error) => {
                eprintln!("could not read {}: {error}, using defaults", path.display());
                return Self::default();
            }
        };
        toml::from_str(&text).unwrap_or_else(|error| {
            eprintln!(
                "broken settings in {}, using defaults: {error}",
                path.display()
            );
            Self::default()
        })
    }

    /// Writes the settings file, creating its folder if needed.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let text = toml::to_string(self).map_err(io::Error::other)?;
        fs::write(path, text)
    }

    /// Remembers a window size; sizes of minimized windows are ignored.
    pub fn set_size(&mut self, width: f32, height: f32) {
        if width >= MIN_SIZE && height >= MIN_SIZE {
            self.width = width;
            self.height = height;
        }
    }
}

/// The settings file in the OS config folder; none if the system has no such folder.
pub fn path() -> Option<PathBuf> {
    dirs::config_dir().map(|folder| folder.join("{{project-name}}").join("settings.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A settings path in a fresh temp folder of its own for each test.
    fn temp_file(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join("{{project-name}}-test").join(name);
        let _ = fs::remove_dir_all(&folder);
        folder.join("settings.toml")
    }

    #[test]
    fn round_trip_through_the_file() {
        let path = temp_file("round-trip");
        let settings = Settings {
            width: 1024.0,
            height: 700.0,
            theme: Theme::Light,
        };
        settings.save(&path).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("theme = \"light\""), "{text}");
        assert_eq!(Settings::load(&path), settings);
    }

    #[test]
    fn missing_file_or_fields_give_defaults() {
        let path = temp_file("missing");
        assert_eq!(Settings::load(&path), Settings::default());

        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "theme = \"light\"\n").unwrap();
        let settings = Settings::load(&path);
        assert_eq!(settings.theme, Theme::Light);
        assert_eq!(settings.width, Settings::default().width);
    }

    #[test]
    fn broken_file_gives_defaults() {
        let path = temp_file("broken");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "width = \"wide\"\n[[").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
    }

    #[test]
    fn tiny_sizes_are_ignored() {
        let mut settings = Settings::default();
        settings.set_size(0.0, 0.0);
        assert_eq!(settings, Settings::default());
        settings.set_size(400.0, 300.0);
        assert_eq!((settings.width, settings.height), (400.0, 300.0));
    }
}
