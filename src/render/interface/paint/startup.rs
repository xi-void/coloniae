//! Gold's pre-game desktop has a fixed 640 x 480 coordinate system.
//! It owns navigation only. A selection leaves via a typed host request.
use super::*;
use crate::assets::startup::{Atlas, Picture};
use crate::logistics::{campaign::FreeConfig, Stock};
use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
};
mod cozy;
pub use cozy::{CozyMenu, CozySave};
mod draw;
mod maps;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartScreen {
    Title,
    Main,
    Roman,
    Chapters,
    Campaigns,
    Missions(usize),
    World,
    Free,
    Maps,
    Options,
    Resolution,
    Victory { world: bool, chapter: u8 },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartAction {
    Campaign(bool, u8),
    Native(crate::assets::native::Key),
    Play(PathBuf, FreeConfig),
    Resume,
    Load,
    Slot(usize),
    Language,
    ChooseLanguage(crate::assets::Language),
    Scale,
    VisualStyle,
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Go(StartScreen),
    Start,
    Chapter(u8),
    Pick(usize),
    SetSize(usize),
    Language,
    Scale,
    VisualStyle,
    Supplies,
    Participate(u8),
    Leader(u8),
    Mode(u8),
    Teams,
    Goal,
    Explore,
    Positions,
    Group(usize),
    Row(usize),
    Scroll(i32),
    Shift(isize),
    Thumb,
    Accept,
    Load,
    Resume,
    Quit,
    Disabled,
}
#[derive(Clone, Copy)]
struct Button {
    rect: Rect,
    label: usize,
    look: usize,
    action: Action,
}
#[derive(Default)]
struct Picker {
    group: usize,
    row: usize,
    top: usize,
}

// Gold ships with both opening chapters selectable. Native progress
// records the advancement used for the suggested chapter separately.
fn roman_selection(recorded: u16) -> (u16, u8) {
    let history = (recorded & 0x03ff) | 1;
    let suggested = (u16::BITS - history.leading_zeros()) as u8;
    (history | 0b11, suggested)
}

pub struct Startup {
    root: PathBuf,
    gfx: Graphics,
    ui: Interface,
    pages: BTreeMap<u16, Picture>,
    atlas: Atlas,
    maps: [Vec<maps::Entry>; 3],
    canvas: Surface,
    frame: Vec<u32>,
    page: StartScreen,
    roman: u8,
    world: u8,
    unlocked: [u16; 2],
    native: Vec<crate::assets::native::Listing>,
    campaign_top: usize,
    mission_top: usize,
    world_completed: u16,
    initial: usize,
    chosen: (usize, usize),
    picker: Picker,
    free: FreeConfig,
    resolution: usize,
    profile: crate::assets::VisualProfile,
    scale: UiScale,
    pressed: Option<Action>,
    keyboard: Option<Action>,
    message: Option<&'static str>,
}

const ROWS: usize = 10;
const BUILTINS: [(StartScreen, &str); 2] = [
    (StartScreen::Roman, "startup.roman"),
    (StartScreen::World, "startup.world"),
];

fn chapter_rect(row: usize) -> Rect {
    Rect(170, 125 + 25 * row as i32, 300, 20)
}

impl Startup {
    pub fn load(root: &Path) -> io::Result<Self> {
        Self::localized(root, crate::assets::Language::installed(root))
    }
    pub fn localized(root: &Path, language: crate::assets::Language) -> io::Result<Self> {
        let root = root.canonicalize()?;
        let source = language.source(&root);
        let gfx = Graphics::load(&root, 0)?;

        let mut art = InterfaceArt::localized(&root, &gfx, language)?;
        art.load_startup(&root)?;
        let mut pages = BTreeMap::new();
        for n in [997, 10, 13, 15, 990, 895, 896, 666, 667] {
            pages.insert(
                n,
                Picture::setup(
                    &source,
                    if n == 997 && art.original == crate::assets::Language::En {
                        998
                    } else {
                        n
                    },
                )?,
            );
        }
        let mut maps = [
            ("WORLDS", "swd"),
            ("DATA/MAPS3", "wld"),
            ("DATA/MAPS4", "wld"),
        ]
        .map(|(folder, ext)| maps::catalogue(&root, folder, ext));
        if source != root {
            for entry in maps[1..].iter_mut().flatten() {
                entry.translate_title(&source);
            }
        }
        let initial = maps[2]
            .iter()
            .position(|m| m.name == b"karte01" || m.name == b"map01")
            .unwrap_or(0);
        let (open, roman) = roman_selection(0);
        Ok(Self {
            gfx,
            ui: Interface::with_resolution(art, Resolution::VGA),
            pages,
            atlas: Atlas::load(&root)?,
            root,
            maps,
            canvas: Surface::new(Resolution::VGA, 0),
            frame: vec![0; 640 * 480],
            page: StartScreen::Title,
            roman,
            world: 1,
            unlocked: [open, 1],
            native: Vec::new(),
            campaign_top: 0,
            mission_top: 0,
            world_completed: 0,
            initial,
            chosen: (2, initial),
            picker: Picker::default(),
            free: FreeConfig::default(),
            resolution: 2,
            profile: Default::default(),
            scale: UiScale::Auto,
            pressed: None,
            keyboard: None,
            message: None,
        })
    }
    /// The Roman argument is the recorded unlock history, never a win count.
    pub fn progress(&mut self, roman: u16, world: u16, world_completed: u16) {
        (self.unlocked[0], self.roman) = roman_selection(roman);
        self.keyboard = None;
        self.pressed = None;
        self.unlocked[1] = (world & 511) | 1;
        self.world_completed = world_completed & self.unlocked[1];
        self.world = (1..=9)
            .find(|n| self.unlocked[1] & !self.world_completed & (1 << (n - 1)) != 0)
            .unwrap_or(1);
    }
    pub fn campaigns(&mut self, listings: Vec<crate::assets::native::Listing>) {
        if self.list().is_some() {
            self.go(StartScreen::Campaigns);
        }
        self.campaign_top = 0;
        self.native = listings;
    }
    pub fn screen(&self) -> StartScreen {
        self.page
    }
    pub fn language(&self) -> crate::assets::Language {
        self.ui.art.language
    }
    pub fn configure(&mut self, scale: UiScale) {
        self.scale = scale;
    }
    pub fn set_visual_profile(&mut self, profile: crate::assets::VisualProfile) {
        self.profile = profile;
    }
    pub fn options(&mut self) {
        self.go(StartScreen::Options);
    }
    pub fn resolution(&self) -> usize {
        self.resolution
    }
    pub fn set_resolution(&mut self, index: usize) {
        self.resolution = index.min(Resolution::ALL.len() - 1);
    }
    pub fn size(&self) -> (usize, usize) {
        Resolution::ALL[self.resolution].size()
    }
    fn go(&mut self, page: StartScreen) {
        if self.page == StartScreen::Main && page == StartScreen::Free {
            self.chosen = (2, self.initial);
            self.reset_roster();
        }
        if page == StartScreen::Main {
            self.campaign_top = 0;
        }
        if matches!(page, StartScreen::Missions(_)) {
            self.mission_top = 0;
        }
        self.page = page;
        self.keyboard = None;
        self.pressed = None;
        self.message = None;
        if page == StartScreen::Maps {
            let (group, row) = self.chosen;
            self.picker = Picker {
                group,
                row,
                top: row.saturating_sub(14),
            };
        }
    }
    fn reset_roster(&mut self) {
        let count = self.maps[self.chosen.0]
            .get(self.chosen.1)
            .map_or(0, |m| m.players);
        self.free.reset_roster(count);
    }
    pub fn returned(&mut self, win: Option<(bool, u8)>) {
        self.ui.files = None;
        self.ui.after_load();
        self.ui.mouse = None;
        self.go(match win {
            Some((world, chapter)) => StartScreen::Victory { world, chapter },
            None => StartScreen::Main,
        });
    }
    pub fn failed(&mut self) {
        self.pressed = None;
        self.message = Some("startup.error");
    }
    pub fn open_load(&mut self, dialog: FileDialog) {
        self.keyboard = None;
        self.pressed = None;
        self.message = None;
        self.ui.open_files(dialog);
    }
    pub fn dialog(&mut self) -> Option<&mut FileDialog> {
        self.ui.files.as_mut()
    }
    pub fn file(&mut self, action: FileAction) -> Option<StartAction> {
        self.ui.files.as_ref()?;
        if let FileAction::Use(i) = action {
            if self.ui.files.as_ref()?.enabled(i) {
                return Some(StartAction::Slot(i));
            }
        } else if matches!(action, FileAction::Cancel) {
            self.ui.files = None;
            self.message = None;
        }
        None
    }

