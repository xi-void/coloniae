//! Optional shell around the native setup pages. The shell owns neither
//! progression nor save state. The host supplies a preflighted slot.
use super::*;
use crate::{
    assets::{locale::Catalog, visual, Language},
    render::background::Scene,
};
use coloniae_gl_present::{Decal, Pixels, Transform};
use minifb::Key;
use std::sync::Arc;
mod browser;
mod campaigns;
mod library;
mod paint;
pub use browser::CozySave;
use browser::{Browser, View};
use paint::{Layout, Painter};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Main,
    Options,
    Language,
    Resolution,
    Confirm,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Item {
    Open(Page),
    Browse(View),
    Campaigns,
    Resume,
    Load,
    Language(Language),
    Scale,
    Style,
    Size(usize),
    Animate,
    Quit,
    Back,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Main => "startup.title",
            Self::Options => "startup.options",
            Self::Language => "settings.language",
            Self::Resolution => "startup.resolution",
            Self::Confirm => "startup.quit_prompt",
        }
    }

    fn items(self, resume: Option<usize>) -> Vec<Item> {
        use Item::*;
        let mut out = Vec::new();
        match self {
            Self::Main => {
                out.push(Campaigns);
                if resume.is_some() {
                    out.push(Resume)
                }
                out.extend([
                    Browse(View::Maps),
                    Load,
                    Open(Self::Options),
                    Open(Self::Confirm),
                ]);
            }
            Self::Options => out.extend([
                Open(Self::Language),
                Open(Self::Resolution),
                Scale,
                Animate,
                Style,
            ]),
            Self::Language => out.extend([
                Language(crate::assets::Language::En),
                Language(crate::assets::Language::De),
            ]),
            Self::Resolution => out.extend((0..Resolution::ALL.len()).map(Size)),
            Self::Confirm => out.push(Quit),
        }
        if self != Self::Main {
            out.push(Back)
        }
        out
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct State {
    page: Page,
    selected: usize,
    pressed: bool,
    language: Language,
    scale: UiScale,
    mode: usize,
    animated: bool,
    error: Option<&'static str>,
    resume: bool,
}

struct Hand {
    height: i32,
    reference: i32,
    pixels: Arc<Vec<u32>>,
    width: usize,
    tip: [i32; 2],
}

impl Hand {
    fn new(art: &visual::hud::Art, height: i32, reference: i32) -> Self {
        let glove = sakura::glove(art, height, reference);
        Self {
            height,
            reference,
            pixels: Arc::new(glove.pixels),
            width: glove.w,
            tip: glove.anchor,
        }
    }

    fn draw(&self, scene: &mut Scene, size: Resolution, point: Point, defer: bool) {
        let (x, y) = (point.0 - self.tip[0], point.1 - self.tip[1]);
        if defer {
            scene.decals.push(Decal {
                pixels: self.pixels.clone(),
                width: self.width,
                at: [x as f32, y as f32],
                zoom: 1.,
                transform: Transform::Flat,
            });
            return;
        }
        for (dy, row) in self.pixels.chunks_exact(self.width).enumerate() {
            let py = y + dy as i32;
            if !(0..size.h).contains(&py) {
                continue;
            }
            for (dx, &src) in row.iter().enumerate() {
                let px = x + dx as i32;
                if (0..size.w).contains(&px) {
                    let dst = &mut scene.pixels[(py * size.w + px) as usize];
                    *dst = visual::over(src, *dst);
                }
            }
        }
    }
}

pub struct CozyMenu {
    hud: Option<Arc<visual::hud::Art>>,
    hand: Option<Hand>,
    cursor: Option<Point>,
    scene: Scene,
    browser: Browser,
    painter: Painter,
    last: Option<State>,
    languages: [String; 2],
    page: Page,
    items: Vec<Item>,
    selected: usize,
    resume: Option<usize>,
    animated: bool,
    pointer: Option<Point>,
    held: Option<usize>,
    right: bool,
}

impl CozyMenu {
    pub fn load(directory: &Path) -> io::Result<Self> {
        let visuals = visual::Visuals::load(visual::VisualProfile::Cozy, directory)?;
        Self::with_visuals(directory, &visuals)
    }

    pub fn with_visuals(directory: &Path, visuals: &visual::Visuals) -> io::Result<Self> {
        let root = visual::directory(directory)?;
        let name = |lang| -> io::Result<_> {
            Ok(Catalog::load(lang)?
                .utf8("startup.language_name")
                .to_owned())
        };
        Ok(Self {
            hud: visuals.hud.clone(),
            hand: None,
            cursor: None,
            scene: Scene::load(&root)?,
            painter: Painter::load(&root)?,
            browser: Browser::new(root),
            languages: [name(Language::En)?, name(Language::De)?],
            page: Page::Main,
            items: Page::Main.items(None),
            selected: 0,
            resume: None,
            animated: true,
            pointer: None,
            held: None,
            right: false,
            last: None,
        })
    }

    // Input movement controls keyboard focus. Sample the drawing position
    // independently on key-only frames and after a viewport change.
    pub fn cursor(&mut self, point: Option<Point>) -> bool {
        self.cursor = point;
        point.is_some() && self.hud.is_some()
    }

    pub fn state_directory(&mut self, dir: Option<PathBuf>) {
        self.browser.maps.read_favorites(dir)
    }
    pub fn roman_completed(&mut self, bits: u16) {
        self.browser.roman_completed = bits & 1023;
    }
    pub fn open_saves(&mut self, m: &mut Startup, data: Vec<CozySave>) {
        let previous = self.expected_snapshot();
        self.browser.open(m, View::Saves);
        let s = &mut self.browser.saves;
        let keep = s.selected_slot();
        s.data = data;
        s.filter(keep);
        if previous.is_some() && (keep != s.selected_slot() || previous != self.expected_snapshot())
        {
            m.message = Some("browser.changed");
        }
    }

    /// Only a choice from the pictured list is tied to a displayed snapshot.
    /// Continue keeps its independent slot preflight.
    pub fn expected_snapshot(&self) -> Option<u32> {
        if self.browser.view != Some(View::Saves) {
            return None;
        }
        let saves = &self.browser.saves;
        saves.data[saves.selected?].fingerprint
    }
    pub fn text(&mut self, ch: char) {
        self.browser.text(ch)
    }
    pub fn wheel(&mut self, menu: &mut Startup, up: bool) {
        if self.browser.view.is_some() {
            self.browser.scroll(if up { -1 } else { 1 })
        } else {
            menu.wheel(up)
        }
    }
    pub fn enter(&mut self, menu: &mut Startup, resume: Option<usize>) {
        self.browser.change(None);
        self.resume = resume;
        self.last = None;
        let options = menu.page == StartScreen::Options;
        if !matches!(menu.page, StartScreen::Victory { .. }) {
            menu.go(StartScreen::Main)
        }
        self.show(if options { Page::Options } else { Page::Main }, None);
    }

    pub fn localized(&mut self, menu: &mut Startup) {
        menu.go(StartScreen::Main);
        self.show(Page::Options, Some(Item::Open(Page::Language)));
    }

    pub fn setting_failed(&mut self, menu: &mut Startup, action: &StartAction) {
        let (item, message) = match action {
            StartAction::VisualStyle => (Item::Style, "startup.style_error"),
            StartAction::ChooseLanguage(_) => {
                (Item::Open(Page::Language), "startup.language_error")
            }
            _ => return,
        };
        self.show(Page::Options, Some(item));
        menu.message = Some(message);
    }

    /// A slot can be replaced while the launcher is open. Keep keyboard
    /// focus on the same action when Continue appears or disappears.
    pub fn refresh_resume(&mut self, resume: Option<usize>) {
        if self.resume != resume {
            self.resume = resume;
            if self.page == Page::Main {
                self.show(Page::Main, Some(self.items[self.selected]));
            }
        }
    }

    pub fn title<'a>(&self, menu: &'a Startup) -> &'a str {
        menu.ui.art.catalog.utf8("startup.title")
    }

    fn show(&mut self, page: Page, focus: Option<Item>) {
        self.items = page.items(self.resume);
        self.selected = focus
            .and_then(|f| self.items.iter().position(|&i| i == f))
            .unwrap_or(0);
        self.page = page;
        self.held = None;
    }

    fn back(&mut self) {
        let page = self.page;
        match page {
            Page::Main => self.show(Page::Confirm, Some(Item::Back)),
            Page::Language | Page::Resolution => self.show(Page::Options, Some(Item::Open(page))),
            _ => self.show(Page::Main, Some(Item::Open(page))),
        }
    }

    fn activate(&mut self, menu: &mut Startup) -> Option<StartAction> {
        use Item::*;
        match self.items[self.selected] {
            Open(p) => {
                let focus = match p {
                    Page::Confirm => Some(Back),
                    Page::Language => Some(Language(menu.language())),
                    Page::Resolution => Some(Size(menu.resolution)),
                    _ => None,
                };
                self.show(p, focus);
            }
            Browse(view) => self.browser.open(menu, view),
            Campaigns => menu.go(StartScreen::Campaigns),
            Load => return Some(StartAction::Load),
            Resume => return self.resume.map(StartAction::Slot),
            Language(lang) => {
                self.back();
                return Some(StartAction::ChooseLanguage(lang));
            }
            Size(n) => {
                menu.set_resolution(n);
                self.back()
            }
            Scale => return Some(StartAction::Scale),
            Animate => self.animated = !self.animated,
            Style => return Some(StartAction::VisualStyle),
            Quit => return Some(StartAction::Quit),
            Back => self.back(),
        }
        None
    }

    // Keep Cozy's own built-in chapter view above the shared campaign
    // list. Closing that view reveals the same list and scroll position.
    fn open_builtin(&mut self, menu: &mut Startup) {
        if matches!(menu.page, StartScreen::Roman | StartScreen::World) {
            self.browser.world = menu.page == StartScreen::World;
            menu.go(StartScreen::Campaigns);
            self.browser.open(menu, View::Chapters);
        }
    }

    pub fn key(&mut self, menu: &mut Startup, key: Key) -> Option<StartAction> {
        self.held = None;
        if self.browser.view.is_some() {
            return self.browser.key(menu, key);
        }
        if menu.page != StartScreen::Main || menu.ui.files.is_some() {
            let action = menu.key(key);
            self.open_builtin(menu);
            return action;
        }
        menu.message = None;
        let n = self.items.len();
        match key {
            Key::Escape => self.back(),
            Key::Up => self.selected = (self.selected + n - 1) % n,
            Key::Down => self.selected = (self.selected + 1) % n,
            Key::Enter | Key::NumPadEnter | Key::Space => return self.activate(menu),
            _ => {}
        }
        None
    }

    pub fn input(
        &mut self,
        menu: &mut Startup,
        point: Option<Point>,
        left: bool,
        right: bool,
    ) -> Option<StartAction> {
        self.cursor(point);
        let moved = self.pointer != point;
        self.pointer = point;
        let cancel = right && !self.right;
        self.right = right;
        if self.browser.view.is_some() {
            let grid = paint::Grid::new(menu);
            return self
                .browser
                .input(menu, point.map(|p| grid.local(p)), left, right, cancel);
        }
        if menu.page != StartScreen::Main || menu.ui.files.is_some() {
            let panel = Panel::new(menu.size());
            if cancel {
                if menu.ui.files.is_some() {
                    return menu.file(FileAction::Cancel);
                }
                return self.key(menu, Key::Escape);
            }
            let action = menu.input(point.and_then(|p| panel.local(p)), left, right);
            self.open_builtin(menu);
            return action;
        }
        let down = left && !menu.ui.left;
        menu.ui.left = left;
        menu.ui.right = right;
        if right {
            self.held = None;
            if cancel {
                menu.message = None;
                self.back()
            }
            return None;
        }
        if !moved && !down && self.held.is_none() {
            return None;
        }
        let layout = Layout::new(menu.size(), self.items.len());
        let hit = point.and_then(|p| layout.hit(p));
        if let Some(i) = hit {
            self.selected = i
        }
        if down {
            self.held = hit;
            menu.message = None
        }
        if !left && self.held.take().is_some_and(|i| Some(i) == hit) {
            return self.activate(menu);
        }
        None
    }

    fn label(&self, menu: &Startup, item: Item) -> String {
        let tr = |k: &str| menu.ui.art.catalog.utf8(k);
        let mode = |i: usize| {
            let (w, h) = Resolution::ALL[i].size();
            format!("{w} x {h}")
        };
        match item {
            Item::Open(Page::Confirm) | Item::Quit => tr("startup.quit"),
            Item::Open(Page::Resolution) => {
                return format!("{}  {}", tr("startup.resolution"), mode(menu.resolution))
            }
            Item::Open(p) => tr(p.title()),
            Item::Resume => tr("startup.resume"),
            Item::Load => tr("startup.load"),
            Item::Browse(view) => tr(view.title()),
            Item::Campaigns => tr("startup.campaigns"),
            Item::Language(lang) => &self.languages[usize::from(lang == Language::De)],
            Item::Size(n) => return mode(n),
            Item::Scale => {
                let value = match menu.scale {
                    UiScale::Auto => tr("settings.auto"),
                    UiScale::Original => tr("settings.original"),
                    scale => {
                        std::str::from_utf8(scale.label(&menu.ui.art)).expect("ASCII percentage")
                    }
                };
                return format!("{}  {value}", tr("settings.interface_scale"));
            }
            Item::Animate => tr(if self.animated {
                "startup.animated"
            } else {
                "startup.static"
            }),
            Item::Style => tr("startup.cozy"),
            Item::Back => tr(if self.page == Page::Confirm {
                "common.cancel"
            } else {
                "common.back"
            }),
        }
        .to_owned()
    }

    pub fn draw(&mut self, menu: &mut Startup, time: Duration) -> &[u32] {
        self.compose(menu, time, false);
        &self.scene.pixels
    }

    pub fn compose(&mut self, menu: &mut Startup, time: Duration, gpu: bool) -> Pixels<'_> {
        let size = Resolution::ALL[menu.resolution];
        let panel = (menu.page != StartScreen::Main && self.browser.view.is_none())
            || menu.ui.files.is_some();
        let defer = gpu && self.animated && !panel;
        self.scene.draw(size, time, self.animated, defer);
        if panel {
            let panel = Panel::new(menu.size());
            let crop = menu.ui.files.as_ref().map(|d| d.area);
            panel.overlay(&mut self.scene.pixels, menu.draw_page(false), crop);
        } else {
            let state = State {
                page: self.page,
                selected: self.selected,
                pressed: self.held == Some(self.selected),
                language: menu.language(),
                scale: menu.scale,
                mode: menu.resolution,
                animated: self.animated,
                error: menu.message,
                resume: self.resume.is_some(),
            };
            if self.browser.view.is_some() {
                if self.browser.dirty || self.last != Some(state) {
                    self.browser.prepare(menu);
                    self.painter.browser(menu, &mut self.browser);
                    self.browser.dirty = false;
                    self.last = Some(state);
                }
            } else if self.browser.dirty || self.last != Some(state) {
                self.browser.dirty = false;
                let rows = self
                    .items
                    .iter()
                    .map(|&item| {
                        let mark = item == Item::Language(menu.language())
                            || item == Item::Size(menu.resolution);
                        (self.label(menu, item), mark)
                    })
                    .collect::<Vec<_>>();
                let tr = &menu.ui.art.catalog;
                self.painter.prepare(
                    menu.size(),
                    tr.utf8(self.page.title()),
                    &rows,
                    state,
                    state.error.map(|s| tr.utf8(s)),
                );
                self.last = Some(state);
            }
            if defer {
                self.scene.decals.push(Decal {
                    pixels: self.painter.pixels.clone(),
                    width: menu.size().0,
                    at: [0., 0.],
                    zoom: 1.,
                    transform: Transform::Flat,
                });
            } else {
                self.painter.overlay(&mut self.scene.pixels);
            }
        }

        // Neither the frozen background nor the panel cache owns the cursor.
        if let (Some(art), Some(point)) = (&self.hud, self.cursor) {
            let reference = menu.scale.reference(size, (0, 0)).h;
            if self
                .hand
                .as_ref()
                .is_none_or(|h| (h.height, h.reference) != (size.h, reference))
            {
                self.hand = Some(Hand::new(art, size.h, reference));
            }
            self.hand
                .as_ref()
                .unwrap()
                .draw(&mut self.scene, size, point, defer);
        }
        if defer {
            Pixels::Composed(&self.scene.pixels, &self.scene.decals)
        } else {
            Pixels::Rgb(&self.scene.pixels)
        }
    }
}

