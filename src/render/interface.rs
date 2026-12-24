//! Local desktop for player zero. Only the returned commands can change a replay.
mod files;
pub use files::{
    FileAction, FileDialog, FileEntry, FileMode, Interval, AUTO_SLOT, ENTRY_COUNT, SLOT_COUNT,
};
mod paint;
pub use paint::startup::{StartAction, StartScreen, Startup};
mod options;
mod settings;
use super::{Camera, FlagSprites, Resolution, Surface};
#[cfg(test)]
use super::{HEIGHT, WIDTH};
use crate::assets::InterfaceArt;
use crate::logistics::BuildingKind;
use crate::roads::{Draft, Edit, FlagId, Kind, Network};
use crate::sim::replay::{Command, Replay};
use crate::world::{Direction, Node, Size};
pub use options::{AudioSettings, HostRequest};
use settings::{Settings, View};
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

#[derive(Clone, Copy)]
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
    Rect(12, 12, size.w - 24, size.h - 24).contains(p)
        && !Rect(size.w / 2 - 118, size.h - 40, 236, 40).contains(p)
        && !((p.0 < 96 || p.0 >= size.w - 96) && p.1 >= size.h - 112)
        && !((p.0 < 48 || p.0 >= size.w - 48) && p.1 < 84)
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

/// Interface state has no tick, RNG, or authority to edit the map.
pub struct Interface {
    size: Resolution,
    mask: crate::assets::Shape,
    art: InterfaceArt,
    aid: bool,
    mouse: Option<Point>,
    left: bool,
    right: bool,
    scroll: Option<Scroll>,
    warp: Option<Point>,
    origin_click: OriginClick,
    cancel_pending: bool,
    accelerated: bool,
    rate: Option<u32>,
    diary_down: Option<bool>,
    pub files: Option<FileDialog>,
    menu: Option<Menu>,
    settings: Settings,
}

