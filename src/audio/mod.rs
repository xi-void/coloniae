//! Host-only playback. An unavailable device or instrument bank is never
//! an error in a replay, save or simulation command.
mod backend;
mod clock;
mod config;
#[allow(unsafe_code)]
mod fluid;
mod mixer;
mod opl;
#[allow(unsafe_code)]
mod output;
mod xmi;
use config::Config;
use mixer::Mixer;
use output::Device;
use settlers2_rs::{
    assets::{Language, VisualProfile},
    render::AudioSettings,
    sim::replay::Replay,
    world::Node,
};
use std::{
    fs::File,
    io::{self, Read},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
const RATE: u32 = 48000;

fn read(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    if !path.is_file() {
        return Err(io::Error::other(format!("Missing file {}", path.display())));
    }
    let f = File::open(path)?;
    if !f.metadata()?.is_file() {
        return Err(io::Error::other("expected regular file"));
    }
    f.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::Error::other("audio or config file exceeds limit"));
    }
    Ok(bytes)
}
pub(super) struct Audio {
    root: PathBuf,
    path: Option<PathBuf>,
    config: Config,
    profile: VisualProfile,
    device: Option<Device>,
    silent: bool,
    check: Instant,
    left: bool,
    mail_serial: u64,
    work: Vec<(Node, u8, u8)>,
}
impl Audio {
    pub fn new(root: &Path, silent: bool) -> Self {
        Self::with_config(root, silent, config::path())
    }
    fn with_config(root: &Path, silent: bool, mut path: Option<PathBuf>) -> Self {
        let config = match path.as_ref().map(|f| Config::load(f)).transpose() {
            Ok(c) => c.unwrap_or_default(),
            Err(e) => {
                eprintln!(
                    "Cannot load {} ({e}). Using defaults for this run, preserving the file.",
                    path.take().unwrap().display()
                );
                Config::default()
            }
        };
        let mut host = Self {
            root: root.into(),
            path,
            config,
            profile: VisualProfile::Gold,
            device: None,
            silent,
            check: Instant::now(),
            left: false,
            mail_serial: 0,
            work: Vec::new(),
        };
        host.poll();
        host
    }
    pub fn controls(&self) -> AudioSettings {
        self.config.audio.controls()
    }
    pub fn display(&self) -> crate::display::Preferences {
        self.config.display
    }
    pub fn follow_profile(&mut self, profile: VisualProfile) {
        self.profile = profile;
    }
    pub fn language_for(&self, profile: VisualProfile) -> Language {
        self.config
            .display
            .language
            .unwrap_or_else(|| match profile {
                VisualProfile::Gold => Language::installed(&self.root),
                VisualProfile::Cozy => Language::En,
            })
    }
    pub fn language(&self) -> Language {
        self.language_for(self.profile)
    }
    pub fn set_language(&mut self, language: Language) {
        self.config.display.language = Some(language);
        self.save();
    }
    pub fn set_camera_zoom(&mut self, zoom: settlers2_rs::render::Zoom) {
        if self.config.display.camera_zoom != zoom {
            self.config.display.camera_zoom = zoom;
            self.save();
        }
    }
    pub fn set_ui_scale(&mut self, scale: settlers2_rs::render::UiScale) {
        // An unset language follows the installation used at next startup.
        self.config.display.ui_scale = scale;
        self.save();
    }
    pub fn set_fullscreen(&mut self, on: bool) {
        self.config.display.fullscreen = on;
        self.save();
    }
    pub fn set_size(&mut self, n: usize) {
        if self.config.display.resolution != n {
            self.config.display.resolution = n;
            self.save();
        }
    }
    fn save(&self) {
        if let Some(path) = &self.path {
            if let Err(e) = self.config.write(path, &self.root) {
                eprintln!("Cannot save {} ({e})", path.display());
            }
        }
    }
    pub fn update(&mut self, controls: AudioSettings, restart: bool) {
        let changed = controls != self.controls();
        if changed || restart {
            if let Some(d) = &mut self.device {
                d.configure(controls, restart);
            }
            if changed {
                self.config.audio.apply(controls);
                self.save();
            }
        }
    }
    pub fn reload(&mut self) {
        let Some(file) = config::path() else { return };
        match Config::load(&file) {
            Ok(settings) => {
                self.config.audio = settings.audio;
                self.path = Some(file);
                if let Some(device) = &mut self.device {
                    let replacement = Mixer::load(&self.root, &self.config.audio);
                    device.replace(replacement);
                }
            }
            Err(e) => eprintln!("Cannot reload audio settings ({e})"),
        }
    }
    pub fn poll(&mut self) {
        if self.silent || Instant::now() < self.check {
            return;
        }
        self.check = Instant::now() + Duration::from_secs(5);
        if self.device.as_ref().is_some_and(Device::live) {
            return;
        }
        self.device = None;
        match Device::open(|| Mixer::load(&self.root, &self.config.audio)) {
            Ok(d) => self.device = Some(d),
            Err(e) => eprintln!("Audio output unavailable ({e}). Retrying in five seconds."),
        }
    }
    pub fn cue(&mut self, id: u8) {
        if let Some(d) = &mut self.device {
            d.cue(id);
        }
    }
    pub fn pointer(&mut self, left: bool) {
        self.poll();
        if left && !self.left {
            self.cue(61)
        }
        self.left = left;
    }
    pub fn reset(&mut self, r: &Replay, restart: bool) {
        self.work.clear();
        self.mail_serial = r.logistics().map_or(0, |l| l.mailbox().serial());
        self.update(self.controls(), restart);
    }
    pub fn poses(&mut self, active: &[(Node, u8, u8)], paused: bool) {
        if let Some(device) = &mut self.device {
            if !paused && !active.is_empty() {
                for cue in active {
                    if !self.work.contains(cue) {
                        device.cue(cue.1)
                    }
                }
            }
            self.work.clear();
            self.work.extend_from_slice(active);
        }
    }
    pub fn campaign(&mut self, run: &Replay) {
        // The host consumes the last new post cue once. Never replay a
        // saved letter, or let audio settings affect simulation decisions.
        if let Some(l) = run.logistics() {
            if let Some(cue) = l.mailbox().sound_since(self.mail_serial) {
                self.cue(cue);
            }
            self.mail_serial = l.mailbox().serial();
        }
        // Fight cues now come from the visible ROM_ANIM frames via poses().
    }
}

#[cfg(test)]
mod tests;
