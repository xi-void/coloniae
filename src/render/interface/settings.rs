//! Gold main selection, distribution, tools and their help windows.
//! Geometry is shared by drawing and picking. Bars never capture the pointer.
use super::minimap::{self, Minimap};
use super::{panel, InterfaceArt, Menu as Context, Page, Point, Rect, Resolution};
use crate::logistics::{Manage, PriorityGroup};
use crate::sim::replay::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum View {
    Map,
    Main,
    General,
    Production,
    Buildings,
    Inventory,
    Productivity,
    Military,
    Transport,
    Fleet,
    Trade,
    Vessel,
    PortName,
    Post,
    Mission,
    Goods,
    Tools,
    Help(usize),
    Options,
    Midi,
    Cd,
    Document(usize),
    Quit,
}
use super::options::{AudioSettings, Control, HostRequest};
use View::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Control(Control),
    Close,
    Roll,
    Title,
    Tab(usize),
    Menu(usize),
    Period(usize),
    Metric(usize),
    Product(usize),
    ClearGraph,
    InventoryPage,
    Inspect(usize),
    Step(usize, bool),
    Shift(u8),
    Ship(u8),
    MapButton(minimap::Control),
    MapImage,
    Route(super::trade::Control),
    CloseMission,
    PostButton(super::mail::PostAction),
    Reset,
    Info,
    Panel,
}
use Part::*;

// These four views have fully opaque frames and fixed controls. Save
// only that layer. Live bars, values, tips and the hand are painted later.
#[derive(PartialEq, Eq)]
pub(super) struct PanelState {
    view: View,
    area: Rect,
    page: usize,
    active: bool,
    pressed: Option<(View, Part)>,
    hover: Option<(View, Part)>,
    passive: bool,
}

pub(super) struct Window {
    pub panel: std::cell::RefCell<Option<(PanelState, Vec<u8>)>>,
    pub view: View,
    pub page: usize,
    pub area: Rect,
    pub folded: bool,
    pub height: i32,
    pub ship_controls: u16,
    pub trade: Option<Box<super::trade::Editor>>,
}

impl Window {
    pub fn panel_state(&self, desktop: &Desktop, active: bool) -> Option<PanelState> {
        (!self.folded && matches!(self.view, Main | Goods | Tools | Military)).then_some(
            PanelState {
                view: self.view,
                area: self.area,
                page: self.page,
                active,
                pressed: desktop.pressed,
                hover: desktop.hover,
                passive: desktop.passive,
            },
        )
    }

