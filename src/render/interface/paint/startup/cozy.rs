//! Optional shell around the native setup pages. The shell owns neither
//! progression nor save state. The host supplies a preflighted slot.
use super::*;
use crate::{
    assets::{locale::Catalog, visual, Language},
    render::background::Scene,
};
use minifb::Key;
use s2_gl_present::{Decal, Pixels, Transform};
mod paint;
use paint::{Layout, Painter};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Main,
    Campaigns,
    Options,
    Language,
    Resolution,
    Confirm,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Item {
    Open(Page),
    Setup(StartScreen),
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

const CAMPAIGNS: &[(StartScreen, &str)] = &[
    (StartScreen::Roman, "startup.roman"),
    (StartScreen::World, "startup.world"),
];

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Main => "startup.title",
            Self::Campaigns => "startup.campaigns",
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
                if resume.is_some() {
                    out.push(Resume)
                }
                out.extend([
                    Open(Self::Campaigns),
                    Setup(StartScreen::Free),
                    Load,
                    Open(Self::Options),
                    Open(Self::Confirm),
                ]);
            }
            Self::Campaigns => out.extend(CAMPAIGNS.iter().map(|(page, _)| Setup(*page))),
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

pub struct CozyMenu {
    scene: Scene,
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
        let root = visual::directory(directory)?;
        let name = |lang| -> io::Result<_> {
            Ok(Catalog::load(lang)?
                .utf8("startup.language_name")
                .to_owned())
        };
        Ok(Self {
            scene: Scene::load(&root)?,
            painter: Painter::load(&root)?,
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

    pub fn enter(&mut self, menu: &mut Startup, resume: Option<usize>) {
        self.resume = resume;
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
            Setup(p) => menu.go(p),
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

    pub fn key(&mut self, menu: &mut Startup, key: Key) -> Option<StartAction> {
        self.held = None;
        if menu.page != StartScreen::Main || menu.ui.files.is_some() {
            if menu.ui.files.is_none()
                && matches!(menu.page, StartScreen::World | StartScreen::Free)
            {
                // These two panels have extra Cozy shortcuts. Match the
                // press cancellation performed by Startup::key before them.
                menu.pressed = None;
                menu.message = None;
                match key {
                    Key::Up | Key::Down => {
                        menu.navigate(key == Key::Up);
                        return None;
                    }
                    Key::Enter | Key::NumPadEnter => {
                        return menu.apply(menu.keyboard.unwrap_or(Action::Start))
                    }
                    Key::Left | Key::Right if menu.page == StartScreen::World => {
                        menu.keyboard = Some(Action::Start);
                        let dir = if key == Key::Left { 8 } else { 1 };
                        for _ in 0..9 {
                            menu.world = (menu.world - 1 + dir) % 9 + 1;
                            if menu.unlocked[1] & (1 << (menu.world - 1)) != 0 {
                                break;
                            }
                        }
                        return None;
                    }
                    _ => {}
                }
            }
            return menu.key(key);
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
        let moved = self.pointer != point;
        self.pointer = point;
        let cancel = right && !self.right;
        self.right = right;
        if menu.page != StartScreen::Main || menu.ui.files.is_some() {
            let panel = Panel::new(menu.size());
            if cancel {
                if menu.ui.files.is_some() {
                    return menu.file(FileAction::Cancel);
                }
                return self.key(menu, Key::Escape);
            }
            return menu.input(point.and_then(|p| panel.local(p)), left, right);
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
            Item::Setup(StartScreen::Free) => tr("startup.free"),
            Item::Setup(p) => tr(CAMPAIGNS
                .iter()
                .find(|(page, _)| *page == p)
                .expect("registered campaign")
                .1),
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
        let defer =
            gpu && self.animated && menu.page == StartScreen::Main && menu.ui.files.is_none();
        self.scene.draw(size, time, self.animated, defer);
        if menu.page != StartScreen::Main || menu.ui.files.is_some() {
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
            if self.last != Some(state) {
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
                return Pixels::Composed(&self.scene.pixels, &self.scene.decals);
            }
            self.painter.overlay(&mut self.scene.pixels);
        }
        Pixels::Rgb(&self.scene.pixels)
    }
}

// The chapter, world, roster, map and save pickers retain their own
// coordinate system. Blit only the dialog when it sits over the shell.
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
