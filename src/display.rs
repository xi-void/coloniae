//! Host presentation. Keep one resizable client across the launcher and
//! gameplay so that the WM retains placement and maximization on Alt+Enter.
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;
#[cfg(windows)]
use windows::{self as wm, self as output};
#[cfg(target_os = "linux")]
mod output;
mod viewport;
#[cfg(target_os = "linux")]
mod wm;
use super::{KeyEvents, Press};
use coloniae::render::Resolution;
use minifb::{MouseButton, MouseMode, Window, WindowOptions};
use serde::{Deserialize, Serialize};
use std::{cell::RefCell, rc::Rc};
pub use viewport::{Scaling, Viewport};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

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
        .ok_or("expected 640x480, 800x600, 1024x768, 854x480, 960x540, 1280x720 or 1920x1080")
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
    pub language: Option<coloniae::assets::Language>,
    pub camera_zoom: coloniae::render::Zoom,
    pub ui_scale: coloniae::render::UiScale,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            resolution: 2,
            fullscreen: false,
            scaling: Scaling::Sharp,
            camera_zoom: Default::default(),
            ui_scale: Default::default(),
            language: None,
        }
    }
}

#[derive(Default)]
pub struct Options {
    pub visuals: coloniae::assets::Visuals,
    pub pack: Option<std::path::PathBuf>,
    pub coverage: coloniae::render::Coverage,
    pub asset_report: Option<std::path::PathBuf>,
    pub fullscreen: Option<bool>,
    pub resolution: Option<usize>,
    pub scaling: Option<Scaling>,
}

impl Options {
    pub fn select(&mut self, profile: coloniae::assets::VisualProfile) -> Result<()> {
        use coloniae::assets::{VisualProfile, Visuals};
        if profile == VisualProfile::Gold {
            self.visuals = Visuals::default();
            return Ok(());
        }
        self.visuals = Visuals::load(profile, &self.pack_directory()?)?;
        Ok(())
    }

    pub fn pack_directory(&self) -> Result<std::path::PathBuf> {
        Ok(if let Some(dir) = &self.pack {
            dir.clone()
        } else {
            let exe = std::env::current_exe()?;
            let dir = exe.parent().ok_or("supply --visual-pack DIR")?;
            let beside = dir.join("visuals/cozy");
            if beside.is_dir() {
                return Ok(beside);
            }
            // Only search a Cargo checkout when running from its target tree.
            dir.ancestors()
                .take(3)
                .find(|p| p.file_name().is_some_and(|n| n == "target"))
                .and_then(|p| p.parent())
                .map(|p| p.join("visuals/cozy"))
                .unwrap_or(beside)
        })
    }
}