    fn parent(&self) -> StartScreen {
        use StartScreen::*;
        match self.page {
            Roman | World | Missions(_) => Campaigns,
            Chapters => Roman,
            Maps => Free,
            Resolution => Options,
            _ => Main,
        }
    }

    // Keep the campaign viewport when returning from any mission picker.
    fn list(&self) -> Option<(usize, usize)> {
        match self.page {
            StartScreen::Campaigns => Some((self.campaign_top, BUILTINS.len() + self.native.len())),
            StartScreen::Missions(i) => Some((self.mission_top, self.native[i].missions.len())),
            _ => None,
        }
    }
    fn available(&self, index: usize) -> bool {
        match self.page {
            StartScreen::Missions(i) => self.native[i].missions[index].unlocked,
            _ => true,
        }
    }
    fn scroll_list(&mut self, delta: isize) {
        let Some((top, count)) = self.list() else {
            return;
        };
        let next = top
            .saturating_add_signed(delta)
            .min(count.saturating_sub(ROWS));
        if next != top {
            self.keyboard = None;
            self.pressed = None;
            if self.page == StartScreen::Campaigns {
                self.campaign_top = next;
            } else {
                self.mission_top = next;
            }
        }
    }
    pub fn wheel(&mut self, up: bool) {
        if self.ui.files.is_none() {
            self.scroll_list(if up { -1 } else { 1 });
        }
    }
    fn navigate_list(&mut self, up: bool) {
        let (top, count) = self.list().unwrap();
        let current = match self.keyboard {
            Some(Action::Pick(i)) => Some(i),
            _ => None,
        };
        let next = if up {
            (0..current.unwrap_or(count.min(top + ROWS)))
                .rev()
                .find(|&i| self.available(i))
        } else {
            (current.map_or(top, |i| i + 1)..count).find(|&i| self.available(i))
        };
        if let Some(i) = next {
            let first = top.min(i).max((i + 1).saturating_sub(ROWS));
            self.scroll_list(first as isize - top as isize);
            self.keyboard = Some(Action::Pick(i));
        }
    }

