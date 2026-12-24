//! X11 presentation. Keep one resizable client across the launcher and
//! gameplay so that the WM retains placement and maximization on Alt+Enter.
mod viewport;
mod wm;
use super::{KeyEvents, Press};
use minifb::{MouseButton, MouseMode, Window, WindowOptions};
use serde::{Deserialize, Serialize};
use settlers2_rs::render::Resolution;
use std::{cell::RefCell, rc::Rc};
pub use viewport::Viewport;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Default, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Scaling {
    #[default]
    Sharp,
    Integer,
    Stretch,
}
impl std::str::FromStr for Scaling {
    type Err = &'static str;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "sharp" => Ok(Self::Sharp),
            "integer" => Ok(Self::Integer),
            "stretch" => Ok(Self::Stretch),
            _ => Err("expected sharp, integer or stretch"),
        }
    }
}

pub fn mode(s: &str) -> std::result::Result<usize, &'static str> {
    Resolution::ALL
        .iter()
        .position(|m| {
            let (w, h) = m.size();
            s == format!("{w}x{h}")
        })
        .ok_or("expected 640x480, 800x600, 1024x768, 854x480, 960x540 or 1280x720")
}
fn read_mode<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<usize, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Value {
        Legacy(usize),
        Name(String),
    }
    match Value::deserialize(d)? {
        Value::Legacy(i) if i < 3 => Ok(i),
        Value::Legacy(_) => Err(serde::de::Error::custom(
            "legacy resolution must be 0, 1 or 2",
        )),
        Value::Name(s) => mode(&s).map_err(serde::de::Error::custom),
    }
}
fn write_mode<S: serde::Serializer>(i: &usize, s: S) -> std::result::Result<S::Ok, S::Error> {
    let (w, h) = Resolution::ALL[*i].size();
    s.serialize_str(&format!("{w}x{h}"))
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Copy)]
#[serde(default, deny_unknown_fields)]
pub struct Preferences {
    #[serde(deserialize_with = "read_mode", serialize_with = "write_mode")]
    pub resolution: usize,
    pub fullscreen: bool,
    pub scaling: Scaling,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            resolution: 2,
            fullscreen: false,
            scaling: Scaling::Sharp,
        }
    }
}

#[derive(Default)]
pub struct Options {
    pub fullscreen: Option<bool>,
    pub resolution: Option<usize>,
    pub scaling: Option<Scaling>,
}

