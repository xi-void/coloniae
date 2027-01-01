//! Input and view state live entirely in the opt-in shell. The host still
//! owns file validation and launch. The only gameplay output is StartAction.
use super::*;
use crate::assets::visual::Directory;
use library::Library;
use std::time::{Instant, SystemTime};

pub struct CozySave {
    pub slot: usize,
    pub fingerprint: Option<u32>,
    pub serial: u64,
    pub modified: Option<SystemTime>,
    pub map: Option<String>,
    pub title: Vec<u8>,
    pub mission: Option<(bool, u8)>,
    pub tick: u64,
    pub cast: Option<u8>,
    pub image: Option<Vec<u32>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum View {
    Chapters,
    Maps,
    Players,
    Saves,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Choice {
    Campaign,
    Landscape,
    Players,
    Size,
    Control(u8),
    Leader(u8),
    // The global rule has a separate focus target and anchor in each row.
    Teams(Option<u8>),
    Stock,
    Goal,
    Explore,
    Positions,
    Category,
    Order,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Target {
    Back,
    Next,
    Drop(Choice),
    Pick(usize),
    Row(usize),
    Star(usize),
    DetailStar(usize),
    Search,
    Clear,
    Only,
    Sort,
    Reset,
    Thumb,
    Zoom,
    Starts,
    Atlas,
    Rules,
}
use Target::*;

pub(super) struct Popup {
    pub choice: Choice,
    pub rect: Rect,
    pub labels: Vec<(usize, String)>,
    pub cursor: usize,
    pub top: usize,
}

#[derive(Default)]
pub(super) struct Saves {
    pub data: Vec<CozySave>,
    pub visible: Vec<usize>,
    pub selected: Option<usize>,
    pub top: usize,
    pub order: usize,
    pub category: usize,
}
impl Saves {
    pub fn selected_slot(&self) -> Option<usize> {
        self.selected.map(|i| self.data[i].slot)
    }

    pub fn filter(&mut self, keep: Option<usize>) {
        self.visible = (0..self.data.len())
            .filter(|&i| {
                let s = &self.data[i];
                self.category == 0
                    || s.map.is_some() && self.category == if s.mission.is_some() { 1 } else { 2 }
            })
            .collect();
        let data = &self.data;
        match self.order {
            0 => self
                .visible
                .sort_by_key(|&i| std::cmp::Reverse((data[i].modified, data[i].serial))),
            1 => self
                .visible
                .sort_by_key(|&i| (data[i].modified, data[i].serial)),
            _ => self
                .visible
                .sort_by_cached_key(|&i| library::decode(&data[i].title).to_lowercase()),
        }
        let pos = self
            .visible
            .iter()
            .position(|&i| Some(data[i].slot) == keep)
            .unwrap_or(0);
        self.selected = self.visible.get(pos).copied();
        self.top = self
            .top
            .min(pos)
            .max(pos.saturating_sub(4))
            .min(self.visible.len().saturating_sub(5));
    }
}

pub(super) struct Browser {
    pub view: Option<View>,
    pub dirty: bool,
    pub maps: Library,
    pub saves: Saves,
    pub setup: FreeConfig,
    pub nations: [u8; 12],
    pub campaigns: Vec<campaigns::Campaign>,
    pub world: bool,
    pub roman_completed: u16,
    pub chapter_top: [usize; 2],
    pub starts: bool,
    pub zoom: bool,
    pub rules: bool,
    pub popup: Option<Popup>,
    pub focus: Option<Target>,
    pub hover: Option<Target>,
    pub held: Option<Target>,
    pub hits: Vec<(Rect, Target)>,
    pub root: Directory,
    pub sheet: Option<visual::Image>,
    pub artwork: Option<((bool, u8), Option<visual::Image>)>,
    last_click: Option<(usize, Instant)>,
    drag: i32,
    opened_with_mouse: Option<Instant>,
}
impl Browser {
    pub fn new(root: Directory) -> Self {
        Self {
            view: None,
            dirty: true,
            maps: Library::default(),
            saves: Saves::default(),
            setup: FreeConfig::default(),
            nations: [0; 12],
            campaigns: Vec::new(),
            world: false,
            roman_completed: 0,
            chapter_top: [0; 2],
            starts: true,
            zoom: false,
            rules: false,
            popup: None,
            focus: None,
            hover: None,
            held: None,
            hits: Vec::new(),
            root,
            sheet: None,
            artwork: None,
            last_click: None,
            drag: 0,
            opened_with_mouse: None,
        }
    }
    pub fn change(&mut self, view: Option<View>) {
        self.view = view;
        self.opened_with_mouse = None;
        self.dirty = true;
        self.held = None;
        self.hover = None;
        self.focus = None;
        self.popup = None;
        self.zoom = false;
        self.rules = false;
        self.last_click = None;
        self.hits.clear();
    }
    pub fn open(&mut self, menu: &mut Startup, view: View) {
        self.change(Some(view));
        if view == View::Maps {
            self.maps.open(menu);
        }
        if view == View::Chapters {
            self.campaigns = campaigns::discover(&menu.root);
            self.reveal_chapter(menu);
            if self.sheet.is_none() {
                self.sheet =
                    visual::Image::open(&self.root, "menu/chapters.png", &mut 2_000_000).ok()
            }
        }
        if matches!(view, View::Maps | View::Saves) {
            let records = crate::assets::records(&menu.root);
            if let Ok(exe) = records {
                for (id, nation) in self.nations.iter_mut().enumerate() {
                    if let Ok((n, _, _)) = crate::assets::free::cast_record(&exe, id as u8) {
                        *nation = n
                    }
                }
            }
        }
    }
    pub fn chapter(&self, m: &Startup) -> u8 {
        if self.world {
            m.world
        } else {
            m.roman
        }
    }
    pub fn story(&self) -> &campaigns::Campaign {
        &self.campaigns[self.world as usize]
    }
    pub fn total(&self) -> usize {
        self.story().count
    }
    pub fn selectable(&self, m: &Startup) -> u16 {
        m.unlocked[self.world as usize] & self.story().available
    }
    fn reveal_chapter(&mut self, m: &Startup) {
        let n = self.chapter(m) as usize - 1;
        let t = &mut self.chapter_top[self.world as usize];
        *t = (*t).min(n).max(n.saturating_sub(5))
    }
    pub fn prepare(&mut self, m: &Startup) {
        match self.view {
            Some(View::Maps | View::Players) => self.maps.cache(&m.root),
            Some(View::Chapters) => {
                let key = (self.world, self.chapter(m));
                if self.artwork.as_ref().is_none_or(|(id, _)| *id != key) {
                    let name = format!("menu/{}-{:02}.png", self.story().id, key.1);
                    self.artwork = Some((
                        key,
                        visual::Image::open(&self.root, &name, &mut 2_000_000).ok(),
                    ));
                }
            }
            _ => {}
        }
    }
    pub fn allowed(&self, m: &Startup) -> bool {
        match self.view {
            Some(View::Chapters) => self.selectable(m) & (1 << (self.chapter(m) - 1)) != 0,
            Some(View::Maps) => self
                .maps
                .selected
                .is_some_and(|i| self.maps.preview(i).is_some()),
            Some(View::Players) => {
                self.setup.valid()
                    && self.maps.selected.is_some_and(|i| {
                        let map = &self.maps.entries[i];
                        self.maps.preview(i).is_some()
                            && map.valid_starts(if self.setup.randomized() {
                                map.starts.len().max(self.setup.players())
                            } else {
                                self.setup.players()
                            })
                    })
            }
            Some(View::Saves) => self
                .saves
                .selected
                .is_some_and(|i| self.saves.data[i].map.is_some()),
            _ => false,
        }
    }
    fn back(&mut self) {
        if self.popup.take().is_some() {
            return;
        }
        if self.zoom {
            self.zoom = false;
            self.focus = Some(Zoom);
            return;
        }
        if self.rules {
            self.rules = false;
            self.focus = Some(Rules);
            return;
        }
        if self.view == Some(View::Players) {
            let i = self.maps.selected.unwrap();
            self.maps
                .setups
                .insert(self.maps.entries[i].path.clone(), self.setup);
            self.maps.filter(false);
            self.change(Some(View::Maps));
        } else {
            self.change(None)
        }
    }
    fn next(&mut self, m: &mut Startup) -> Option<StartAction> {
        if self.view == Some(View::Maps) {
            self.maps.cache(&m.root)
        }
        if !self.allowed(m) {
            return None;
        }
        match self.view? {
            View::Chapters => return Some(StartAction::Campaign(self.world, self.chapter(m))),
            View::Maps => {
                let map = &self.maps.entries[self.maps.selected?];
                self.setup = self
                    .maps
                    .setups
                    .get(&map.path)
                    .copied()
                    .filter(|s| s.active >> map.players == 0)
                    .unwrap_or_else(|| {
                        let mut cfg = FreeConfig::default();
                        cfg.reset_roster(map.players);
                        cfg
                    });
                self.change(Some(View::Players));
            }
            View::Players => {
                let map = &self.maps.entries[self.maps.selected?];
                self.maps.setups.insert(map.path.clone(), self.setup);
                return Some(StartAction::Play(map.path.clone(), self.setup));
            }
            View::Saves => {
                return Some(StartAction::Slot(
                    self.saves.data[self.saves.selected?].slot,
                ))
            }
        }
        None
    }
    fn choose(&mut self, c: Choice, v: usize, m: &Startup) {
        let f = &mut self.maps.filters;
        let cfg = &mut self.setup;
        match c {
            Choice::Campaign => {
                self.world = self.campaigns[v].world;
                self.reveal_chapter(m);
                self.focus = None;
                return;
            }
            Choice::Landscape => f.biome = v,
            Choice::Players => f.players = v,
            Choice::Size => f.size = v.checked_sub(1).map(|i| self.maps.sizes[i]),
            Choice::Control(slot) => {
                if (cfg.active & (1 << slot) != 0) == (v == 2) {
                    cfg.toggle(slot)
                }
                if v == 0 && slot < 2 {
                    cfg.human = Some(slot)
                } else if cfg.human == Some(slot) {
                    cfg.human = None
                }
            }
            Choice::Leader(slot) => cfg.leaders[slot as usize] = v as u8,
            Choice::Teams(_) => cfg.alliances = v as u8,
            Choice::Stock => cfg.stock = [Stock::Low, Stock::Normal, Stock::High][v],
            Choice::Goal => cfg.goal = v as u8,
            Choice::Explore => cfg.explore = v == 0,
            Choice::Positions => cfg.shuffle = (v == 1).then_some(1234),
            Choice::Category => self.saves.category = v,
            Choice::Order => self.saves.order = v,
        }
        if self.view == Some(View::Maps) {
            self.maps.top = 0;
            self.maps.filter(true)
        }
        if self.view == Some(View::Saves) {
            self.saves.filter(self.saves.selected_slot())
        }
    }
    fn select(&mut self, m: &mut Startup, i: usize) {
        match self.view {
            Some(View::Maps) => self.maps.selected = Some(i),
            Some(View::Chapters) if self.selectable(m) & (1 << i) != 0 => {
                if self.world {
                    m.world = 1 + i as u8
                } else {
                    m.roman = 1 + i as u8
                }
                self.reveal_chapter(m);
            }
            Some(View::Saves) => self.saves.selected = Some(i),
            _ => {}
        }
    }
    fn activate(
        &mut self,
        m: &mut Startup,
        hit: Target,
        point: Option<Point>,
    ) -> Option<StartAction> {
        self.dirty = true;
        m.message = None;
        self.focus = Some(hit);
        if !matches!(hit, Row(_)) {
            self.last_click = None
        }
        match hit {
            Back => self.back(),
            Next => {
                // Both pages put Next in the same place. Consume a stray
                // second release of a double click on Player Setup.
                if point.is_some()
                    && self
                        .opened_with_mouse
                        .take()
                        .is_some_and(|then| then.elapsed() < Duration::from_millis(450))
                {
                    self.focus = None;
                    return None;
                }
                let previous = self.view;
                let action = self.next(m);
                if point.is_some()
                    && previous == Some(View::Maps)
                    && self.view == Some(View::Players)
                {
                    self.opened_with_mouse = Some(Instant::now())
                }
                return action;
            }
            Row(i) => {
                self.select(m, i);
                self.focus = None;
                if point.is_some()
                    && self.last_click.take().is_some_and(|(id, then)| {
                        id == i && then.elapsed() < Duration::from_millis(420)
                    })
                {
                    if self.view == Some(View::Chapters) {
                        self.focus = Some(Next)
                    } else {
                        return self.next(m);
                    }
                } else {
                    self.last_click = Some((i, Instant::now()))
                }
            }
            Drop(c) => {
                let rect = self.hits.iter().find(|(_, id)| *id == hit)?.0;
                let (labels, selected) = self.choices(m, c);
                let cursor = labels
                    .iter()
                    .position(|(id, _)| *id == selected)
                    .unwrap_or(0);
                self.popup = Some(Popup {
                    choice: c,
                    rect,
                    labels,
                    cursor,
                    top: cursor.saturating_sub(8),
                });
            }
            Pick(i) => {
                let p = self.popup.take()?;
                self.focus = Some(Drop(p.choice));
                self.choose(p.choice, p.labels.get(i)?.0, m)
            }
            Only => {
                self.maps.filters.only = !self.maps.filters.only;
                self.maps.filter(true)
            }
            Search => {}
            Clear => {
                self.maps.filters.query.clear();
                self.maps.filter(true);
                self.focus = Some(Search)
            }
            Sort => {
                self.maps.filters.descending = !self.maps.filters.descending;
                self.maps.filter(true)
            }
            Reset => {
                self.maps.filters = Default::default();
                self.maps.filter(true);
                self.focus = None
            }
            Star(i) | DetailStar(i) => {
                if let Err(e) = self.maps.toggle(&m.root, i) {
                    eprintln!("Favourites: {e}");
                    m.message = Some("browser.write_failed")
                }
                if self.view == Some(View::Maps) {
                    self.maps.filter(true)
                }
                self.focus = None
            }
            Starts => self.starts = !self.starts,
            Zoom => {
                self.zoom = !self.zoom;
                self.hover = None
            }
            Rules => {
                self.rules = !self.rules;
                self.hover = None
            }
            Atlas => {
                let (x, y) = point?;
                let Rect(l, t, w, h) = self.hits.iter().find(|(_, a)| *a == Atlas)?.0;
                if let Some(n) = m.atlas.hit(
                    (64 + (x - l) * 512 / w, 30 + (y - t) * 340 / h),
                    self.selectable(m),
                ) {
                    self.select(m, n as usize - 1)
                }
                self.focus = None;
            }
            Thumb => {}
        }
        None
    }
    pub fn scroll(&mut self, delta: isize) {
        self.dirty = true;
        self.last_click = None;
        if let Some(p) = &mut self.popup {
            p.top = p
                .top
                .saturating_add_signed(delta)
                .min(p.labels.len().saturating_sub(9));
            p.cursor = p.cursor.clamp(p.top, (p.top + 8).min(p.labels.len() - 1));
        } else if let Some((top, range)) = self.range() {
            *top = top.saturating_add_signed(delta).min(range)
        }
    }
    fn range(&mut self) -> Option<(&mut usize, usize)> {
        if self.zoom || self.rules {
            return None;
        }
        Some(match self.view? {
            View::Chapters => {
                let range = self.total() - 6;
                (&mut self.chapter_top[self.world as usize], range)
            }
            View::Saves => (
                &mut self.saves.top,
                self.saves.visible.len().saturating_sub(5),
            ),
            View::Maps => (
                &mut self.maps.top,
                self.maps.visible.len().saturating_sub(5),
            ),
            View::Players => return None,
        })
    }
    pub fn input(
        &mut self,
        m: &mut Startup,
        point: Option<Point>,
        left: bool,
        right: bool,
        cancel: bool,
    ) -> Option<StartAction> {
        let down = left && !m.ui.left;
        m.ui.left = left;
        m.ui.right = right;
        let hit = point.and_then(|p| {
            self.hits
                .iter()
                .rev()
                .find(|(rect, _)| rect.contains(p))
                .map(|(_, a)| *a)
        });
        if self.hover != hit {
            self.hover = hit;
            self.dirty = true
        }
        if right {
            self.held = None;
            if cancel {
                self.dirty = true;
                m.message = None;
                self.back()
            }
            return None;
        }
        if down {
            self.dirty = true;
            self.held = hit;
            self.focus = None;
            if self.popup.is_some() && !matches!(hit, Some(Pick(_))) {
                self.popup = None;
                self.held = None;
                return None;
            }
            if hit == Some(Thumb) {
                self.drag = 0
            }
        }
        if self.held == Some(Thumb) && left {
            let (_, y) = point?;
            let Rect(_, t, _, h) = self.hits.iter().find(|(_, a)| *a == Thumb)?.0;
            let rows = if self.view == Some(View::Chapters) {
                6
            } else {
                5
            };
            let (top, range) = self.range()?;
            let len = thumb_height(h, rows, range + rows);
            let d = (h - len).max(1) as usize;
            if down {
                let offset = y - t - (*top * d / range.max(1)) as i32;
                self.drag = if (0..len).contains(&offset) {
                    offset
                } else {
                    len / 2
                }
            }
            let y = (y - t - self.drag).clamp(0, d as i32) as usize;
            let (top, _) = self.range()?;
            let next = (y * range + d / 2) / d;
            if next != *top {
                *top = next;
                self.dirty = true
            }
        }
        if !left {
            let id = self.held.take()?;
            self.dirty = true;
            if Some(id) == hit && id != Thumb {
                return self.activate(m, id, point);
            }
        }
        None
    }
    pub fn text(&mut self, ch: char) {
        if self.view != Some(View::Maps) || self.zoom || self.popup.is_some() || ch.is_control() {
            return;
        }
        if ch == ' ' && self.focus != Some(Search) {
            return;
        }
        self.held = None;
        if ch != '/' || self.focus == Some(Search) {
            let query = &mut self.maps.filters.query;
            if query.chars().count() < 48 {
                query.push(ch);
                self.maps.top = 0;
                self.maps.filter(true)
            }
        }
        self.dirty = true;
        self.focus = Some(Search);
    }
    fn step(&mut self, m: &mut Startup, key: Key) {
        let advance = |pos: usize, len: usize, wrap: bool| match key {
            Key::Home => 0,
            Key::End => len - 1,
            Key::PageUp => pos.saturating_sub(5),
            Key::PageDown => (pos + 5).min(len - 1),
            Key::Left | Key::Up if wrap && pos == 0 => len - 1,
            Key::Left | Key::Up => pos.saturating_sub(1),
            _ if wrap => (pos + 1) % len,
            _ => (pos + 1).min(len - 1),
        };
        let (list, current) = match self.view {
            Some(View::Chapters) => {
                let n = self.chapter(m) as usize - 1;
                let unlocked = self.selectable(m);
                if unlocked == 0 {
                    return;
                }
                let items = (0..self.total())
                    .filter(|&i| unlocked & (1 << i) != 0)
                    .collect::<Vec<_>>();
                let pos = items.iter().position(|&i| i == n).unwrap_or(0);
                self.select(m, items[advance(pos, items.len(), true)]);
                return;
            }
            Some(View::Maps) => (&self.maps.visible, self.maps.selected),
            Some(View::Saves) => (&self.saves.visible, self.saves.selected),
            _ => return,
        };
        let Some(pos) = list.iter().position(|i| Some(*i) == current) else {
            return;
        };
        let pos = advance(pos, list.len(), false);
        self.select(m, list[pos]);
        if let Some((top, _)) = self.range() {
            *top = (*top).min(pos).max(pos.saturating_sub(4))
        }
    }
    pub fn key(&mut self, m: &mut Startup, k: Key) -> Option<StartAction> {
        self.held = None;
        self.last_click = None;
        self.hover = None;
        self.dirty = true;
        m.message = None;
        let enter = matches!(k, Key::Enter | Key::NumPadEnter);
        let up = matches!(k, Key::Up | Key::Left);
        let delta = if up { -1 } else { 1 };
        if k == Key::Escape {
            self.back()
        } else if let Some(p) = &mut self.popup {
            if enter || k == Key::Space {
                let i = p.cursor;
                return self.activate(m, Pick(i), None);
            }
            p.cursor = match k {
                Key::Home => 0,
                Key::End => p.labels.len() - 1,
                Key::PageUp => p.cursor.saturating_sub(8),
                Key::PageDown => (p.cursor + 8).min(p.labels.len() - 1),
                Key::Up | Key::Down | Key::Left | Key::Right => {
                    (p.cursor as isize + delta).rem_euclid(p.labels.len() as isize) as usize
                }
                _ => return None,
            };
            p.top = p.top.min(p.cursor).max(p.cursor.saturating_sub(8))
        } else if self.zoom {
            if enter || k == Key::Space {
                self.back()
            }
        } else if k == Key::Backspace && self.view == Some(View::Maps) {
            self.maps.filters.query.pop();
            self.maps.filter(true);
            self.focus = Some(Search)
        } else if k == Key::Tab
            || matches!(k, Key::Left | Key::Right) && self.view != Some(View::Chapters)
            || self.view == Some(View::Players) && matches!(k, Key::Up | Key::Down)
        {
            let targets = self
                .hits
                .iter()
                .map(|(_, a)| *a)
                .filter(|a| !matches!(a, Thumb | Row(_) | Atlas | Pick(_)))
                .collect::<Vec<_>>();
            if !targets.is_empty() {
                let pos = targets.iter().position(|a| Some(*a) == self.focus);
                self.focus = Some(
                    targets[pos.map_or(0, |i| {
                        (i as isize + delta).rem_euclid(targets.len() as isize) as usize
                    })],
                )
            }
        } else if matches!(
            k,
            Key::Up
                | Key::Down
                | Key::Left
                | Key::Right
                | Key::PageUp
                | Key::PageDown
                | Key::Home
                | Key::End
        ) {
            self.focus = None;
            self.step(m, k)
        } else if enter || k == Key::Space && self.focus != Some(Search) {
            match self.focus {
                Some(Search) => self.focus = None,
                Some(t) => return self.activate(m, t, None),
                None if self.view == Some(View::Maps) => return self.next(m),
                None => self.focus = Some(Next),
            }
        }
        None
    }
}
pub(super) fn thumb_height(h: i32, rows: usize, n: usize) -> i32 {
    (h * rows as i32 / n.max(rows) as i32).max(22)
}

impl View {
    pub fn title(self) -> &'static str {
        match self {
            Self::Chapters => "startup.campaigns",
            Self::Maps => "startup.free",
            Self::Players => "browser.setup",
            Self::Saves => "startup.load",
        }
    }
}
pub(super) const NATIONS: [&str; 4] = [
    "browser.romans",
    "browser.vikings",
    "browser.japanese",
    "browser.nubians",
];
pub(super) const BIOMES: [&str; 3] = [
    "browser.greenland",
    "browser.wasteland",
    "browser.winterland",
];
pub(super) const NUMERALS: [&str; 10] =
    ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];

impl Browser {
    pub fn choices(&self, m: &Startup, which: Choice) -> (Vec<(usize, String)>, usize) {
        use Choice::*;
        let tr = |k: &str| m.ui.art.catalog.utf8(k);
        let labels = |keys: &[&str]| {
            keys.iter()
                .enumerate()
                .map(|(i, k)| (i, tr(k).to_owned()))
                .collect::<Vec<_>>()
        };
        let f = &self.maps.filters;
        let s = &self.setup;
        match which {
            Campaign => (
                self.campaigns
                    .iter()
                    .enumerate()
                    .map(|(i, c)| (i, tr(c.label).to_owned()))
                    .collect(),
                self.world as usize,
            ),
            Landscape => (
                labels(&["browser.landscape", BIOMES[0], BIOMES[1], BIOMES[2]]),
                f.biome,
            ),
            Players => {
                let mut v = labels(&["browser.players"]);
                v.extend((1..=7).map(|i| (i, player_count(&m.ui.art.catalog, i))));
                (v, f.players)
            }
            Size => {
                let mut v = labels(&["browser.size"]);
                v.extend(
                    self.maps
                        .sizes
                        .iter()
                        .enumerate()
                        .map(|(i, d)| (i + 1, library::dimensions(*d))),
                );
                (
                    v,
                    self.maps
                        .sizes
                        .iter()
                        .position(|d| Some(*d) == f.size)
                        .map_or(0, |i| i + 1),
                )
            }
            Control(i) => {
                let mut v = labels(&["browser.you", "browser.computer", "browser.closed"]);
                if i >= 2 {
                    v.remove(0);
                }
                (
                    v,
                    if s.active & (1 << i) == 0 {
                        2
                    } else {
                        usize::from(s.human != Some(i))
                    },
                )
            }
            Leader(i) => {
                let id = s.leaders[i as usize];
                let v = (0..12u8)
                    .filter(|&n| n == id || !s.roster().any(|(_, leader)| leader == n))
                    .map(|n| {
                        let name = library::decode(&m.ui.art.labels[&(65536 + 250 + n as usize)]);
                        (
                            n as usize,
                            format!(
                                "{}  ·  {name}",
                                tr(NATIONS[self.nations[n as usize] as usize])
                            ),
                        )
                    })
                    .collect();
                (v, id as usize)
            }
            Teams(_) => (
                labels(&["browser.solo", "browser.vs_ai", "browser.by_nation"]),
                s.alliances as usize,
            ),
            Goal => (
                labels(&["browser.unlimited", "browser.land", "browser.domination"]),
                s.goal as usize,
            ),
            Explore => (
                labels(&["browser.explore", "browser.revealed"]),
                usize::from(!s.explore),
            ),
            Positions => (
                labels(&["browser.ordered", "browser.random"]),
                usize::from(s.randomized()),
            ),
            Stock => (
                labels(&["browser.low", "browser.normal", "browser.high"]),
                match s.stock {
                    crate::logistics::Stock::Low => 0,
                    crate::logistics::Stock::Normal => 1,
                    crate::logistics::Stock::High => 2,
                },
            ),
            Category => (
                labels(&["browser.all", "startup.campaigns", "startup.free"]),
                self.saves.category,
            ),
            Order => (
                labels(&["browser.newest", "browser.oldest", "browser.name"]),
                self.saves.order,
            ),
        }
    }
}
pub(super) fn player_count(tr: &Catalog, n: usize) -> String {
    tr.utf8(if n == 1 {
        "browser.player"
    } else {
        "browser.count"
    })
    .replace("{count}", &n.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn historical_saves_need_no_picture_to_select_and_sort() {
        let entry = |slot, world, name: &str| CozySave {
            slot,
            fingerprint: None,
            serial: slot as u64 + 1,
            modified: Some(SystemTime::UNIX_EPOCH + Duration::from_secs(slot as u64)),
            map: Some(name.into()),
            title: name.as_bytes().to_vec(),
            mission: world,
            tick: 0,
            cast: None,
            image: None,
        };
        let mut s = Saves {
            data: vec![
                entry(0, None, "North"),
                entry(1, Some((true, 1)), "Europe"),
                entry(2, Some((false, 3)), "Pass"),
            ],
            ..Default::default()
        };
        s.filter(None);
        assert_eq!(s.visible, [2, 1, 0]);
        s.order = 1;
        s.filter(Some(1));
        assert_eq!(s.visible, [0, 1, 2]);
        assert_eq!(s.selected, Some(1));
        s.order = 2;
        s.filter(None);
        assert_eq!(s.visible, [1, 0, 2]);
        s.category = 1;
        s.filter(None);
        assert_eq!(s.visible, [1, 2]);
        s.category = 2;
        s.filter(None);
        assert_eq!(s.visible, [0]);
    }
}
