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
    render::{AudioSettings, Camera},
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
    device: Option<Device>,
    silent: bool,
    check: Instant,
    left: bool,
    mail_serial: u64,
    work: Vec<(Node, u8, u8)>,
    battles: Vec<(Node, u8, u8, bool)>,
}
impl Audio {
    pub fn new(root: &Path, silent: bool) -> Self {
        let mut path = config::path();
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
            device: None,
            silent,
            check: Instant::now(),
            left: false,
            mail_serial: 0,
            work: Vec::new(),
            battles: Vec::new(),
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
        self.battles.clear();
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
    pub fn campaign(&mut self, run: &Replay, camera: Camera) {
        // The host consumes the last new post cue once. Never replay a
        // saved letter, or let audio settings affect simulation decisions.
        if let Some(l) = run.logistics() {
            if let Some(cue) = l.mailbox().sound_since(self.mail_serial) {
                self.cue(cue);
            }
            self.mail_serial = l.mailbox().serial();
        }
        let Some(c) = run.campaign() else { return };
        if self.device.is_none() || (self.battles.is_empty() && c.armies().is_empty()) {
            return;
        }
        let visible = |at| {
            let (x, y) = camera.screen(run.world(), run.network(), at);
            c.visible(at) && camera.resolution().contains((x, y))
        };
        let mut cues = Vec::new();
        for &(at, attack, defense, turn) in &self.battles {
            if !visible(at) {
                continue;
            }
            if let Some(b) = c.armies().iter().find(|b| b.target == at) {
                let (a, d, t) = b.exchange();
                if t != turn {
                    cues.push(53);
                }
                if a < attack || d < defense {
                    cues.push(if d == 0 { 54 } else { 55 })
                }
            } else if defense > 0 {
                cues.push(54);
            }
        }
        self.battles.clear();
        for b in c.armies() {
            let (a, d, t) = b.exchange();
            if d != 0 {
                self.battles.push((b.target, a, d, t));
            }
        }
        for id in cues {
            self.cue(id);
        }
    }
}

#[cfg(test)]
mod tests;