    pub fn group(&self) -> PriorityGroup {
        if self.view == Tools {
            PriorityGroup::Tools
        } else {
            PriorityGroup::GOODS[self.page]
        }
    }
    pub fn title(&self) -> usize {
        match self.view {
            Options => 155,
            Midi => 188,
            Cd => 181,
            Document(0) => 182,
            Document(_) => 172,
            Quit => 190,
            Map => 157,
            Main => 175,
            General => 185,
            Production => 178,
            Buildings => 142,
            Inventory => 148,
            Productivity => 147,
            Military => 176,
            Transport => 189,
            Fleet | Trade | Vessel | PortName => 187,
            Post => 179,
            Mission => 180,
            Goods => 174,
            Tools => 184,
            Help(_) => 183,
        }
    }
    pub fn rect(&self, x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect(self.area.0 + x, self.area.1 + y, w, h)
    }
    fn fold(&mut self, size: Resolution) {
        self.folded = !self.folded;
        self.area.3 = if self.folded { 32 } else { self.height };
        self.area.1 = self.area.1.min(size.h - self.area.3);
    }
    pub fn bar(&self, row: usize) -> Rect {
        match self.view {
            Tools => self.rect(43, 29 + 28 * row as i32, 80, 16),
            _ => self.rect(53, 84 + 34 * row as i32, 120, 16),
        }
    }
    // Visit controls in Gold construction order. The information and reset
    // buttons overlap the bottom row by a few pixels and take precedence.
    pub fn buttons(&self, art: &InterfaceArt, mut add: impl FnMut(Part, Rect, u8, usize)) {
        if self.folded {
            return;
        }
        if self.view == Map {
            return Minimap::buttons(self, add);
        }
        if let Some(editor) = &self.trade {
            editor.buttons(art, |control, Rect(x, y, w, h)| {
                add(Route(control), self.rect(x, y, w, h), 0, control.tip());
            });
            return;
        }
        if self.option_buttons(&mut add) {
            return;
        }
        if self.view == Post {
            self.post_buttons(add);
            return;
        }
        if self.view == Mission {
            add(CloseMission, self.rect(200, 250, 100, 20), 0, 144);
            return;
        }
        if self.statistics_buttons(art, &mut add) {
            return;
        }
        if self.view == Military {
            // SETDEF pairs are down/up on the left/right.
            for (i, (icon, tip)) in [
                (101, 500),
                (103, 510),
                (105, 512),
                (191, 514),
                (111, 516),
                (109, 517),
                (107, 518),
            ]
            .into_iter()
            .enumerate()
            {
                for (dx, up) in [(0, false), (107, true)] {
                    add(
                        Step(i, up),
                        self.rect(17 + dx, 25 + i as i32 * 32, 26, 26),
                        icon + u8::from(up),
                        tip + usize::from(up && i < 4),
                    );
                }
            }
            add(Info, self.rect(18, 250, 30, 32), 3, 504);
            add(Reset, self.rect(120, 250, 30, 32), 173, 543);
            return;
        }
        if self.view == Transport {
            for i in 0..14 {
                let col = match i % 6 {
                    4 => 2,
                    5 => 1,
                    k => k,
                };
                add(
                    Tab(i),
                    self.rect(20 + col as i32 * 32, 25 + i as i32 * 17, 30, 30),
                    0,
                    0,
                );
            }
            for (i, id) in [197, 15, 16, 198].into_iter().enumerate() {
                add(
                    Shift(i as u8),
                    self.rect(118, 235 + 20 * i as i32, 30, 20),
                    id,
                    261 + i,
                );
            }
            add(Info, self.rect(18, 285, 30, 30), 3, 504);
            add(Reset, self.rect(60, 285, 48, 30), 173, 543);
            return;
        }
        if self.view == Fleet {
            add(Ship(15), self.rect(146, 246, 94, 26), 0, 0);
            add(Ship(14), self.rect(16, 246, 128, 26), 0, 0);
            add(Info, self.rect(18, 190, 30, 32), 3, 504);
            for (i, id) in [84, 85, 86, 87, 89].into_iter().enumerate() {
                add(
                    Ship(i as u8),
                    self.rect(55 + 28 * i as i32 + if i == 4 { 4 } else { 0 }, 194, 28, 24),
                    id,
                    528 + i,
                );
            }
            for (i, (x, y, icon, tip)) in [
                (60, 61, 167, 536),
                (80, 70, 168, 538),
                (80, 90, 163, 539),
                (60, 100, 164, 541),
                (40, 90, 165, 540),
                (40, 70, 166, 537),
                (60, 81, 169, 542),
            ]
            .into_iter()
            .enumerate()
            {
                if self.ship_controls & (1 << i) != 0 {
                    add(Ship(5 + i as u8), self.rect(x, y, 18, 18), icon, tip);
                }
            }
            if self.ship_controls & 128 != 0 {
                add(Ship(12), self.rect(199, 194, 28, 24), 195, 552);
            } else if self.ship_controls & 256 != 0 {
                add(Ship(13), self.rect(199, 194, 28, 24), 160, 534);
            }
            return;
        }
        if self.view == Main {
            for (i, (icon, tip)) in [
                (116, 139),
                (180, 260),
                (119, 184),
                (148, 185),
                (117, 143),
                (114, 142),
                (196, 148),
                (118, 147),
                (115, 140),
                (157, 187),
                (19, 205),
            ]
            .into_iter()
            .enumerate()
            {
                let j = i as i32;
                let r = match i {
                    0..=2 => self.rect(12 + 56 * j, 22, 54, 44),
                    3..=6 => self.rect(12 + 42 * (j - 3), 70, 40, 44),
                    7..=9 => self.rect(12 + 56 * (j - 7), 118, 54, 44),
                    _ => self.rect(12, 183, 166, 32),
                };
                add(Menu(i), r, icon, tip);
            }
            return;
        }
        if matches!(self.view, Help(_)) {
            return;
        }
        let tools = self.view == Tools;
        if !tools {
            for (i, &(icon, title, _)) in art.tabs.iter().enumerate() {
                add(
                    Tab(i),
                    self.rect(11 + 34 * i as i32, 21, 34, 34),
                    icon,
                    title,
                );
            }
        }
        for i in 0..self.group().rows().len() {
            let (x, y, dx, icons, tip) = if tools {
                (15, 25 + 28 * i as i32, 111, art.tools[i], 65536 + 16 + i)
            } else {
                (
                    25,
                    78 + 34 * i as i32,
                    151,
                    [121, 120],
                    art.tabs[self.page].2[i],
                )
            };
            add(Step(i, false), self.rect(x, y, 26, 26), icons[0], tip);
            add(Step(i, true), self.rect(x + dx, y, 26, 26), icons[1], tip);
        }
        add(
            Info,
            if tools {
                self.rect(18, 384, 30, 32)
            } else {
                self.rect(16, 209, 30, 32)
            },
            3,
            504,
        );
        add(
            Reset,
            self.rect(self.area.2 - 48, self.area.3 - 48, 30, 32),
            173,
            543,
        );
    }
    fn statistics_buttons(
        &self,
        art: &InterfaceArt,
        add: &mut impl FnMut(Part, Rect, u8, usize),
    ) -> bool {
        use super::context::{stock_pos, HOUSE, NAMES};
        match self.view {
            General | Production => {
                let general = self.view == General;
                let (x, y, w) = if general {
                    (51, 288, 43)
                } else {
                    (82, 264, 36)
                };
                for i in 0..4 {
                    add(
                        Period(i),
                        self.rect(x + (w + 2) * i as i32, y, w, 28),
                        0,
                        310 + i,
                    );
                }
                if general {
                    for (i, id) in (149..=155).chain([199]).enumerate() {
                        add(
                            Metric(i),
                            self.rect(18 + 27 * i as i32, 250, 26, 30),
                            id,
                            520 + i,
                        );
                    }
                } else {
                    for i in 0..14 {
                        add(
                            Product(i),
                            self.rect(18 + (i % 7) as i32 * 31, 193 + (i / 7) as i32 * 35, 30, 30),
                            0,
                            NAMES + 180 + i,
                        );
                    }
                    add(ClearGraph, self.rect(50, 264, 30, 28), 88, 146);
                }
                add(Info, self.rect(18, self.area.3 - 48, 30, 32), 3, 504);
            }
            Buildings => {
                for (i, &kind) in art.charts.houses.iter().rev().enumerate() {
                    let r = self.rect(
                        18 + (3 - i as i32 / 8) * 40,
                        20 + (i as i32 % 8) * 39,
                        32,
                        32,
                    );
                    add(Inspect(i), r, 0, HOUSE + kind as usize);
                }
                add(Info, self.rect(18, 334, 30, 32), 3, 504);
            }
            Productivity => {
                for (i, &kind) in art.charts.producers.iter().enumerate() {
                    let r = self.rect(
                        15 + (i as i32 / 10) * 110,
                        18 + (i as i32 % 10) * 32,
                        103,
                        32,
                    );
                    add(Inspect(i), r, 0, HOUSE + kind as usize);
                }
            }
            Inventory => {
                add(Info, self.rect(16, 323, 30, 32), 3, 504);
                add(InventoryPage, self.rect(50, 323, 64, 32), 66, 502);
                let mut cell = |i, tip| {
                    let (dx, dy) = stock_pos(i);
                    add(
                        Inspect(i),
                        self.rect(15 + dx, 21 + dy, 28, 40),
                        0,
                        NAMES + tip,
                    );
                };
                if self.page == 0 {
                    for i in 0..art.wares.len() {
                        cell(i, i);
                    }
                } else {
                    for (i, &(key, _)) in art.jobs.iter().enumerate() {
                        cell(i, 120 + key);
                    }
                }
            }
            _ => return false,
        }
        true
    }

