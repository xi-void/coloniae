//! Host controls share the existing window stack, capture and hit testing.
//! None of these actions is a simulation command.
use super::settings::{Desktop, Pane, Part, View, Window};
use super::{FileMode, Interface, InterfaceArt, Rect};
use minifb::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioSettings {
    /// 0 is stopped. Gold numbers the fourteen sequences starting at 1.
    pub track: u8,
    pub effects: bool,
    pub music_volume: u8,
    pub fx_volume: u8,
}
impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            track: 1,
            effects: true,
            music_volume: 127,
            fx_volume: 127,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostRequest {
    Files(FileMode),
    Leave,
    RestartMusic,
    Language,
    Scale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Control {
    Open(View),
    Files(FileMode),
    Music,
    Language,
    Scale,
    Effects,
    Volume { music: bool, up: bool },
    Track(u8),
    Scroll(i32),
    Confirm,
    Cancel,
}
use Control::*;

impl Window {
    pub(super) fn option_buttons(&self, add: &mut impl FnMut(Part, Rect, u8, usize)) -> bool {
        let mut button =
            |control, x, y, w, h, icon| add(Part::Control(control), self.rect(x, y, w, h), icon, 0);
        match self.view {
            View::Options => {
                button(Language, 124, 57, 103, 23, 0);
                button(Scale, 145, 82, 82, 23, 0);
                for (y, icon, control) in [
                    (108, 61, Open(View::Document(0))),
                    (148, 61, Open(View::Document(1))),
                    (192, 30, Files(FileMode::Load)),
                    (232, 29, Files(FileMode::Save)),
                ] {
                    button(control, 17, y, 36, 36, icon);
                }
                button(Effects, 17, 280, 36, 40, 96);
                button(Music, 58, 280, 36, 40, 98);
                button(Open(View::Midi), 99, 280, 128, 20, 0);
                button(Open(View::Cd), 99, 300, 128, 20, 0);
                for (y, music) in [(330, true), (352, false)] {
                    for (up, x, icon) in [(false, 137, 20), (true, 207, 21)] {
                        button(Volume { music, up }, x, y, 20, 20, icon);
                    }
                }
                button(Open(View::Quit), 39, 385, 168, 24, 0);
            }
            View::Midi => {
                for i in 0..14 {
                    button(
                        Track(i as u8 + 1),
                        11 + 40 * (i % 5),
                        21 + 30 * (i / 5),
                        40,
                        30,
                        0,
                    );
                }
                button(Track(0), 31, 117, 160, 20, 0);
            }
            View::Document(_) => {
                for (y, delta, icon) in [(24, -12, 15), (56, -2, 15), (88, 2, 16), (120, 12, 16)] {
                    button(Scroll(delta), 396, y, 30, 30, icon);
                }
            }
            View::Quit => {
                button(Confirm, 16, 24, 70, 56, 14);
                button(Cancel, 88, 24, 70, 56, 22);
                button(Files(FileMode::Save), 160, 24, 64, 56, 29);
            }
            View::Cd => {}
            _ => return false,
        }
        true
    }
}
pub(super) const ROWS: usize = 32;
impl Desktop {
    pub(super) fn option(&mut self, control: Control, art: &InterfaceArt) {
        match control {
            Open(view) => {
                if !matches!(view, View::Midi | View::Cd) {
                    self.dismiss();
                }
                self.toggle(view, art);
            }
            Files(mode) => {
                self.dismiss();
                self.request = Some(HostRequest::Files(mode));
            }
            Confirm => {
                self.request = Some(HostRequest::Leave);
            }
            Cancel => {
                self.dismiss();
            }
            Language => self.request = Some(HostRequest::Language),
            Scale => self.request = Some(HostRequest::Scale),
            Music => self.audio.track = u8::from(self.audio.track == 0),
            Effects => self.audio.effects = !self.audio.effects,
            Volume { music, up } => {
                let v = if music {
                    &mut self.audio.music_volume
                } else {
                    &mut self.audio.fx_volume
                };
                *v = if up {
                    v.saturating_add(8).min(127)
                } else {
                    v.saturating_sub(8)
                };
            }
            Track(n) => {
                if self.audio.track == n && n != 0 {
                    self.request = Some(HostRequest::RestartMusic);
                }
                self.audio.track = n;
            }
            Scroll(delta) => {
                if let Some(Pane::Settings(win)) = self.stack.last_mut() {
                    if let View::Document(index) = win.view {
                        let max = art.documents[index].len().saturating_sub(ROWS);
                        win.page = win.page.saturating_add_signed(delta as isize).min(max);
                    }
                }
            }
        }
    }
}

impl Interface {
    pub fn audio(&self) -> AudioSettings {
        self.desktop.audio
    }
    pub fn set_audio(&mut self, settings: AudioSettings) {
        self.desktop.audio = settings;
    }
    pub fn host_request(&mut self) -> Option<HostRequest> {
        self.desktop.request.take()
    }
    pub fn take_roll(&mut self) -> bool {
        std::mem::take(&mut self.desktop.rolled)
    }
    pub fn document_open(&self) -> bool {
        self.desktop
            .front()
            .is_some_and(|w| matches!(w.view, View::Document(_)) && !w.folded)
    }
    pub fn confirm_quit(&mut self) {
        self.desktop.toggle(View::Quit, &self.art);
    }
    pub fn option_key(&mut self, key: Key) -> bool {
        if self.document_open() {
            let delta = match key {
                Key::Up => -1,
                Key::Down => 1,
                Key::PageUp => -10,
                Key::PageDown => 10,
                _ => 0,
            };
            if delta != 0 {
                self.desktop.option(Scroll(delta), &self.art);
                return true;
            }
        }
        if matches!(key, Key::Enter | Key::NumPadEnter)
            && self
                .desktop
                .front()
                .is_some_and(|w| w.view == View::Quit && !w.folded)
        {
            self.desktop.request = Some(HostRequest::Leave);
            return true;
        }
        let view = match key {
            Key::F8 => View::Document(0),
            Key::F9 => View::Document(1),
            Key::F10 => View::Cd,
            Key::F11 => View::Midi,
            Key::F12 => View::Options,
            _ => return false,
        };
        self.desktop.toggle(view, &self.art);
        true
    }
}
