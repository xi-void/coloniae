//! Local desktop for player zero. Only the returned commands can change a replay.
#[cfg(test)]
mod acceptance;
mod layout;
mod sakura;
pub use layout::UiScale;
mod files;
pub use files::{
    FileAction, FileDialog, FileEntry, FileMode, Interval, AUTO_SLOT, ENTRY_COUNT, SLOT_COUNT,
};
mod paint;
pub use paint::startup::{CozyMenu, CozySave, StartAction, StartScreen, Startup};
mod mail;
mod minimap;
mod options;
mod settings;
mod trade;
use super::{Camera, FlagSprites, Resolution, Surface};
#[cfg(test)]
use super::{HEIGHT, WIDTH};
use crate::assets::InterfaceArt;
use crate::logistics::BuildingKind;
use crate::roads::{Draft, Edit, FlagId, Kind, Network};
use crate::sim::replay::{Command, Replay};
use crate::world::{Direction, Node, Size};
pub use options::{AudioSettings, HostRequest};
use settings::{Desktop, Pane, View};
use std::time::{Duration, Instant};

type Point = (i32, i32);
#[cfg(test)]
const W: i32 = WIDTH as i32;
#[cfg(test)]
const H: i32 = HEIGHT as i32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aid {
    Flag,
    Small,
    Medium,
    Large,
    Mine,
    Harbor,
}

impl Aid {
    pub fn at(net: &Network, n: Node) -> Option<Self> {
        let world = net.base.world;
        if net.queries().owner(n) != Some(0) {
            return None;
        }
        Some(match net.queries().site(n).size {
            Size::None => return None,
            Size::Flag => Self::Flag,
            Size::Small => Self::Small,
            Size::Medium => Self::Medium,
            Size::Large if world.harbor(n) => Self::Harbor,
            Size::Large => Self::Large,
            Size::Mine => Self::Mine,
        })
    }