    fn hit(&self, p: Point, art: &InterfaceArt) -> Option<(Part, usize)> {
        let w = self.area.2;
        for (part, r) in [
            (Close, self.rect(1, 1, 16, 16)),
            (Roll, self.rect(w - 17, 1, 16, 16)),
            (Title, self.rect(36, 1, w - 71, 20)),
        ] {
            if r.contains(p) {
                return Some((part, 0));
            }
        }
        let mut target = None;
        self.buttons(art, |part, r, _, tip| {
            if r.contains(p) {
                target = Some((part, tip))
            }
        });
        target
    }
}

/// The last entry is in front. Drawing, hit testing, capture and Escape
/// all use this same order. Only the terrain action window is transient.
pub(super) enum Pane {
    Context(Context),
    Settings(Window),
}

impl Pane {
    pub fn area(&self) -> Rect {
        match self {
            Self::Context(m) => m.area,
            Self::Settings(w) => w.area,
        }
    }

    pub fn context(&self) -> Option<&Context> {
        match self {
            Self::Context(m) => Some(m),
            _ => None,
        }
    }

    pub fn settings(&self) -> Option<&Window> {
        match self {
            Self::Settings(w) => Some(w),
            _ => None,
        }
    }

    pub fn modal(&self) -> bool {
        match self {
            Self::Context(m) => matches!(m.page, Page::Destroy(_)),
            Self::Settings(w) => {
                w.view == Quit
                    || w.trade.as_ref().is_some_and(|editor| {
                        editor.page == super::trade::Page::Delete || editor.naming.is_some()
                    })
            }
        }
    }
}

