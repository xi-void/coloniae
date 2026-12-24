//! Host preferences never enter a save or the simulation.
use super::{read, AudioSettings};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize, Default, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub(super) struct Config {
    pub audio: Preferences,
    pub display: Display,
}
#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub(super) struct Display {
    pub resolution: usize,
}
impl Default for Display {
    fn default() -> Self {
        Self { resolution: 2 }
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub(super) struct Preferences {
    pub music_enabled: bool,
    pub effects_enabled: bool,
    pub music_volume: u8,
    pub effects_volume: u8,
    pub midi_backend: String,
    pub soundfont: PathBuf,
    pub gain: f64,
    pub reverb: bool,
    pub chorus: bool,
    pub track: u8,
    pub music_file: PathBuf,
    pub sequence: u16,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            music_enabled: true,
            effects_enabled: true,
            music_volume: 127,
            effects_volume: 127,
            midi_backend: "opl2".into(),
            soundfont: PathBuf::new(),
            gain: 0.35,
            reverb: true,
            chorus: true,
            track: 1,
            music_file: PathBuf::new(),
            sequence: 0,
        }
    }
}
impl Preferences {
    pub fn controls(&self) -> AudioSettings {
        AudioSettings {
            track: if self.music_enabled { self.track } else { 0 },
            effects: self.effects_enabled,
            music_volume: self.music_volume,
            fx_volume: self.effects_volume,
        }
    }
    pub fn apply(&mut self, a: AudioSettings) {
        self.music_enabled = a.track != 0;
        if self.music_enabled {
            self.track = a.track;
        }
        self.effects_enabled = a.effects;
        self.effects_volume = a.fx_volume;
        self.music_volume = a.music_volume;
    }
}
pub(super) fn path() -> Option<PathBuf> {
    let absolute = |key| {
        env::var_os(key)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    absolute("XDG_CONFIG_HOME")
        .or_else(|| absolute("HOME").map(|h| h.join(".config")))
        .map(|dir| dir.join("settlers2-rs/config.toml"))
}
impl Config {
    pub fn load(file: &Path) -> io::Result<Self> {
        let meta = match fs::symlink_metadata(file) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            result => result?,
        };
        if !meta.is_file() {
            return Err(io::Error::other("expected regular config.toml"));
        }
        let bytes = read(file, 65536)?;
        let config: Self = toml::from_str(std::str::from_utf8(&bytes).map_err(io::Error::other)?)
            .map_err(io::Error::other)?;
        let a = &config.audio;
        if a.music_volume > 127 || a.effects_volume > 127 {
            return Err(io::Error::other("volumes must be 0..127"));
        }
        if !(0.0..=10.0).contains(&a.gain) {
            return Err(io::Error::other("gain must be 0..10"));
        }
        if !(1..=14).contains(&a.track) {
            return Err(io::Error::other("track must be 1..14"));
        }
        if config.display.resolution > 2 {
            return Err(io::Error::other("resolution must be 0, 1 or 2"));
        }
        Ok(config)
    }
    pub fn write(&self, file: &Path, installation: &Path) -> io::Result<()> {
        let dir =
            settlers2_rs::sim::replay::save::state_directory(file.parent().unwrap(), installation)?;
        let text = toml::to_string(self).map_err(io::Error::other)?;
        let tmp = dir.join(format!(".config-{}.tmp", std::process::id()));
        let mut f = fs::OpenOptions::new()
            .mode(0o600)
            .create_new(true)
            .write(true)
            .open(&tmp)?;
        let result = f
            .write_all(text.as_bytes())
            .and_then(|_| f.sync_all())
            .and_then(|_| fs::rename(&tmp, dir.join("config.toml")));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result?;
        fs::File::open(dir)?.sync_all()
    }
}