    pub(super) fn slot(self) -> usize {
        match self {
            Self::Flag => 50,
            Self::Small => 51,
            Self::Medium => 52,
            Self::Large => 53,
            Self::Mine => 54,
            Self::Harbor => 55,
        }
    }
    fn cursor(self) -> usize {
        match self {
            Self::Flag => 40,
            Self::Mine => 41,
            Self::Small => 42,
            Self::Medium => 43,
            Self::Large => 44,
            Self::Harbor => 45,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Rect(i32, i32, i32, i32);
impl Rect {
    fn contains(self, (x, y): Point) -> bool {
        (self.0..self.0 + self.2).contains(&x) && (self.1..self.1 + self.3).contains(&y)
    }
    fn center(self) -> Point {
        (self.0 + self.2 / 2, self.1 + self.3 / 2)
    }
}

fn panel(size: Resolution, i: i32) -> Rect {
    Rect(size.w / 2 - 74 + i * 37, size.h - 36, 37, 34)
}
fn field(size: Resolution, p: Point) -> bool {
    use crate::assets::theme::INSET as D;
    Rect(D, D, size.w - 2 * D, size.h - 2 * D).contains(p)
        && !Rect(size.w / 2 - 118, size.h - 40, 236, 40).contains(p)
        && !((p.0 < D + 96 || p.0 >= size.w - D - 96) && p.1 >= size.h - D - 112)
        && !((p.0 < D + 48 || p.0 >= size.w - D - 48) && p.1 < D + 84)
}

mod context;
use context::{build, Action, Icon, Menu, Page};

// Gold's MOUSE::Read groups presses within 20 timer interrupts at 60 Hz.
// Only guard the just-cancelled flag. Other targets remain live immediately.
#[derive(Default)]
struct OriginClick(Option<(FlagId, Instant)>);

impl OriginClick {
    fn cancel(&mut self, draft: &Draft, hit: Option<FlagId>, now: Instant) -> Option<Command> {
        if hit != Some(draft.from) {
            return None;
        }
        self.0 = Some((draft.from, now));
        Some(build(Edit::Cancel))
    }

    fn consume_repeat(&mut self, flag: Option<FlagId>, now: Instant) -> bool {
        let Some((id, last)) = self.0.take() else {
            return false;
        };
        if flag == Some(id) && now.duration_since(last) < Duration::from_secs(1) / 3 {
            self.0 = Some((id, now));
            return true;
        }
        false
    }
}

/// Window targets follow the UI grid. The Sakura pan cursor instead
/// locks to an exact output pixel, even across a UI scale change.
enum Warp {
    Ui(Point),
    Screen(Point),
}

/// Only a terrain press can acquire scrolling. Preserve the initial small
/// movement when it turns into a drag, otherwise it was just a click.
#[derive(Clone, Copy)]
struct Scroll {
    anchor: Point,
    last: Point,
    dragging: bool,
}
impl Scroll {
    fn new(anchor: Point) -> Self {
        Self {
            anchor,
            last: anchor,
            dragging: false,
        }
    }
    fn motion(&mut self, p: Point) -> Point {
        let dx = p.0 - self.last.0;
        let dy = p.1 - self.last.1;
        if !self.dragging && dx.abs().max(dy.abs()) <= 2 {
            return (0, 0);
        }
        self.dragging = true;
        self.last = p;
        // Gold main viewport, measured with relative DOS motion.
        (dx * 3, dy * 3)
    }
}

/// These controls are painted in tile order, beneath moving actors.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct MapOverlays {
    aid: bool,
    names: bool,
    status: bool,
    label_style: Option<(UiScale, crate::assets::Language)>,
    preview: bool,
    pub(super) omit_helper: Option<Node>,
}

/// Interface state has no tick, RNG, or authority to edit the map.
pub struct Interface {
    layout: layout::Layout,
    pub(super) world_mouse: Option<Point>,
    size: Resolution,
    mask: crate::assets::Shape,
    sakura: Option<sakura::Hud>,
    pub(super) art: InterfaceArt,
    aid: bool,
    house_names: bool,
    house_status: bool,
    back: Option<Node>,
    mouse: Option<Point>,
    left: bool,
    right: bool,
    // Visual capture only. A released toolbar control stays passive until exit.
    panel_press: Option<i32>,
    scroll: Option<Scroll>,
    warp: Option<Warp>,
    origin_click: OriginClick,
    cancel_pending: bool,
    accelerated: bool,
    paused: bool,
    rate: Option<u32>,
    diary_down: Option<bool>,
    winner_closed: bool,
    pub files: Option<FileDialog>,
    desktop: Desktop,
}

impl Interface {
    /// X11 titles need Unicode, while the indexed desktop consumes Gold glyph bytes.
    pub fn host_text(&self, key: &str) -> &str {
        self.art.catalog.utf8(key)
    }
    pub fn new(art: InterfaceArt) -> Self {
        Self::with_resolution(art, Resolution::default())
    }
    pub fn with_resolution(art: InterfaceArt, size: Resolution) -> Self {
        let mask = paint::desktop_mask(&art, size);
        let desktop = Desktop::new(size);
        let layout = layout::Layout::new(size, size, UiScale::Original);
        let sakura = sakura::Hud::new(&art, &layout);
        Self {
            size,
            mask,
            layout,
            sakura,
            world_mouse: None,
            desktop,
            art,
            aid: false,
            house_names: false,
            house_status: false,
            back: None,
            mouse: None,
            left: false,
            right: false,
            panel_press: None,
            scroll: None,
            warp: None,
            origin_click: OriginClick::default(),
            cancel_pending: false,
            accelerated: false,
            paused: false,
            rate: None,
            diary_down: None,
            winner_closed: false,
            files: None,
        }
    }
    fn diary_controls(size: Resolution, won: bool) -> [(Rect, bool); 2] {
        [
            (
                Rect(
                    size.w / 2 - if won { 150 } else { 50 },
                    size.h / 2 + 170,
                    100,
                    20,
                ),
                false,
            ),
            (Rect(size.w / 2 + 50, size.h / 2 + 170, 100, 20), true),
        ]
    }
    pub fn diary_input(
        &mut self,
        point: Option<Point>,
        left: bool,
        right: bool,
        won: bool,
    ) -> Option<bool> {
        let point = self.pointer_position(point);
        let over = Self::diary_controls(self.size, won)
            .into_iter()
            .find(|&(r, g)| (!g || won) && point.is_some_and(|p| r.contains(p)))
            .map(|(_, gate)| gate);
        self.prompt_input(point, left, right, over)
    }
    pub fn show_winner(&self, run: &Replay) -> bool {
        !self.winner_closed && run.campaign().and_then(|c| c.winner()).is_some()
    }
    pub fn close_winner(&mut self) {
        self.winner_closed = true;
        self.diary_down = None;
    }
    fn winner_controls(size: Resolution) -> [(Rect, bool); 2] {
        let (x, y) = (size.w / 2 - 120, size.h / 2 - 120);
        [
            (Rect(x + 50, y + 170, 140, 22), false),
            (Rect(x + 50, y + 194, 140, 22), true),
        ]
    }
    pub fn winner_input(&mut self, point: Option<Point>, left: bool, right: bool) -> Option<bool> {
        let point = self.pointer_position(point);
        let close = Rect(self.size.w / 2 - 119, self.size.h / 2 - 119, 15, 15);
        let over = Self::winner_controls(self.size)
            .into_iter()
            .chain([(close, false)])
            .find(|(r, _)| point.is_some_and(|p| r.contains(p)))
            .map(|(_, end)| end);
        self.prompt_input(point, left, right, over)
    }
    fn prompt_input(
        &mut self,
        point: Option<Point>,
        left: bool,
        right: bool,
        over: Option<bool>,
    ) -> Option<bool> {
        self.desktop.cancel_press();
        self.panel_press = None;
        self.mouse = point;
        self.scroll = None;
        self.warp = None;
        let action = if left && !self.left {
            self.diary_down = over;
            None
        } else if !left && self.left {
            self.diary_down.take().filter(|g| Some(*g) == over)
        } else if right && !self.right {
            Some(false)
        } else {
            None
        };
        self.left = left;
        self.right = right;
        action
    }
    pub fn set_accelerated(&mut self, enabled: bool) {
        self.accelerated = enabled;
    }
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }
    pub fn set_rate(&mut self, rate: u32) {
        self.rate = Some(rate);
        self.set_accelerated(rate > 1);
    }
    /// Hide the preview while a local cancellation waits for a tick, even
    /// when paused. The replay still owns the draft until the command runs.
    pub fn set_cancel_pending(&mut self, pending: bool) {
        self.cancel_pending = pending;
    }
    pub(super) fn visible_draft<'a>(&self, net: &'a Network) -> Option<&'a Draft> {
        net.draft().filter(|_| !self.cancel_pending)
    }
    pub(super) fn invalidate_minimap(&self) {
        self.desktop.minimap.invalidate();
    }

    pub fn sakura_windows(&self) -> bool {
        self.sakura
            .as_ref()
            .is_some_and(|hud| hud.windows.is_some())
    }

    pub fn cancel_pointer(&mut self) {
        self.desktop.cancel_press();
        self.panel_press = None;
        self.diary_down = None;
        if let Some(dialog) = &mut self.files {
            dialog.cancel_press();
        }
        self.scroll = None;
        self.warp = None;
        self.left = false;
        self.right = false;
        self.mouse = None;
        self.world_mouse = None;
    }

    pub fn after_load(&mut self) {
        self.winner_closed = false;
        self.diary_down = None;
        self.back = None;
        self.origin_click = OriginClick::default();
        self.cancel_pending = false;
        let audio = self.desktop.audio;
        self.desktop = Desktop::new(self.size);
        self.desktop.audio = audio;
        self.warp = None;
        self.scroll = None;
        self.left = false;
        self.right = false;
        self.panel_press = None;
    }

    pub fn open_files(&mut self, dialog: FileDialog) {
        self.desktop.cancel_press();
        self.panel_press = None;
        self.scroll = None;
        self.warp = None;
        self.files = Some(dialog.on_screen(self.size));
    }
    // Keep the precise world sample even when multiple world pixels
    // map to the same UI pixel. Modal dialogs also move the pointer.
    fn pointer_position(&mut self, mouse: Option<Point>) -> Option<Point> {
        self.world_mouse = mouse;
        mouse.map(|p| self.layout.point(p))
    }

    pub fn files_input(
        &mut self,
        mouse: Option<Point>,
        left: bool,
        right: bool,
    ) -> Option<FileAction> {
        let mouse = self.pointer_position(mouse);
        let moved = self.mouse != mouse;
        self.mouse = mouse;
        let old = self.left;
        self.left = left;
        let cancel = right && !self.right;
        self.right = right;
        self.scroll = None;
        self.warp = None;
        self.files.as_mut()?.input(mouse, moved, left, old, cancel)
    }

    pub fn toggle_priorities(&mut self) {
        self.desktop.toggle(View::Goods, &self.art);
    }
    pub fn toggle_main(&mut self) {
        self.desktop.toggle(View::Main, &self.art);
    }
    pub fn toggle_aid(&mut self) {
        self.aid = !self.aid;
    }
    fn hovered_node(&self, camera: Camera, net: &Network) -> Option<Node> {
        let p = self
            .mouse
            .filter(|&p| !self.desktop.covers(p) && !self.right)
            .map(|p| self.world_mouse.unwrap_or_else(|| self.layout.screen(p)))
            .filter(|&point| self.map_field(point))?;
        Some(camera.pick(net.base.world, net, p))
    }

    pub(super) fn construction(
        &self,
    ) -> Option<&crate::assets::visual::construction::Construction> {
        self.art.theme.hud.as_ref()?.construction.as_ref()
    }

    pub(super) fn map_overlays(&self, net: &Network, camera: Camera) -> MapOverlays {
        let preview = self.visible_draft(net).is_some();
        // The highlight already includes the full helper. Invalidate the
        // cached object pass only when the node to leave out changes.
        let omit_helper = if self.aid && !preview && self.construction().is_some() {
            self.hovered_node(camera, net)
                .filter(|&n| Aid::at(net, n).is_some())
        } else {
            None
        };
        MapOverlays {
            aid: self.aid,
            names: self.house_names,
            status: self.house_status,
            label_style: (self.house_names || self.house_status)
                .then(|| (self.ui_scale(), self.language())),
            preview,
            omit_helper,
        }
    }

    pub fn aid_visible(&self) -> bool {
        self.aid
    }

    fn goto(&mut self, run: &Replay, camera: &mut Camera, node: Node) {
        let current = camera.selected(run.world(), run.network());
        if current != node {
            self.back = Some(current);
        }
        *camera = Camera::at_site(run.world(), run.network(), node)
            .with_resolution(self.layout.world)
            .with_zoom(camera.zoom());
        // GAMEWIN::ID_GOTO targets the grid origin. DrawObjects adds a
        // half cell, plus the odd-row offset, when painting the object.
        let shift = (1 + (node.y & 1)) * (super::camera::STEP_X / 2);
        camera.pan(run.world(), -shift, 0);
    }

    /// DESKTOP::Key reserves these keys even when pause inhibits the action.
    pub fn map_key(
        &mut self,
        key: minifb::Key,
        paused: bool,
        run: &Replay,
        camera: &mut Camera,
    ) -> bool {
        use minifb::Key;
        if !matches!(
            key,
            Key::C | Key::S | Key::H | Key::B | Key::L | Key::NumPad5
        ) {
            return false;
        }
        if !paused {
            match key {
                Key::L | Key::NumPad5 => self.toggle_map(run),
                Key::C => self.house_names = !self.house_names,
                Key::S => self.house_status = !self.house_status,
                Key::H => {
                    if let Some(depot) = run.logistics().and_then(|l| l.depots().next()) {
                        self.goto(run, camera, depot.position);
                    }
                }
                Key::B => {
                    if let Some(node) = self.back {
                        self.goto(run, camera, node);
                    }
                }
                _ => unreachable!(),
            }
        }
        true
    }
    fn menu(&self) -> Option<&Menu> {
        self.desktop.stack.iter().rev().find_map(Pane::context)
    }
    fn activity(&self) -> Option<usize> {
        self.desktop
            .stack
            .iter()
            .position(|w| w.context().is_some_and(Menu::is_activity))
    }
    pub fn selection(&self) -> Option<Node> {
        self.menu().map(|m| m.node)
    }
    pub fn confirmation_open(&self) -> bool {
        self.desktop.modal()
    }
    pub fn dismiss(&mut self) -> bool {
        if self.back_trade() {
            return true;
        }
        let Some(i) = self.desktop.stack.len().checked_sub(1) else {
            return false;
        };
        self.warp = self.desktop.remove(i).map(Warp::Ui);
        true
    }

    /// The activity menu follows the terrain selection. Inspections have
    /// independent lifetimes, even when opened from the same screen point.
    fn inspect(&mut self, run: &Replay, n: Node, p: Point) {
        self.warp = None;
        if let Some(i) = self.activity() {
            let same = self.desktop.stack[i].context().is_some_and(|m| m.node == n);
            self.desktop.remove(i);
            if same {
                return;
            }
        }
        if let Some(Pane::Context(m)) = self.desktop.stack.iter_mut().find(|pane| {
            pane.context()
                .is_some_and(|m| m.node == n && !matches!(m.page, Page::Watch(..)))
        }) {
            if m.folded {
                m.fold();
                self.desktop.rolled = true;
            }
            return;
        }
        if let Some(m) = Menu::open(self.size, run, &self.art, n, p) {
            self.desktop.cancel_press();
            self.desktop.stack.push(Pane::Context(m));
        }
    }

    /// Refresh live inspections even when a file dialog or diary owns input.
    pub fn refresh_windows(&mut self, run: &Replay) {
        self.refresh_target(run, None);
    }

    fn refresh_target(&mut self, run: &Replay, target: Option<usize>) -> bool {
        self.refresh_post(run);
        let mut removed_target = false;
        let mut index = 0;
        self.desktop.stack.retain_mut(|w| {
            let valid = match w {
                Pane::Context(m) => m.refresh(run, &self.art),
                Pane::Settings(win) if win.view == View::Fleet => {
                    win.ship_controls = 0;
                    if let Some(c) = run.campaign() {
                        if let Some(ship) = c.ships().get(win.page) {
                            if ship.expedition && !c.recalling(win.page) {
                                win.ship_controls = 128 | (u16::from(ship.landed()) << 6);
                                for (i, dest) in
                                    c.courses(run.network(), win.page).iter().enumerate()
                                {
                                    if dest.is_some() {
                                        win.ship_controls |= 1 << i;
                                    }
                                }
                            } else {
                                win.ship_controls = 256;
                            }
                        }
                    }
                    true
                }
                Pane::Settings(win) => {
                    if let Some(e) = win.trade.as_mut() {
                        e.paused = self.paused;
                        e.refresh(run);
                        win.view != View::PortName || e.naming.is_some()
                    } else {
                        true
                    }
                }
            };
            removed_target |= !valid && Some(index) == target;
            index += 1;
            valid
        });
        removed_target
    }

    /// Consume each request exactly once, including a rejected X11 warp.
    pub fn reposition_pointer(&mut self, move_to: impl FnOnce(Point) -> bool) {
        if self.right {
            return;
        }
        if let Some(target) = self.warp.take() {
            let world = match target {
                Warp::Ui(p) => self.layout.screen(p),
                Warp::Screen(p) => p,
            };
            if move_to(world) {
                self.world_mouse = Some(world);
                self.mouse = Some(self.layout.point(world));
            }
        } else if let Some(Pane::Context(menu)) = self.desktop.stack.last_mut() {
            if let Some(target) = menu.focus.take() {
                let world = self.layout.screen(target);
                if move_to(world) {
                    menu.restore = self.mouse;
                    self.world_mouse = Some(world);
                    self.mouse = Some(self.layout.point(world));
                }
            }
        }
    }

    fn ship_action(&mut self, run: &Replay, camera: &mut Camera, button: u8) -> Option<Command> {
        use crate::logistics::campaign::Order;
        let ships = run.campaign()?.ships();
        let page = &mut self
            .desktop
            .stack
            .iter_mut()
            .find_map(|p| match p {
                Pane::Settings(w) if w.view == View::Fleet => Some(w),
                _ => None,
            })?
            .page;
        if button == 15 && ships.get(*page).is_some() {
            let ship = *page;
            self.open_vessel(run, ship);
            return None;
        }
        if button == 14 {
            let ship = *page;
            self.open_trade(run, None, Some(ship));
            return None;
        }
        let last = ships.len().checked_sub(1)?;
        let ship = ships.get(*page)?;
        let index = u16::try_from(*page).ok()?;
        match button {
            0 => *page = 0,
            1 => *page = page.saturating_sub(1),
            2 => *page = (*page + 1).min(last),
            3 => *page = last,
            4 => {
                *camera = Camera::at_site(run.world(), run.network(), ship.position())
                    .with_resolution(self.layout.world)
                    .with_zoom(camera.zoom())
            }
            5..=10 if ship.expedition && !ship.sailing() => {
                return Some(Command::Campaign(Order::Explore(
                    index,
                    Direction::ALL[usize::from(button - 5)],
                )))
            }
            11 if ship.landed() => return Some(Command::Campaign(Order::Land(index))),
            12 => return Some(Command::Campaign(Order::Recall(index))),
            13 => {
                let f = run.campaign()?.ship_port(*page)?;
                self.goto(run, camera, run.logistics()?.building(f)?.position);
            }
            _ => {}
        }
        None
    }

    /// Keep the exact native pixel for the alpha-tested HUD. Gold's
    /// hit rectangles and the four control targets live on the UI grid.
    fn map_field(&self, point: Point) -> bool {
        let p = self.layout.point(point);
        match &self.sakura {
            None => field(self.size, p),
            Some(hud) => {
                self.layout.world.contains(point)
                    && !(0..4).any(|i| panel(self.size, i).contains(p))
                    && !hud.covers(point)
            }
        }
    }

    fn view_open(&self, view: View) -> bool {
        self.desktop
            .stack
            .iter()
            .any(|pane| pane.settings().is_some_and(|w| w.view == view && !w.folded))
    }

    /// Wheel input belongs to the topmost control, including folded windows.
    pub fn zoom_target(&self, point: Point, run: &Replay) -> bool {
        let p = self.layout.point(point);
        !self.left
            && !self.right
            && self.files.is_none()
            && !self.naming()
            && !self.show_winner(run)
            && !self.desktop.modal()
            && self.map_field(point)
            && !self.desktop.covers(p)
    }

    fn panel_at_mouse(&self) -> Option<i32> {
        let p = self.mouse?;
        (0..4)
            .find(|&i| panel(self.size, i).contains(p))
            .filter(|_| !self.desktop.covers(p))
    }

    /// Sample both buttons independently. A drag into a button cannot arm it.
    pub fn input(
        &mut self,
        run: &Replay,
        camera: &mut Camera,
        flags: &FlagSprites,
        mouse: Option<Point>,
        left: bool,
        right: bool,
    ) -> Option<Command> {
        let world_mouse = mouse;
        let mouse = self.pointer_position(mouse);
        let click = left && !self.left;
        let release = !left && self.left;
        let right_edge = right && !self.right;
        let releasing = self.right && !right;
        self.left = left;
        self.right = right;
        let moved = self.mouse != mouse;
        if let Some(Pane::Context(m)) = self.desktop.stack.last_mut() {
            m.focus = None;
        }
        // Do not click through a panel invalidated on this very sample.
        let old_target = if click || right_edge {
            mouse.and_then(|p| self.desktop.hit(p))
        } else {
            None
        };
        let was_modal = self.desktop.modal();
        if self.refresh_target(run, old_target) || (was_modal && !self.desktop.modal()) {
            self.desktop.cancel_press();
            self.panel_press = None;
            self.mouse = mouse;
            return None;
        }
        let hit = mouse.and_then(|p| self.desktop.hit(p));
        if right_edge {
            self.mouse = mouse;
            self.panel_press = None;
            self.desktop.cancel_press();
            if let Some(i) = hit {
                if i + 1 == self.desktop.stack.len() && self.back_trade() {
                    return None;
                }
                self.warp = self.desktop.remove(i).map(Warp::Ui);
            } else if !self.desktop.modal() {
                self.scroll = world_mouse.filter(|&p| self.map_field(p)).map(Scroll::new);
            }
            return None;
        }
        if right || releasing {
            if let Some(scroll) = &mut self.scroll {
                if right {
                    if let Some(p) = world_mouse {
                        let (dx, dy) = scroll.motion(p);
                        camera.pan_screen(run.world(), dx, dy);
                    }
                }
                self.mouse = Some(self.layout.point(scroll.anchor));
            }
            if releasing {
                let scroll = self.scroll.take();
                if self.warp.is_none() {
                    self.warp = match scroll {
                        Some(s) if self.sakura_windows() => Some(Warp::Screen(s.anchor)),
                        _ => self.mouse.map(Warp::Ui),
                    };
                }
            }
            return None;
        }
        self.mouse = mouse;
        if click {
            self.panel_press = self.panel_at_mouse();
        } else if !left && self.panel_press.is_some() && self.panel_press != self.panel_at_mouse() {
            self.panel_press = None;
        }
        // A left press owns its release, including drags across another
        // panel. Never retarget a settings control to the context below it.
        let captured = self
            .desktop
            .stack
            .last()
            .and_then(Pane::context)
            .is_some_and(|m| m.pressed.is_some());
        let target = hit.filter(|&i| matches!(self.desktop.stack[i], Pane::Context(_)));
        if captured || (target.is_some() && !self.desktop.captured()) {
            self.desktop.clear();
            if click {
                self.desktop.raise(target?);
            }
            let i = if captured || click {
                self.desktop.stack.len() - 1
            } else {
                target?
            };
            let views = self
                .desktop
                .stack
                .iter()
                .filter(|w| {
                    w.context()
                        .is_some_and(|m| matches!(m.page, Page::Watch(..)))
                })
                .count();
            let Pane::Context(m) = &mut self.desktop.stack[i] else {
                unreachable!()
            };
            m.hover |= moved || click;
            match m.sample(mouse, click, release)? {
                Action::Disabled | Action::Move => {}
                // Keep the per-window switch in phase with commands
                // accepted by the host, including across pause and resume.
                Action::SelectAll(..)
                | Action::Stay(Command::Manage(crate::logistics::Manage::Storage(..)))
                    if self.paused => {}
                Action::Stay(cmd) => return Some(cmd),
                Action::SelectAll(flag, workers) => {
                    m.all_on = !m.all_on;
                    return Some(Command::Manage(crate::logistics::Manage::SetStoragePage(
                        flag, workers, m.mode, m.all_on,
                    )));
                }
                Action::Observe => {
                    if views >= 2 {
                        self.dismiss();
                        return None;
                    }
                    m.area.0 = if views == 0 { 0 } else { self.size.w - 262 };
                    m.area.1 = 0;
                    m.change(run, &self.art, Page::Watch(0, 1));
                    if run.network().queries().object(m.node) != 0x4000 {
                        m.follow_next(run);
                    }
                }
                Action::Follow => m.follow_next(run),
                Action::RenameHarbor => {
                    let port = m.node;
                    self.rename_harbor(run, port);
                }
                Action::HouseLabels => {
                    let show = !(self.house_names || self.house_status);
                    self.house_names = show;
                    self.house_status = show;
                    self.dismiss();
                }
                Action::Mode(mode) => {
                    m.mode = mode;
                    m.change(run, &self.art, m.page);
                }
                Action::Count(n) => {
                    m.strength = n;
                    m.change(run, &self.art, m.page);
                }
                Action::Strong(strong) => {
                    m.strong = strong;
                    m.change(run, &self.art, m.page);
                }
                Action::Confirm(n, remove) => {
                    // A flag's demolition button can outlive its building
                    // while held. Never retarget that release to a lost post.
                    if run.can_demolish(n) {
                        m.ask(run, &self.art, n, remove, mouse?);
                    } else {
                        self.dismiss();
                    }
                }
                Action::Page(page) => m.change(run, &self.art, page),
                Action::Help(id) => self.desktop.toggle(View::Help(id + 2), &self.art),
                Action::Roll => {
                    m.fold();
                    self.desktop.rolled = true;
                }
                Action::Close => {
                    self.dismiss();
                }
                Action::Goto(n) => {
                    let close = m.page == Page::Display;
                    self.goto(run, camera, n);
                    if close {
                        self.dismiss();
                    }
                }
                Action::Issue(command) => {
                    let valid = match command {
                        Command::Build {
                            edit: Edit::Finish, ..
                        } => run.network().draft().is_some_and(|d| d.tip() == m.node),
                        Command::Found { kind, at, .. } => run
                            .logistics()
                            .is_some_and(|l| l.plan_site(run.network(), 0, at, kind).is_ok()),
                        _ => true,
                    };
                    self.dismiss();
                    return valid.then_some(command);
                }
            }
            return None;
        }
        if let Some(action) = self
            .desktop
            .sample(&self.art, mouse, hit, click, release, left)
        {
            if let Some(action) = self.desktop.minimap.action.take() {
                match action {
                    minimap::Action::Toggle => self.toggle_map(run),
                    minimap::Action::Jump(p) => {
                        // MAPWIN forwards ID_GOTO directly. It does not
                        // replace the desktop's B-key return location.
                        let area = self.desktop.minimap.area(self.desktop.front()?);
                        let node = minimap::Minimap::node(run.world(), area, p);
                        // Center the sampled node itself, including odd-row
                        // stagger and live grading, at either map seam.
                        *camera = Camera::at_site(run.world(), run.network(), node)
                            .with_resolution(self.layout.world)
                            .with_zoom(camera.zoom());
                    }
                }
                return None;
            }
            if let Some(button) = self.desktop.post.action.take() {
                return self.post_action(button, run, camera, self.paused);
            }
            if let Some(i) = self.desktop.ship.take() {
                return self.ship_action(run, camera, i);
            }
            if let Some(control) = self.desktop.route.take() {
                return self.route_action(run, camera, control);
            }
            return action;
        }
        let p = mouse?;
        if !click {
            return None;
        }
        if panel(self.size, 2).contains(p) {
            self.toggle_aid();
            return None;
        }
        if !self.map_field(world_mouse?) {
            return None;
        }
        let world = run.world();
        let net = run.network();
        let context = p;
        let p = world_mouse?;
        let mut n = camera.pick(world, net, p);
        let drafting = net.draft().is_some();
        if drafting && self.cancel_pending {
            return None;
        }
        if let Some(l) = run.logistics() {
            // Sprites extend above their nodes. Preserve exact base selections,
            // then check opaque foreground runs in a bounded neighborhood.
            let hit = |node, shape: &crate::assets::Shape| {
                let (x, y) = camera.screen(world, net, node);
                let (dx, dy) = camera.relative(world, (p.0 - x, p.1 - y));
                shape
                    .at_zoom(camera.zoom())
                    .iter()
                    .any(|r| r.y == dy && (r.x..r.x + r.len as i32).contains(&dx))
            };
            let hq = l.depot().position;
            if net.flag_at(n).is_none()
                && (drafting || (l.building_at(n).is_none() && (!l.has_headquarters() || n != hq)))
            {
                let sw = world.neighbour(n, Direction::SouthWest);
                let se = world.neighbour(n, Direction::SouthEast);
                let south = world.neighbour(sw, Direction::SouthEast);
                let foreground = [south, se, sw].into_iter().find(|&node| {
                    if let Some(id) = net.flag_at(node) {
                        let landing = net.flag(id).unwrap().flag.landing;
                        let phase = run.simulation().animation().wrapping_add(id.phase());
                        return hit(
                            node,
                            flags.frames(landing, net.state.improved_flag(node), phase)[1],
                        );
                    }
                    // A flag's cloth can lie over the next terrain row.
                    // Buildings must not redirect road waypoints.
                    if drafting {
                        return false;
                    }
                    if let Some(b) = l.building_at(node) {
                        let slot = match b.stage {
                            crate::logistics::Stage::Ready => 250 + 5 * l.picture(b.kind),
                            crate::logistics::Stage::Leveling => 450,
                            crate::logistics::Stage::Construction => 455,
                        };
                        return flags.map_shape(slot).is_some_and(|s| hit(node, s));
                    }
                    false
                });
                if let Some(node) = foreground {
                    n = node;
                } else if !drafting
                    && l.has_headquarters()
                    && flags.shape(250).is_some_and(|s| hit(hq, s))
                {
                    n = hq;
                }
            }
        }
        if let Some(draft) = net.draft() {
            if n != draft.tip() || net.flag_at(n) == Some(draft.from) {
                if let Some(i) = self.activity() {
                    self.desktop.remove(i);
                }
            }
            // Test the resolved flag before the empty tip, one-step back
            // arrow or distant path can reinterpret the same click.
            if let Some(cancel) = self
                .origin_click
                .cancel(draft, net.flag_at(n), Instant::now())
            {
                self.warp = None;
                return Some(cancel);
            }
            if n != draft.tip() {
                if let Some(d) = Direction::ALL
                    .into_iter()
                    .find(|&d| world.neighbour(draft.tip(), d) == n)
                {
                    net.preview_step(0, d).ok()?;
                    return Some(build(Edit::Step(d)));
                }
                return Some(Command::RoadTo { player: 0, at: n });
            }
        } else if self
            .origin_click
            .consume_repeat(net.flag_at(n), Instant::now())
        {
            return None;
        }
        // FindUnder tests buildings first, then the selected node and
        // its ring, starting at the western neighbor.
        if !drafting && net.queries().object(n) & 0xc000 != 0x4000 {
            if let Some(c) = run.campaign().filter(|c| !c.ships().is_empty()) {
                let ring = [
                    Direction::West,
                    Direction::NorthWest,
                    Direction::NorthEast,
                    Direction::East,
                    Direction::SouthEast,
                    Direction::SouthWest,
                ];
                if let Some(i) = std::iter::once(n)
                    .chain(ring.map(|d| world.neighbour(n, d)))
                    .find_map(|at| c.ships().iter().position(|v| v.position() == at))
                {
                    self.open_vessel(run, i);
                    return None;
                }
            }
        }
        self.inspect(run, n, context);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roads::{Change, Step};
    use crate::world::{Ground, Layer, World, WorldRules};

    fn rules(ground: Ground) -> WorldRules {
        WorldRules {
            grounds: [ground; 23],
            decor_blocks: [false; 55],
            decor_removable: [false; 55],
        }
    }
    #[test]
    fn aid_tracks_live_queries_owner_harbor_and_slope() {
        let mut world = World::new(32, 32).unwrap();
        let n = Node::default();
        let marker = |world: &World, ground| Aid::at(&Network::new(world, &rules(ground)), n);
        use Ground::*;
        assert_eq!(marker(&world, Meadow), None);
        world = world.with_fixture_owner(0).unwrap();
        assert_eq!(marker(&world, Meadow), Some(Aid::Large));
        assert_eq!(marker(&world, Mountain1), Some(Aid::Mine));
        assert_eq!(marker(&world, Water), None);
        world.plane_mut(Layer::Lower)[0] = 64;
        assert_eq!(marker(&world, Meadow), Some(Aid::Harbor));
        world.plane_mut(Layer::Roads)[31] = 1;
        assert_eq!(marker(&world, Meadow), Some(Aid::Medium));
        world.plane_mut(Layer::Height)[30] = 3;
        assert_eq!(marker(&world, Meadow), Some(Aid::Small));
        world.plane_mut(Layer::Height)[31] = 4;
        assert_eq!(marker(&world, Meadow), Some(Aid::Flag));
        world.plane_mut(Layer::ObjectHigh)[0] = 0xc4;
        assert_eq!(marker(&world, Meadow), None);
        for (marker, site, hover) in [
            (Aid::Flag, 50, 40),
            (Aid::Small, 51, 42),
            (Aid::Medium, 52, 43),
            (Aid::Large, 53, 44),
            (Aid::Mine, 54, 41),
            (Aid::Harbor, 55, 45),
        ] {
            assert_eq!((marker.slot(), marker.cursor()), (site, hover));
        }
    }

    #[test]
    fn cancellation_guard_is_local_to_one_flag_and_one_click_burst() {
        let w = World::new(32, 32).unwrap().with_fixture_owner(0).unwrap();
        let rules = rules(Ground::Meadow);
        let mut net = Network::new(&w, &rules);
        let mut place = |x| {
            let Change::Placed(id) = net.apply(0, Edit::Place(Node { x, y: 0 })).unwrap() else {
                panic!()
            };
            id
        };
        let from = place(0);
        let other = place(3);
        let t = Instant::now();
        let pristine = net.state.clone();
        let mut guard = OriginClick::default();
        for count in 0..=2 {
            net.apply(0, Edit::Begin(from, Kind::Land)).unwrap();
            for _ in 0..count {
                net.apply(0, Edit::Step(Direction::East)).unwrap();
            }
            let draft = net.draft().unwrap();
            assert_eq!(guard.cancel(draft, Some(other), t), None);
            assert_eq!(guard.cancel(draft, None, t), None);
            assert_eq!(
                guard.cancel(draft, Some(from), t),
                Some(build(Edit::Cancel))
            );
            assert_eq!(net.apply(0, Edit::Cancel), Ok(Change::Cancelled));
            assert_eq!(net.state, pristine);
        }
        let at = |ms| t + Duration::from_millis(ms);
        assert!(guard.consume_repeat(Some(from), at(100)));
        assert!(guard.consume_repeat(Some(from), at(400)));
        assert!(!guard.consume_repeat(Some(from), at(734)));
        let mut guard = OriginClick(Some((from, t)));
        assert!(!guard.consume_repeat(Some(other), at(50)));
        assert!(!guard.consume_repeat(Some(from), at(60)));
    }

    #[test]
    fn drag_dead_zone_preserves_motion_and_anchor() {
        let mut s = Scroll::new((17, 83));
        for p in [(18, 82), (19, 81), (16, 83)] {
            assert_eq!(s.motion(p), (0, 0));
        }
        assert!(!s.dragging);
        assert_eq!(s.motion((52, 97)), (105, 42));
        assert_eq!(s.motion((62, 102)), (30, 15));
        assert_eq!(s.motion((61, 103)), (-3, 3));
        assert_eq!(s.motion((61, 103)), (0, 0));
        assert_eq!(s.anchor, (17, 83));
    }

    #[test]
    fn road_preview_and_demolition_share_the_site_query() {
        use Direction::*;
        let w = World::new(32, 32).unwrap().with_fixture_owner(0).unwrap();
        let rules = rules(Ground::Meadow);
        let mut net = Network::new(&w, &rules);
        let n = Node::default();
        let mid = Node { x: 2, y: 0 };
        let Change::Placed(id) = net.apply(0, Edit::Place(n)).unwrap() else {
            panic!()
        };
        assert_eq!(Aid::at(&net, n), None);
        net.apply(0, Edit::Begin(id, Kind::Land)).unwrap();
        for _ in 0..4 {
            let old = net.state.clone();
            assert_eq!(net.preview_step(0, East), Ok(Step::Extend));
            assert_eq!(net.state, old);
            net.apply(0, Edit::Step(East)).unwrap();
            assert_eq!(net.preview_step(0, West), Ok(Step::Back));
        }
        let Change::Built { road, .. } = net.apply(0, Edit::Finish).unwrap() else {
            panic!()
        };
        assert_eq!(Aid::at(&net, mid), Some(Aid::Flag));
        net.apply(0, Edit::RemoveRoad(road)).unwrap();
        assert_eq!(Aid::at(&net, mid), Some(Aid::Large));
        net.apply(0, Edit::RemoveFlag(id)).unwrap();
        assert_eq!(Aid::at(&net, n), Some(Aid::Large));
    }

    #[test]
    fn pick_follows_wrapped_height_and_live_grading() {
        let mut w = World::new(32, 32).unwrap();
        w.plane_mut(Layer::Height)[0] = 0x82;
        let rules = rules(Ground::Meadow);
        let mut net = Network::new(&w, &rules);
        let c = Camera::at(&w, Node { x: 31, y: 31 });
        let n = Node::default();
        assert_eq!(c.screen(&w, &net, n), (540, 402));
        assert_eq!(c.pick(&w, &net, (540, 402)), n);
        net.survey(n, 6);
        assert_eq!(c.screen(&w, &net, n), (540, 382));
        assert_eq!(c.pick(&w, &net, (540, 382)), n);
        for p in [
            n,
            Node { x: 31, y: 31 },
            Node { x: 1, y: 31 },
            Node { x: 31, y: 0 },
        ] {
            assert_eq!(c.pick(&w, &net, c.screen(&w, &net, p)), p);
        }
    }
}

#[cfg(test)]
mod concurrency;