pub(super) struct Graphs {
    pub period: [usize; 2],
    pub metric: usize,
    pub products: u16,
    pub totals: std::cell::RefCell<Option<(u64, crate::logistics::Overview)>>,
}
impl Default for Graphs {
    fn default() -> Self {
        Self {
            period: [1; 2],
            metric: 0,
            products: 1,
            totals: Default::default(),
        }
    }
}

#[derive(Default)]
pub(super) struct Desktop {
    pub size: Resolution,
    pub stack: Vec<Pane>,
    pressed: Option<(View, Part)>,
    hover: Option<(View, Part)>,
    // CONTROL returns to passive on release until the next EV_ENTER.
    passive: bool,
    pub tip: Option<usize>,
    drag: Point,
    positions: [Option<Point>; 24],
    pub minimap: Minimap,
    pub ship: Option<u8>,
    pub route: Option<super::trade::Control>,
    pub graphs: Graphs,
    pub post: super::mail::Post,
    pub audio: AudioSettings,
    pub request: Option<HostRequest>,
    pub rolled: bool,
}

impl Desktop {
    pub fn new(size: Resolution) -> Self {
        Self {
            size,
            ..Self::default()
        }
    }
    fn slot(view: View) -> usize {
        match view {
            Main => 0,
            Goods => 1,
            Tools => 2,
            Help(_) => 3,
            Options => 4,
            Midi => 5,
            Cd => 6,
            Document(0) => 7,
            Document(_) => 8,
            Quit => 9,
            Military => 10,
            Transport => 11,
            Fleet => 12,
            General => 13,
            Production => 14,
            Buildings => 15,
            Inventory => 16,
            Productivity => 17,
            Post => 18,
            Mission => 19,
            Trade => 20,
            Map => 21,
            Vessel => 22,
            PortName => 23,
        }
    }
    pub fn front(&self) -> Option<&Window> {
        self.stack.last()?.settings()
    }