    fn buttons(&self) -> Vec<Button> {
        use self::Action::*;
        use StartScreen::*;
        let mut list = Vec::new();
        let mut add = |rect, label, look, action| {
            list.push(Button {
                rect,
                label,
                look,
                action,
            })
        };
        let back = Rect(220, 440, 200, 20);
        match self.page {
            Title | Victory { .. } => {}
            Main => {
                for (i, (id, a)) in [
                    (0, Go(Campaigns)),
                    (342, Resume),
                    (343, Load),
                    (344, Go(Free)),
                    (389, Go(Options)),
                    (345, Disabled),
                    (346, Disabled),
                    (347, Quit),
                ]
                .into_iter()
                .enumerate()
                {
                    add(
                        Rect(60, 150 + 35 * i as i32, 200, 20),
                        id,
                        if a == Quit { 1 } else { 3 },
                        a,
                    )
                }
            }
            Campaigns | Missions(_) => {
                let (top, count) = self.list().unwrap();
                for i in top..count.min(top + ROWS) {
                    let action = if self.available(i) { Pick(i) } else { Disabled };
                    add(chapter_rect(i - top), i, 3, action);
                }
                if top > 0 {
                    add(Rect(170, 440, 40, 20), 0, 3, Shift(-(ROWS as isize)));
                }
                if top + ROWS < count {
                    add(Rect(430, 440, 40, 20), 0, 3, Shift(ROWS as isize));
                }
                add(back, 354, 1, Go(self.parent()));
            }
            Roman => {
                add(Rect(220, 150, 200, 20), 395, 3, Go(Chapters));
                add(Rect(220, 260, 200, 20), 396, 3, Start);
                add(back, 397, 1, Go(Campaigns));
            }
            Chapters => {
                for i in 0..ROWS {
                    add(
                        chapter_rect(i),
                        400 + i,
                        3,
                        if self.unlocked[0] & (1 << i) != 0 {
                            Chapter(1 + i as u8)
                        } else {
                            Disabled
                        },
                    );
                }
                add(back, 399, 1, Go(Roman));
            }
            World => {
                add(Rect(240, 380, 160, 20), 574, 1, Start);
                add(Rect(240, 410, 160, 20), 354, 1, Go(Campaigns));
            }
            Free => {
                let map = self.maps[self.chosen.0].get(self.chosen.1);
                for i in 0..map.map_or(0, |m| m.players) {
                    let y = 90 + 30 * i32::from(i);
                    add(Rect(155, y, 40, 20), 0, 0, Participate(i));
                    if self.free.active & (1 << i) != 0 {
                        add(
                            Rect(230, y, 130, 20),
                            65536 + 250 + usize::from(self.free.leaders[i as usize]),
                            0,
                            Leader(i),
                        );
                        if i < 2 {
                            let id = if self.free.human == Some(i) { 170 } else { 172 };
                            add(Rect(440, y, 100, 20), 65536 + id, 0, Mode(i));
                        }
                    }
                }
                add(Rect(40, 340, 170, 20), 0, 0, Go(Maps));
                add(
                    Rect(40, 380, 170, 20),
                    430 + usize::from(self.free.alliances),
                    0,
                    Teams,
                );
                add(
                    Rect(230, 340, 170, 20),
                    385 + usize::from(self.free.goal),
                    0,
                    Goal,
                );
                let label = match self.free.stock {
                    Stock::Low => 426,
                    Stock::Normal => 427,
                    Stock::High => 428,
                };
                add(Rect(230, 380, 170, 20), label, 0, Supplies);
                add(
                    Rect(420, 340, 170, 20),
                    if self.free.explore { 418 } else { 419 },
                    0,
                    Explore,
                );
                add(
                    Rect(420, 380, 170, 20),
                    if self.free.shuffle.is_some() {
                        421
                    } else {
                        420
                    },
                    0,
                    Positions,
                );
                if map.is_some() && self.free.valid() {
                    add(Rect(40, 414, 170, 20), 353, 3, Start);
                }
                add(Rect(420, 414, 170, 20), 354, 1, Go(Main));
            }
            Maps => {
                for i in 0..3 {
                    add(
                        Rect(328, 126 + 22 * i, 83, 20),
                        575 + i as usize,
                        0,
                        Group(i as usize),
                    );
                }
                add(
                    Rect(328, 234, 83, 30),
                    382,
                    0,
                    if self.entries().is_empty() {
                        Disabled
                    } else {
                        Accept
                    },
                );
                add(Rect(328, 266, 83, 30), 383, 1, Go(Free));
            }
            Options => {
                add(Rect(170, 178, 300, 22), 0, 3, Language);
                add(Rect(170, 205, 300, 22), 0, 3, Scale);
                add(Rect(170, 232, 300, 22), 0, 3, VisualStyle);
                add(Rect(170, 150, 300, 20), 391, 3, Go(StartScreen::Resolution));
                add(back, 393, 1, Go(Main));
            }
            StartScreen::Resolution => {
                for i in 0..3 {
                    add(
                        Rect(220, 140 + 30 * i, 200, 20),
                        212 + i as usize,
                        3,
                        Action::SetSize(i as usize),
                    )
                }
                add(back, 393, 1, Go(Options));
            }
        }
        list
    }
    fn entries(&self) -> &[maps::Entry] {
        &self.maps[self.picker.group]
    }
    fn select(&mut self, row: usize) {
        let max = self.entries().len().saturating_sub(1);
        let p = &mut self.picker;
        p.row = row.min(max);
        p.top = p.top.min(p.row).max(p.row.saturating_sub(14));
    }
    fn hit(&self, p: Point) -> Option<Action> {
        if self.page == StartScreen::Maps {
            if Rect(230, 128, 74, 165).contains(p) {
                let row = ((p.1 - 128) / 11) as usize;
                if row < 15 && row + self.picker.top < self.entries().len() {
                    return Some(Action::Row(row + self.picker.top));
                }
            }
            if Rect(308, 126, 16, 172).contains(p) {
                return Some(match p.1 {
                    ..142 => Action::Shift(-1),
                    282.. => Action::Shift(1),
                    _ => Action::Thumb,
                });
            }
        }
        self.buttons()
            .into_iter()
            .find(|b| b.rect.contains(p) && b.action != Action::Disabled)
            .map(|b| b.action)
    }
    fn apply(&mut self, action: Action) -> Option<StartAction> {
        use self::Action::*;
        use StartScreen::*;
        match action {
            Go(page) => self.go(page),
            Quit => return Some(StartAction::Quit),
            Resume => return Some(StartAction::Resume),
            Load => return Some(StartAction::Load),
            Start => {
                return match self.page {
                    Free => self.maps[self.chosen.0]
                        .get(self.chosen.1)
                        .filter(|_| self.free.valid())
                        .map(|map| StartAction::Play(map.path.clone(), self.free)),
                    Roman => Some(StartAction::Campaign(false, self.roman)),
                    World => Some(StartAction::Campaign(true, self.world)),
                    _ => None,
                }
            }
            Pick(i) => match self.page {
                Campaigns => self.go(BUILTINS
                    .get(i)
                    .map_or_else(|| Missions(i - BUILTINS.len()), |&(page, _)| page)),
                Missions(book) => {
                    let mission = self.native[book].missions.get(i).filter(|m| m.unlocked)?;
                    return Some(StartAction::Native(mission.key.clone()));
                }
                _ => {}
            },
            Chapter(i) => {
                self.roman = i;
                self.go(Roman)
            }
            Language => return Some(StartAction::Language),
            Scale => return Some(StartAction::Scale),
            VisualStyle => return Some(StartAction::VisualStyle),
            SetSize(i) => {
                self.resolution = i;
                self.go(Options)
            }
            Participate(i) => self.free.toggle(i),
            Leader(i) => self.free.cycle(i),
            Mode(i) => {
                // Single-player builds skip Gold's second physical mouse.
                self.free.human = (self.free.human != Some(i)).then_some(i);
            }
            Teams => self.free.alliances = (self.free.alliances + 1) % 3,
            Goal => self.free.goal = (self.free.goal + 1) % 3,
            Explore => self.free.explore = !self.free.explore,
            Positions => self.free.shuffle = self.free.shuffle.is_none().then_some(1234),
            Supplies => {
                self.free.stock = match self.free.stock {
                    Stock::Low => Stock::Normal,
                    Stock::Normal => Stock::High,
                    Stock::High => Stock::Low,
                }
            }
            Group(group) => {
                self.picker = Picker {
                    group,
                    ..Picker::default()
                }
            }
            Row(row) => self.select(row),
            Shift(delta) if self.list().is_some() => self.scroll_list(delta),
            Shift(delta) => {
                self.picker.top = self
                    .picker
                    .top
                    .saturating_add_signed(delta)
                    .min(self.entries().len().saturating_sub(12))
            }
            Thumb => {}
            Scroll(delta) => self.select(self.picker.row.saturating_add_signed(delta as isize)),
            Accept if !self.entries().is_empty() => {
                self.chosen = (self.picker.group, self.picker.row);
                self.reset_roster();
                self.go(Free);
            }
            Accept | Disabled => {}
        }
        None
    }
    // Navigation follows the same enabled button list as hit testing.
    // Moving focus never commits a chapter. Escape keeps the old choice.
    fn navigate(&mut self, up: bool) {
        let chapters = self.page == StartScreen::Chapters;
        let mut actions = self
            .buttons()
            .into_iter()
            .map(|b| b.action)
            .filter(|&a| a != Action::Disabled && (!chapters || matches!(a, Action::Chapter(_))))
            .collect::<Vec<_>>();
        if up {
            actions.reverse();
        }
        let current = self
            .keyboard
            .or_else(|| chapters.then_some(Action::Chapter(self.roman)));
        self.keyboard = match actions.iter().position(|&a| Some(a) == current) {
            Some(i) => actions.get(i + 1).copied().or(current),
            None => actions.first().copied(),
        };
    }