pub struct Video {
    pub mode: usize,
    settings: Preferences,
    overrides: Options,
    screen: Option<Screen>,
}
impl Video {
    pub fn new(settings: Preferences, overrides: Options) -> Self {
        Self {
            mode: overrides.resolution.unwrap_or(settings.resolution),
            settings,
            overrides,
            screen: None,
        }
    }
    pub fn open(&mut self, title: &str, logical: Resolution, cursor: bool) -> Result<&mut Screen> {
        if self.screen.is_none() {
            let (w, h) = logical.size();
            let mut window = Window::new(
                title,
                w,
                h,
                WindowOptions {
                    resize: true,
                    scale_mode: minifb::ScaleMode::UpperLeft,
                    ..Default::default()
                },
            )?;
            let events = KeyEvents::default();
            let presses = Rc::clone(&events.presses);
            window.set_input_callback(Box::new(events));
            window.set_target_fps(60);
            let mut wm = wm::Manager::new(&window)?;
            if self
                .overrides
                .fullscreen
                .unwrap_or(self.settings.fullscreen)
            {
                wm.toggle()?;
            }
            self.screen = Some(Screen {
                window,
                presses,
                logical,
                wm,
                presenter: Default::default(),
                buttons: Default::default(),
                scaling: self.overrides.scaling.unwrap_or(self.settings.scaling),
                persist_fullscreen: self.overrides.fullscreen.is_none(),
            });
        }
        let screen = self.screen.as_mut().unwrap();
        if screen.logical != logical {
            // Keep a user-resized or maximized window at its current size.
            if !screen.wm.fullscreen && screen.window.get_size() == screen.logical.size() {
                screen.wm.resize(logical.size())?;
            }
            screen.logical = logical;
        }
        screen.window.set_title(title);
        screen.window.set_cursor_visibility(cursor);
        screen.presses.borrow_mut().clear();
        Ok(screen)
    }
}
// A press that began in a bar must stay inert even if the pointer
// crosses into the image before the button is released.
#[derive(Default)]
struct Button {
    held: bool,
    accepted: bool,
}
impl Button {
    fn sample(&mut self, down: bool, inside: bool) -> bool {
        if down && !self.held {
            self.accepted = inside;
        }
        self.held = down;
        down && self.accepted
    }
}
pub struct Screen {
    pub window: Window,
    presses: Rc<RefCell<Vec<Press>>>,
    logical: Resolution,
    scaling: Scaling,
    presenter: viewport::Presenter,
    buttons: [Button; 2],
    wm: wm::Manager,
    persist_fullscreen: bool,
}
impl Screen {
    pub fn take_presses(&self) -> Vec<Press> {
        std::mem::take(&mut *self.presses.borrow_mut())
    }
    pub fn toggle(&mut self, audio: &mut super::Audio) -> Result<()> {
        self.wm.toggle()?;
        if self.persist_fullscreen {
            audio.set_fullscreen(self.wm.fullscreen)
        }
        Ok(())
    }
    pub fn viewport(&self) -> Viewport {
        Viewport::new(self.logical, self.window.get_size(), self.scaling)
    }
    pub fn mouse(&self) -> Option<(i32, i32)> {
        let (x, y) = self.window.get_mouse_pos(MouseMode::Discard)?;
        self.viewport().logical((x as i32, y as i32))
    }
    pub fn buttons(&mut self, inside: bool) -> (bool, bool) {
        (
            self.buttons[0].sample(self.window.get_mouse_down(MouseButton::Left), inside),
            self.buttons[1].sample(self.window.get_mouse_down(MouseButton::Right), inside),
        )
    }
    pub fn present(&mut self, frame: &[u32]) -> minifb::Result<()> {
        let view = self.viewport();
        let pixels = self.presenter.scale(view, frame);
        self.window
            .update_with_buffer(pixels, view.window.0, view.window.1)
    }
}

#[test]
fn display_config_accepts_legacy_modes_and_rejects_bad_settings() {
    for old in 0..3 {
        let prefs: Preferences = toml::from_str(&format!("resolution = {old}")).unwrap();
        assert_eq!(prefs.resolution, old);
        assert_eq!(prefs.scaling, Scaling::Sharp);
        assert!(!prefs.fullscreen);
    }
    for i in 0..Resolution::ALL.len() {
        let prefs = Preferences {
            resolution: i,
            fullscreen: true,
            scaling: Scaling::Integer,
        };
        let text = toml::to_string(&prefs).unwrap();
        assert_eq!(toml::from_str::<Preferences>(&text).unwrap(), prefs);
    }
    for bad in [
        "resolution = 3",
        "resolution = '640x360'",
        "scaling = 'bilinear'",
    ] {
        assert!(toml::from_str::<Preferences>(bad).is_err());
    }
}

#[test]
fn alt_enter_is_a_single_host_event_and_does_not_confirm_dialogs() {
    use super::{InputCallback, Key};
    let mut events = KeyEvents::default();
    for key in [Key::LeftAlt, Key::Enter, Key::Enter] {
        events.set_key_state(key, true);
    }
    assert_eq!(
        *events.presses.borrow(),
        [Press::Game(Key::LeftAlt), Press::Fullscreen]
    );
}

#[test]
fn drag_into_view_from_a_black_bar_never_arms_a_click() {
    let mut button = Button::default();
    for (down, inside) in [(true, false), (true, true), (false, true)] {
        assert!(!button.sample(down, inside));
    }
    assert!(button.sample(true, true));
    assert!(button.sample(true, false));
    assert!(!button.sample(false, false));
}