    pub fn modal(&self) -> bool {
        self.stack.last().is_some_and(Pane::modal)
    }

    pub fn hit(&self, p: Point) -> Option<usize> {
        if self.modal() {
            return self
                .stack
                .last()?
                .area()
                .contains(p)
                .then(|| self.stack.len() - 1);
        }
        self.stack.iter().rposition(|w| w.area().contains(p))
    }

    pub fn raise(&mut self, i: usize) {
        self.stack[i..].rotate_left(1);
    }

    pub fn remove(&mut self, i: usize) -> Option<Point> {
        self.clear();
        match self.stack.remove(i) {
            Pane::Context(m) => m.restore,
            Pane::Settings(win) => {
                self.positions[Self::slot(win.view)] = Some((win.area.0, win.area.1));
                None
            }
        }
    }

    pub fn dismiss(&mut self) -> bool {
        if self.stack.is_empty() {
            return false;
        }
        self.remove(self.stack.len() - 1);
        true
    }

    pub fn cancel_press(&mut self) {
        self.clear();
        if let Some(Pane::Context(m)) = self.stack.last_mut() {
            m.pressed = None;
        }
    }

    pub(super) fn clear(&mut self) {
        self.pressed = None;
        self.hover = None;
        self.passive = false;
        self.tip = None;
    }
    pub fn toggle(&mut self, view: View, art: &InterfaceArt) {
        if self.modal() {
            return;
        }
        self.cancel_press();
        let slot = Self::slot(view);
        if let Some(i) = self
            .stack
            .iter()
            .position(|p| p.settings().is_some_and(|w| Self::slot(w.view) == slot))
        {
            if let Pane::Settings(win) = &mut self.stack[i] {
                if win.folded && win.view == view {
                    win.fold(self.size);
                    self.rolled = true;
                    self.raise(i);
                    return;
                }
            }
            self.remove(i);
            if !matches!(view, Help(_)) {
                return;
            }
        }
        let (w, h) = match view {
            Options => (244, 434),
            Midi => (222, 152),
            Cd => (222, 62),
            Document(_) => (440, 400),
            Quit => (240, 100),
            Main => (190, 238),
            Map => self.minimap.size(),
            General => (252, 336),
            Production => (252, 310),
            Buildings => (187, 402),
            Inventory => (167, 370),
            Productivity => (246, 376),
            Military => (168, 298),
            Transport => (166, 333),
            Vessel => (360, 424),
            PortName => (282, 123),
            Fleet => (252, 285),
            Trade => (self.size.w.max(640) - 8, self.size.h.max(480) - 8),
            Post => (252, 284),
            Mission => (500, 300),
            Goods => (226, 256),
            Tools => (166, 432),
            Help(t) => (
                if t < 2 { 290 } else { 280 },
                (33 + 14 * (art.help[t].len() as i32 + 1)).min(self.size.h.max(480)),
            ),
        };
        let (x, y) = self.positions[slot].unwrap_or((
            self.size.w / 2 - w / 2,
            match view {
                Help(t) if t >= 2 => 20,
                Help(_) => (self.size.h - 100) / 2,
                _ => (self.size.h - h) / 2,
            },
        ));
        self.stack.push(Pane::Settings(Window {
            panel: Default::default(),
            view,
            page: if view == Transport { 4 } else { 0 },
            area: Rect(
                x.clamp(0, (self.size.w - w).max(0)),
                y.clamp(0, (self.size.h - h).max(0)),
                w,
                h,
            ),
            height: h,
            ship_controls: 0,
            trade: matches!(view, Trade | Vessel | PortName).then(Box::default),
            folded: false,
        }));
    }
    pub fn captured(&self) -> bool {
        self.pressed.is_some()
    }
    pub fn covers(&self, p: Point) -> bool {
        self.modal() || self.hit(p).is_some()
    }
    pub fn state(&self, view: View, part: Part) -> (bool, bool) {
        let key = Some((view, part));
        let pressed = self.pressed == key;
        let over = self.hover == key;
        (
            pressed && (over || part == Title),
            if pressed {
                !over && part != Title
            } else {
                over && self.pressed.is_none() && !self.passive
            },
        )
    }
    pub fn tip_for(&self, view: View) -> Option<usize> {
        self.tip
            .filter(|_| self.hover.is_some_and(|(v, _)| v == view))
    }

