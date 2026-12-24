//! Gold main selection, distribution, tools and their help windows.
//! Geometry is shared by drawing and picking. Bars never capture the pointer.
use super::{panel, InterfaceArt, Point, Rect, H, W};
use crate::logistics::PriorityGroup;
use crate::sim::replay::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum View {
    Main,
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
    Step(usize, bool),
    Reset,
    Info,
    Panel,
}
use Part::*;

pub(super) struct Window {
    pub view: View,
    pub page: usize,
    pub area: Rect,
    pub folded: bool,
    height: i32,
}

impl Window {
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
            Main => 175,
            Goods => 174,
            Tools => 184,
            Help(_) => 183,
        }
    }
    pub fn rect(&self, x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect(self.area.0 + x, self.area.1 + y, w, h)
    }
    fn fold(&mut self) {
        self.folded = !self.folded;
        self.area.3 = if self.folded { 32 } else { self.height };
        self.area.1 = self.area.1.min(H - self.area.3);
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
        if self.option_buttons(&mut add) {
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

#[derive(Default)]
pub(super) struct Settings {
    pub stack: Vec<Window>,
    pressed: Option<(View, Part)>,
    hover: Option<(View, Part)>,
    // CONTROL returns to passive on release until the next EV_ENTER.
    passive: bool,
    pub tip: Option<usize>,
    drag: Point,
    positions: [Option<Point>; 10],
    pub audio: AudioSettings,
    pub request: Option<HostRequest>,
    pub rolled: bool,
}

impl Settings {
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
        }
    }
    fn remove(&mut self, i: usize) {
        let win = self.stack.remove(i);
        self.positions[Self::slot(win.view)] = Some((win.area.0, win.area.1));
        self.clear();
    }
    pub fn dismiss(&mut self) -> bool {
        if self.stack.is_empty() {
            return false;
        }
        self.remove(self.stack.len() - 1);
        true
    }
    pub(super) fn clear(&mut self) {
        self.pressed = None;
        self.hover = None;
        self.passive = false;
        self.tip = None;
    }
    pub fn front_quit(&mut self, art: &InterfaceArt) {
        if let Some(i) = self.stack.iter().position(|w| w.view == Quit) {
            self.remove(i);
        }
        self.toggle(Quit, art);
    }
    pub fn toggle(&mut self, view: View, art: &InterfaceArt) {
        self.clear();
        let slot = Self::slot(view);
        if let Some(i) = self.stack.iter().position(|w| Self::slot(w.view) == slot) {
            if self.stack[i].folded && self.stack[i].view == view {
                let mut win = self.stack.remove(i);
                win.fold();
                self.stack.push(win);
                return;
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
            Goods => (226, 256),
            Tools => (166, 432),
            Help(t) => (
                if t < 2 { 290 } else { 280 },
                33 + 14 * (art.help[t].len() as i32 + 1),
            ),
        };
        let (x, y) = self.positions[slot].unwrap_or((
            (W - w) / 2,
            match view {
                Help(t) if t >= 2 => 20,
                Help(_) => (H - 100) / 2,
                _ => (H - h) / 2,
            },
        ));
        self.stack.push(Window {
            view,
            page: 0,
            area: Rect(x.clamp(0, W - w), y.clamp(0, H - h), w, h),
            height: h,
            folded: false,
        });
    }
    pub fn captured(&self) -> bool {
        self.pressed.is_some()
    }
    pub fn covers(&self, p: Point) -> bool {
        self.stack.iter().any(|win| win.area.contains(p))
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
    // A window can consume a sample without emitting any simulation command.
    pub fn sample(
        &mut self,
        art: &InterfaceArt,
        mouse: Option<Point>,
        click: bool,
        release: bool,
        right: bool,
        left: bool,
    ) -> Option<Option<Command>> {
        let formerly = self.hover;
        let hit = mouse.and_then(|p| {
            if panel(1).contains(p) {
                return Some((Main, Panel, 0));
            }
            let win = self.stack.iter().rev().find(|win| win.area.contains(p))?;
            win.hit(p, art).map(|(part, tip)| (win.view, part, tip))
        });
        self.hover = hit.map(|(view, part, _)| (view, part));
        if formerly != self.hover {
            self.passive = left && !click;
            self.tip = hit.and_then(|(_, _, tip)| (tip != 0).then_some(tip));
        }
        let index = mouse.and_then(|p| self.stack.iter().rposition(|w| w.area.contains(p)));
        if right {
            self.clear();
            if let Some(i) = index {
                self.remove(i);
                return Some(None);
            }
            return None;
        }
        if click {
            if self.hover == Some((Main, Panel)) {
                self.pressed = self.hover;
                return Some(None);
            }
            if let Some(i) = index {
                let win = self.stack.remove(i);
                if let Some((x, y)) = mouse {
                    self.drag = (x - win.area.0, y - win.area.1);
                }
                self.stack.push(win);
                self.pressed = self.hover;
                return Some(None);
            }
        }
        if let Some((view, part)) = self.pressed {
            if part == Title && left {
                if let (Some((x, y)), Some(win)) = (mouse, self.stack.last_mut()) {
                    win.area.0 = (x - self.drag.0).clamp(0, W - win.area.2);
                    win.area.1 = (y - self.drag.1).clamp(0, H - win.area.3);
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
                    self.toggle(Main, art);
                    return Some(None);
                }
                let win = self.stack.last_mut()?;

                match part {
                    Close => {
                        self.dismiss();
                    }
                    Roll => {
                        win.fold();
                        self.rolled = true;
                    }
                    Menu(10) => self.toggle(Options, art),
                    Control(action) => self.option(action, art),
                    Menu(0) => self.toggle(Goods, art),
                    Menu(2) => self.toggle(Tools, art),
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
                    Info => self.toggle(Help(usize::from(view == Tools)), art),
                    _ => {}
                }
            }
            return Some(None);
        }
        index.map(|_| None)
    }
}