pub struct Video {
    pub mode: usize,
    settings: Preferences,
    pub overrides: Options,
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
            let window = Window::new(
                title,
                w,
                h,
                WindowOptions {
                    resize: true,
                    scale_mode: minifb::ScaleMode::UpperLeft,
                    ..Default::default()
                },
            )?;
            #[cfg(unix)]
            let mut window = window;
            // Win32 keeps a pointer to the window between message pumps.
            #[cfg(windows)]
            let mut window = Box::new(window);
            let events = KeyEvents::default();
            let held = Rc::clone(&events.held);
            let presses = Rc::clone(&events.presses);
            window.set_input_callback(Box::new(events));
            let mut output = output::Output::new(&mut window);
            let mut wm = wm::Manager::new(&window)?;
            #[cfg(windows)]
            wm.resize((w, h))?;
            if self
                .overrides
                .fullscreen
                .unwrap_or(self.settings.fullscreen)
            {
                wm.toggle()?;
                output.set_fullscreen(wm.fullscreen);
            }
            self.screen = Some(Screen {
                window,
                output,
                presses,
                held,
                logical,
                wm,
                presenter: Default::default(),
                buttons: Default::default(),
                scaling: self.overrides.scaling.unwrap_or(self.settings.scaling),
                persist_fullscreen: self.overrides.fullscreen.is_none(),
                system_cursor: true,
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
        screen.system_cursor(cursor);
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
    // Release the GL surface while its X11 window still exists.
    output: output::Output,
    #[cfg(unix)]
    pub window: Window,
    #[cfg(windows)]
    pub window: Box<Window>,
    held: Rc<RefCell<std::collections::BTreeSet<minifb::Key>>>,
    presses: Rc<RefCell<Vec<Press>>>,
    logical: Resolution,
    scaling: Scaling,
    presenter: viewport::Presenter,
    buttons: [Button; 2],
    wm: wm::Manager,
    persist_fullscreen: bool,
    system_cursor: bool,
}
impl Screen {
    pub fn system_cursor(&mut self, visible: bool) {
        // minifb creates a new X11 cursor each time it hides the pointer.
        if self.system_cursor != visible {
            self.window.set_cursor_visibility(visible);
            self.system_cursor = visible;
        }
    }

    pub fn take_presses(&self) -> Vec<Press> {
        std::mem::take(&mut *self.presses.borrow_mut())
    }
    pub fn toggle(&mut self, audio: &mut super::Audio) -> Result<()> {
        self.wm.toggle()?;
        self.output.set_fullscreen(self.wm.fullscreen);
        if self.persist_fullscreen {
            audio.set_fullscreen(self.wm.fullscreen)
        }
        Ok(())
    }
    fn client_size(&self) -> (usize, usize) {
        #[cfg(windows)]
        return self.wm.size(&self.window);
        #[cfg(unix)]
        self.window.get_size()
    }
    pub fn viewport(&self) -> Viewport {
        Viewport::new(self.logical, self.client_size(), self.scaling)
    }
    pub fn mouse(&self) -> Option<(i32, i32)> {
        let (x, y) = self.window.get_mouse_pos(MouseMode::Discard)?;
        self.viewport().logical((x as i32, y as i32))
    }
    pub fn key_down(&self, key: minifb::Key) -> bool {
        self.held.borrow().contains(&key)
    }
    fn button(&self, button: MouseButton) -> bool {
        #[cfg(windows)]
        return windows::button(&self.window, button);
        #[cfg(unix)]
        self.window.get_mouse_down(button)
    }
    pub fn released(&self) -> bool {
        !self.button(MouseButton::Left)
            && !self.button(MouseButton::Right)
            && self.held.borrow().is_empty()
    }
    pub fn buttons(&mut self, inside: bool) -> (bool, bool) {
        let left = self.button(MouseButton::Left);
        let right = self.button(MouseButton::Right);
        (
            self.buttons[0].sample(left, inside),
            self.buttons[1].sample(right, inside),
        )
    }
    pub fn drain_input(&mut self) {
        self.output.drain(&mut self.window);
        #[cfg(windows)]
        self.clear_inactive();
    }
    #[cfg(windows)]
    fn clear_inactive(&mut self) {
        if !self.window.is_active() {
            self.presses.borrow_mut().clear();
            self.held.borrow_mut().clear();
        }
    }
    pub fn begin_frame(&mut self) -> bool {
        self.output.begin(&mut self.window);
        #[cfg(windows)]
        self.clear_inactive();
        self.window.is_open()
    }
    pub fn has_gpu(&self) -> bool {
        #[cfg(windows)]
        return false;
        #[cfg(unix)]
        self.output.gpu.is_some()
    }
    pub fn present_layers(&mut self, frame: coloniae_gl_present::Pixels<'_>) -> bool {
        let view = self.viewport();
        self.output.present_gl(&mut self.window, view, frame)
    }

    pub fn present_live(
        &mut self,
        frame: coloniae::render::IndexedFrame<'_>,
    ) -> minifb::Result<()> {
        let view = self.viewport();
        let pixels = frame.presentation();
        if self.output.present_gl(&mut self.window, view, pixels) {
            return Ok(());
        }
        self.present(frame.into_rgb())
    }

    pub fn present(&mut self, frame: &[u32]) -> minifb::Result<()> {
        self.present_at(self.logical, frame)
    }

    // A temporary loading picture can have a different source size. Changing
    // its viewport must not resize the window or change input coordinates.
    pub fn present_at(&mut self, size: Resolution, frame: &[u32]) -> minifb::Result<()> {
        let view = Viewport::new(size, self.client_size(), self.scaling);
        if self.output.present_gl(
            &mut self.window,
            view,
            coloniae_gl_present::Pixels::Rgb(frame),
        ) {
            return Ok(());
        }
        let pixels = self.presenter.scale(view, frame);
        self.output.submit(&mut self.window, pixels, view.window)
    }
}

#[test]
fn display_config_accepts_legacy_modes_and_rejects_bad_settings() {
    for old in 0..3 {
        let prefs: Preferences = toml::from_str(&format!("resolution = {old}")).unwrap();
        assert_eq!(prefs.resolution, old);
        assert_eq!(prefs.scaling, Scaling::Sharp);
        assert!(!prefs.fullscreen);
        assert_eq!(u16::from(prefs.camera_zoom), 100);
    }
    for i in 0..Resolution::ALL.len() {
        let prefs = Preferences {
            resolution: i,
            fullscreen: true,
            scaling: Scaling::Integer,
            camera_zoom: coloniae::render::Zoom::ALL[i % 6],
            ui_scale: coloniae::render::UiScale::Smaller,
            language: Some(coloniae::assets::Language::En),
        };
        let text = toml::to_string(&prefs).unwrap();
        assert_eq!(toml::from_str::<Preferences>(&text).unwrap(), prefs);
    }
    for bad in [
        "camera_zoom = 0",
        "camera_zoom = 125",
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

#[test]
fn incremental_scaling_reconstructs_complete_frames_including_bars_and_resize() {
    let mut presenter = viewport::Presenter::default();
    let mut shared = Vec::new();
    let mode = Resolution::ALL[3];
    let (w, h) = mode.size();
    let mut source = vec![0; w * h];
    for window in [(1920, 1080), (513, 277), (w, h), (1920, 1080), (1127, 768)] {
        let view = Viewport::new(mode, window, Scaling::Sharp);
        shared.resize(window.0 * window.1, u32::MAX);
        for pass in 0..5 {
            match pass {
                1 => {
                    for row in [0, 19, 20, h - 1] {
                        source[w * row..w * row + w].fill(42);
                    }
                }
                2 => source.fill(0x123456),
                3 => source[763] ^= 0xff,
                _ => {}
            }
            let frame = presenter.scale(view, &source);
            if pass == 0 {
                assert_eq!(frame.changed.len(), 1);
                assert_eq!(frame.changed[0], 0..shared.len());
            }
            if pass == 4 && window != (w, h) {
                assert!(frame.changed.is_empty());
            }
            for span in frame.changed {
                shared[span.clone()].copy_from_slice(&frame.pixels[span.clone()]);
            }
            let mut cold = viewport::Presenter::default();
            let reference = cold.scale(view, &source);
            assert!(reference.pixels == shared);
        }
    }
}

// minifb 0.28/X11 counts both ButtonPress and ButtonRelease for buttons
// 4/5. They can straddle redraws. Coalesce bursts into one step per poll.
#[derive(Default)]
pub struct Wheel(f32);
impl Wheel {
    pub fn sample(&mut self, delta: f32, over_world: bool) -> Option<bool> {
        if !over_world || !delta.is_finite() {
            self.0 = 0.;
            return None;
        }
        if self.0 * delta < 0. {
            self.0 = 0.;
        }
        // minifb Win32 reports 0.1 times WHEEL_DELTA per detent.
        self.0 += delta / if cfg!(windows) { 12. } else { 2. };
        if self.0.abs() < 1. {
            return None;
        }
        let inward = self.0 > 0.;
        self.0 = self.0.fract();
        Some(inward)
    }
}

#[cfg(unix)]
#[test]
fn wheel_pairs_edges_accumulates_fractions_and_does_not_leak_window_scroll() {
    let mut wheel = Wheel::default();
    for _ in 0..7 {
        assert_eq!(wheel.sample(0.25, true), None);
    }
    assert_eq!(wheel.sample(0.25, true), Some(true));
    assert_eq!(wheel.sample(-20., true), Some(false));
    assert_eq!(wheel.sample(0., true), None);
    assert_eq!(wheel.sample(1., true), None);
    assert_eq!(wheel.sample(1., false), None);
    assert_eq!(wheel.sample(1., true), None);
    assert_eq!(wheel.sample(1., true), Some(true));
}

#[cfg(windows)]
#[test]
fn windows_wheel_detent_uses_minifb_units() {
    let mut wheel = Wheel::default();
    assert_eq!(wheel.sample(6., true), None);
    assert_eq!(wheel.sample(6., true), Some(true));
    assert_eq!(wheel.sample(-12., true), Some(false));
}