    // Only the topmost hit or its captured control receives the sample.
    pub fn sample(
        &mut self,
        art: &InterfaceArt,
        mouse: Option<Point>,
        index: Option<usize>,
        click: bool,
        release: bool,
        left: bool,
    ) -> Option<Option<Command>> {
        let formerly = self.hover;
        let hit = mouse.and_then(|p| {
            if let Some(i) = index {
                let win = self.stack[i].settings()?;
                if win.view == Map && !win.folded && self.minimap.area(win).contains(p) {
                    return Some((Map, MapImage, 0));
                }
                win.hit(p, art).map(|(part, tip)| (win.view, part, tip))
            } else if !self.modal() && panel(self.size, 0).contains(p) {
                Some((Map, Panel, 208))
            } else if !self.modal() && panel(self.size, 3).contains(p) {
                Some((Post, Panel, 0))
            } else if !self.modal() && panel(self.size, 1).contains(p) {
                Some((Main, Panel, 0))
            } else {
                None
            }
        });
        self.hover = hit.map(|(view, part, _)| (view, part));
        if formerly != self.hover {
            self.passive = left && !click;
            self.tip = hit.and_then(|(_, _, tip)| (tip != 0).then_some(tip));
        }
        if click {
            if matches!(self.hover, Some((Post, PostButton(_)))) {
                self.post.press();
            }
            if matches!(self.hover, Some((Map | Main | Post, Panel))) {
                self.pressed = self.hover;
                return Some(None);
            }
            if let Some(i) = index {
                let rect = self.stack[i].area();
                if let Some((x, y)) = mouse {
                    self.drag = (x - rect.0, y - rect.1);
                    if self.hover == Some((Map, MapImage)) {
                        self.minimap.action = Some(minimap::Action::Jump((x, y)));
                    }
                }
                self.raise(i);
                self.pressed = self.hover;
                return Some(None);
            }
        }
        if let Some((view, part)) = self.pressed {
            if part == Title && (left || release) {
                if let (Some((x, y)), Some(Pane::Settings(win))) = (mouse, self.stack.last_mut()) {
                    win.area.0 = (x - self.drag.0).clamp(0, (self.size.w - win.area.2).max(0));
                    win.area.1 = (y - self.drag.1).clamp(0, (self.size.h - win.area.3).max(0));
                }
            }
            if release {
                self.pressed = None;
                if self.hover != Some((view, part)) {
                    return Some(None);
                }
                self.tip = None;
                self.passive = !matches!(part, Roll | Close | Title);
                if part == Panel {
                    if view == Map {
                        self.minimap.action = Some(minimap::Action::Toggle);
                        return Some(None);
                    }
                    if view == Post {
                        self.post.action = Some(super::mail::PostAction::Toggle);
                        return Some(None);
                    }
                    self.toggle(Main, art);
                    return Some(None);
                }
                let Pane::Settings(win) = self.stack.last_mut()? else {
                    return Some(None);
                };

                match part {
                    Close | CloseMission => {
                        self.dismiss();
                    }
                    Roll => {
                        if view == Map {
                            self.minimap.roll();
                        }
                        win.fold(self.size);
                        self.rolled = true;
                    }
                    Menu(10) => self.toggle(Options, art),
                    Control(action) => self.option(action, art),
                    Menu(0) => self.toggle(Goods, art),
                    Menu(1) => self.toggle(Transport, art),
                    Menu(3) => self.toggle(General, art),
                    Menu(4) => self.toggle(Production, art),
                    Menu(5) => self.toggle(Buildings, art),
                    Menu(6) => self.toggle(Inventory, art),
                    Menu(7) => self.toggle(Productivity, art),
                    Period(i) => self.graphs.period[usize::from(view == Production)] = i,
                    Metric(i) => self.graphs.metric = i,
                    Product(i) => self.graphs.products ^= 1 << i,
                    ClearGraph => self.graphs.products = 0,
                    InventoryPage => win.page ^= 1,
                    Menu(8) => self.toggle(Military, art),
                    Menu(9) => self.toggle(Fleet, art),
                    Menu(2) => self.toggle(Tools, art),
                    MapButton(button) => self.minimap.press(button, win, self.size),
                    Ship(i) => self.ship = Some(i),
                    Route(control) => self.route = Some(control),
                    PostButton(button) => self.post.release(button),
                    Step(i, up) if view == Military => {
                        return Some(Some(Command::Manage(Manage::Military(i as u8, up))))
                    }
                    Shift(i) => {
                        let at = win.page as u8;
                        let dest = match i {
                            0 => 0,
                            1 => at.saturating_sub(1),
                            2 => (at + 1).min(13),
                            _ => 13,
                        };
                        if at != dest {
                            win.page = dest.into();
                            return Some(Some(Command::Manage(Manage::Transport(at, dest))));
                        }
                    }
                    Reset if view == Transport => {
                        return Some(Some(Command::Manage(Manage::ResetTransport)))
                    }
                    Reset if view == Military => {
                        return Some(Some(Command::Manage(Manage::ResetMilitary)))
                    }
                    Tab(i) => win.page = i,
                    Step(i, up) => {
                        return Some(Some(Command::Adjust {
                            player: 0,
                            which: win.group().rows()[i],
                            up,
                        }))
                    }
                    Reset => {
                        return Some(Some(Command::ResetPriorities {
                            player: 0,
                            group: win.group(),
                        }))
                    }
                    Info => self.toggle(
                        Help(match view {
                            Post => 38,
                            Production => 35,
                            General => 36,
                            Buildings => 37,
                            Inventory => 39,
                            Transport => art.help.len() - 3,
                            Military => art.help.len() - 2,
                            Fleet => art.help.len() - 1,
                            _ => usize::from(view == Tools),
                        }),
                        art,
                    ),
                    _ => {}
                }
            }
            return Some(None);
        }
        (index.is_some() || self.modal()).then_some(None)
    }
}