impl Interface {
    pub fn new(art: InterfaceArt) -> Self {
        Self::with_resolution(art, Resolution::default())
    }
    pub fn with_resolution(mut art: InterfaceArt, size: Resolution) -> Self {
        let mask = paint::desktop_mask(&mut art, size);
        let settings = Settings::new(size);
        Self {
            size,
            mask,
            settings,
            art,
            aid: false,
            mouse: None,
            left: false,
            right: false,
            scroll: None,
            warp: None,
            origin_click: OriginClick::default(),
            cancel_pending: false,
            accelerated: false,
            rate: None,
            diary_down: None,
            files: None,
            menu: None,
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
        self.mouse = point;
        self.scroll = None;
        self.warp = None;
        let over = Self::diary_controls(self.size, won)
            .into_iter()
            .find(|&(r, g)| (!g || won) && point.is_some_and(|p| r.contains(p)))
            .map(|(_, gate)| gate);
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
    pub fn after_load(&mut self) {
        self.origin_click = OriginClick::default();
        self.cancel_pending = false;
        let audio = self.settings.audio;
        self.settings = Settings::new(self.size);
        self.settings.audio = audio;
        self.menu = None;
        self.warp = None;
        self.scroll = None;
        self.left = false;
        self.right = false;
    }

    pub fn open_files(&mut self, dialog: FileDialog) {
        self.files = Some(dialog.on_screen(self.size));
    }
    pub fn files_input(
        &mut self,
        mouse: Option<Point>,
        left: bool,
        right: bool,
    ) -> Option<FileAction> {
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
        self.menu = None;
        self.settings.toggle(View::Goods, &self.art);
    }
    pub fn toggle_main(&mut self) {
        self.menu = None;
        self.settings.toggle(View::Main, &self.art);
    }
    pub fn toggle_aid(&mut self) {
        self.aid = !self.aid;
    }
    pub fn aid_visible(&self) -> bool {
        self.aid
    }
    pub fn selection(&self) -> Option<Node> {
        self.menu.as_ref().map(|m| m.node)
    }
    pub fn dismiss(&mut self) -> bool {
        if self.help_on_top() {
            return self.settings.dismiss();
        }
        self.close_menu() || self.settings.dismiss()
    }

    fn help_on_top(&self) -> bool {
        self.settings
            .stack
            .last()
            .is_some_and(|w| matches!(w.view,View::Help(i) if i>=2))
    }
    fn close_menu(&mut self) -> bool {
        let Some(m) = self.menu.take() else {
            return false;
        };
        self.warp = m.restore;
        true
    }
    /// Consume each request exactly once, including a rejected X11 warp.
    pub fn reposition_pointer(&mut self, move_to: impl FnOnce(Point) -> bool) {
        if self.right {
            return;
        }
        if let Some(p) = self.warp.take() {
            if move_to(p) {
                self.mouse = Some(p);
            }
        } else if let Some(menu) = &mut self.menu {
            if let Some(target) = menu.focus.take() {
                if move_to(target) {
                    menu.restore = self.mouse;
                    self.mouse = Some(target);
                }
            }
        }
    }

    fn ship_action(&mut self, run: &Replay, camera: &mut Camera, button: u8) -> Option<Command> {
        use crate::logistics::campaign::Order;
        let ships = run.campaign()?.ships();
        let page = &mut self
            .settings
            .stack
            .iter_mut()
            .find(|w| w.view == View::Fleet)?
            .page;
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
                    .with_resolution(self.size)
            }
            5..=10 if ship.expedition && !ship.sailing() => {
                return Some(Command::Campaign(Order::Explore(
                    index,
                    Direction::ALL[usize::from(button - 5)],
                )))
            }
            11 if ship.landed() => return Some(Command::Campaign(Order::Land(index))),
            _ => {}
        }
        None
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
        let click = left && !self.left;
        let release = !left && self.left;
        let right_edge = right && !self.right;
        let releasing = self.right && !right;
        self.left = left;
        self.right = right;
        let moved = self.mouse != mouse;
        if let Some(menu) = &mut self.menu {
            menu.focus = None;
        }
        if self
            .menu
            .as_mut()
            .is_some_and(|m| !m.refresh(run, &self.art))
        {
            self.close_menu();
            return None;
        }
        let over_menu =
            mouse.is_some_and(|p| self.menu.as_ref().is_some_and(|m| m.area.contains(p)));
        let help_top = self.help_on_top()
            && mouse.is_some_and(|p| self.settings.stack.last().unwrap().area.contains(p));
        if right_edge {
            self.mouse = mouse;
            self.settings.clear();
            if let Some(m) = &mut self.menu {
                m.pressed = None;
            }
            if over_menu && !help_top {
                self.close_menu();
            } else if self
                .settings
                .sample(&self.art, mouse, false, false, true, left)
                .is_none()
            {
                self.scroll = mouse.filter(|&p| field(self.size, p)).map(Scroll::new);
            }
            return None;
        }
        if right || releasing {
            if let Some(scroll) = &mut self.scroll {
                if right {
                    if let Some(p) = mouse {
                        let (dx, dy) = scroll.motion(p);
                        camera.pan(run.world(), dx, dy);
                    }
                }
                self.mouse = Some(scroll.anchor);
            }
            if releasing {
                self.warp = self.warp.or(self.mouse);
                self.scroll = None;
            }
            return None;
        }
        self.mouse = mouse;
        let captured = self.menu.as_ref().is_some_and(|m| m.pressed.is_some());
        if captured || (over_menu && !help_top && !self.settings.captured()) {
            let m = self.menu.as_mut().unwrap();
            m.hover |= moved || click;
            match m.sample(mouse, click, release)? {
                Action::Disabled | Action::Move => {}
                Action::Stay(cmd) => return Some(cmd),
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
                Action::Confirm(n, remove) => m.ask(run, &self.art, n, remove, mouse?),
                Action::Page(page) => m.change(run, &self.art, page),
                Action::Help(id) => self.settings.toggle(View::Help(id + 2), &self.art),
                Action::Roll => m.fold(),
                Action::Close => {
                    self.close_menu();
                }
                Action::Goto(n) => {
                    *camera =
                        Camera::at_site(run.world(), run.network(), n).with_resolution(self.size);
                    if m.page == Page::Display {
                        self.close_menu();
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
                    self.close_menu();
                    return valid.then_some(command);
                }
            }
            return None;
        }
        if let Some(action) = self
            .settings
            .sample(&self.art, mouse, click, release, false, left)
        {
            if click && !help_top {
                self.menu = None;
            }
            if let Some(i) = self.settings.ship.take() {
                return self.ship_action(run, camera, i);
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
        let selected = self.selection();
        self.menu = None;
        if !field(self.size, p) {
            return None;
        }
        let world = run.world();
        let net = run.network();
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
                shape
                    .spans
                    .iter()
                    .any(|r| y + r.y == p.1 && (x + r.x..x + r.x + r.len as i32).contains(&p.0))
            };
            let hq = l.depot().position;
            if net.flag_at(n).is_none() && (drafting || (l.building_at(n).is_none() && n != hq)) {
                let sw = world.neighbour(n, Direction::SouthWest);
                let se = world.neighbour(n, Direction::SouthEast);
                let south = world.neighbour(sw, Direction::SouthEast);
                let foreground = [south, se, sw].into_iter().find(|&node| {
                    if let Some(id) = net.flag_at(node) {
                        let landing = net.flag(id).unwrap().flag.landing;
                        let phase = run.simulation().animation().wrapping_add(id.phase());
                        return hit(node, flags.frames(landing, phase)[1]);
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
                        return flags.shape(slot).is_some_and(|s| hit(node, s));
                    }
                    false
                });
                if let Some(node) = foreground {
                    n = node;
                } else if !drafting && flags.shape(250).is_some_and(|s| hit(hq, s)) {
                    n = hq;
                }
            }
        }
        if let Some(draft) = net.draft() {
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
        if selected != Some(n) {
            self.warp = None;
            self.menu = Menu::open(self.size, run, &self.art, n, p);
        }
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