    pub fn key(&mut self, key: minifb::Key) -> Option<StartAction> {
        use minifb::Key;
        use StartScreen::*;
        self.pressed = None;
        self.message = None;
        if self.ui.files.is_some() {
            return None;
        }
        if matches!(self.page, Title | Victory { .. }) {
            self.go(Main);
            return None;
        }
        if key == Key::Escape {
            if self.page == Main {
                return Some(StartAction::Quit);
            }
            self.go(self.parent());
        } else if self.list().is_some() {
            match key {
                Key::Up | Key::Down => self.navigate_list(key == Key::Up),
                Key::PageUp => self.scroll_list(-(ROWS as isize)),
                Key::PageDown => self.scroll_list(ROWS as isize),
                Key::Home => self.scroll_list(isize::MIN),
                Key::End => self.scroll_list(isize::MAX),
                Key::Enter | Key::NumPadEnter => {
                    let action = self.keyboard.take()?;
                    return self.apply(action);
                }
                _ => {}
            }
        } else if matches!(self.page, Main | Roman | Chapters) {
            match key {
                Key::Up | Key::Down => self.navigate(key == Key::Up),
                Key::Enter | Key::NumPadEnter => {
                    let action = self.keyboard.take().or(match self.page {
                        Roman => Some(Action::Start),
                        Chapters => Some(Action::Chapter(self.roman)),
                        _ => None,
                    })?;
                    return self.apply(action);
                }
                _ => {}
            }
        } else if self.page == Maps {
            match key {
                Key::Down => return self.apply(Action::Scroll(1)),
                Key::Up => return self.apply(Action::Scroll(-1)),
                Key::Enter | Key::NumPadEnter => return self.apply(Action::Accept),
                _ => {}
            }
        }
        None
    }
    pub fn input(&mut self, point: Option<Point>, left: bool, right: bool) -> Option<StartAction> {
        use StartScreen::*;
        if self.ui.files.is_some() {
            let action = self.ui.files_input(point, left, right);
            if let Some(dialog) = self.ui.files.as_mut() {
                dialog.area.0 = dialog.area.0.min(640 - dialog.area.2);
                dialog.area.1 = dialog.area.1.min(480 - dialog.area.3);
            }
            return action.and_then(|a| self.file(a));
        }
        if left || right || point != self.ui.mouse {
            self.keyboard = None;
        }
        let down = left && !self.ui.left;
        let up = !left && self.ui.left;
        let cancel = right && !self.ui.right;
        self.ui.left = left;
        self.ui.right = right;
        self.ui.mouse = point;
        if right {
            self.pressed = None;
            if cancel && (self.page == Maps || self.list().is_some()) {
                self.go(self.parent());
            }
        } else if down && point.is_some() {
            self.message = None;
            if matches!(self.page, Title | Victory { .. }) {
                self.go(Main);
                return None;
            }
            if self.page == World {
                if let Some(id) = point.and_then(|p| self.atlas.hit(p, self.unlocked[1])) {
                    self.world = id;
                    return None;
                }
            }
            self.pressed = point.and_then(|p| self.hit(p));
        } else if up {
            let action = self.pressed.take()?;
            if point.and_then(|p| self.hit(p)) == Some(action) {
                return self.apply(action);
            }
        }
        if left && self.pressed == Some(Action::Thumb) {
            if let Some((_, y)) = point {
                let range = self.entries().len().saturating_sub(12);
                self.picker.top = scroll_top(y, range);
            }
        }
        None
    }
}

// Gold shows 15 names but MAPSEL configures a 12-row scroll page.
// Preserve its integer division while clamping the last page.
fn scroll_top(y: i32, range: usize) -> usize {
    if range == 0 {
        return 0;
    }
    let pos = (y - 146).clamp(0, 132) as usize;
    (pos * 1000 / (132_000 / range).max(1)).min(range)
}

#[cfg(test)]
mod tests;