#[test]
fn hit_order_folding_and_confirmation_are_local_to_each_desktop() {
    for size in Resolution::ALL {
        let mut desktop = Desktop::new(size);
        let make = |view, x| {
            Pane::Settings(Window {
                panel: Default::default(),
                view,
                page: 0,
                area: Rect(x, 20, 200, 200),
                height: 200,
                ship_controls: 0,
                trade: None,
                folded: false,
            })
        };
        desktop
            .stack
            .extend([make(Military, 10), make(Transport, 100), make(Goods, 150)]);
        let at = (175, 90);
        let hit = |d: &Desktop| {
            d.hit(at)
                .and_then(|i| d.stack[i].settings())
                .map(|w| w.view)
        };
        assert_eq!(hit(&desktop), Some(Goods));
        desktop.raise(0);
        assert_eq!(hit(&desktop), Some(Military));
        let Pane::Settings(win) = desktop.stack.last_mut().unwrap() else {
            unreachable!()
        };
        win.fold(size);
        assert_eq!(hit(&desktop), Some(Goods));
        assert_eq!(desktop.hit((30, 30)), Some(2));
        desktop.stack.push(make(Quit, 300));
        assert!(desktop.modal());
        assert_eq!(desktop.hit((30, 30)), None);
        assert!(desktop.covers(at));
        assert!(desktop.dismiss());
        assert_eq!(hit(&desktop), Some(Goods));
        desktop.remove(1);
        assert_eq!(hit(&desktop), Some(Transport));
        assert!(desktop.front().unwrap().folded);
    }
}