// Victory and legacy dialogs retain their own coordinate system.
struct Panel {
    stride: usize,
    left: i32,
    top: i32,
    w: i32,
    h: i32,
}
impl Panel {
    fn new((w, h): (usize, usize)) -> Self {
        let height = (h as i32 * 9 / 10).max(480);
        let width = height * 4 / 3;
        Self {
            stride: w,
            left: (w as i32 - width) / 2,
            top: (h as i32 - height) / 2,
            w: width,
            h: height,
        }
    }
    fn local(&self, (x, y): Point) -> Option<Point> {
        let (x, y) = (x - self.left, y - self.top);
        ((0..self.w).contains(&x) && (0..self.h).contains(&y))
            .then_some((x * 640 / self.w, y * 480 / self.h))
    }
    fn overlay(&self, dst: &mut [u32], src: &[u32], crop: Option<Rect>) {
        let Rect(x, y, w, h) = crop.unwrap_or(Rect(0, 0, 640, 480));
        for j in (y * self.h + 479) / 480..((y + h) * self.h + 479) / 480 {
            let start = (j + self.top) as usize * self.stride + self.left as usize;
            let source = (j * 480 / self.h) as usize * 640;
            for i in (x * self.w + 639) / 640..((x + w) * self.w + 639) / 640 {
                dst[start + i as usize] = src[source + (i * 640 / self.w) as usize];
            }
        }
    }
}

#[cfg(test)]
mod tests;
