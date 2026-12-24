//! Local desktop for player zero. Only the returned commands can change a replay.
mod paint;
use super::{Camera, FlagSprites, HEIGHT, WIDTH};
use crate::assets::InterfaceArt;
use crate::logistics::BuildingKind;
use crate::roads::{Edit, Kind, Network};
use crate::sim::replay::{Command, Replay};
use crate::world::{Direction, Node, Size};

type Point = (i32, i32);
const W: i32 = WIDTH as i32;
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
        if world.owner(n) != Some(0) {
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

fn panel(i: i32) -> Rect {
    Rect(W / 2 - 74 + i * 37, H - 36, 37, 34)
}
fn field(p: Point) -> bool {
    Rect(12, 12, W - 24, H - 24).contains(p)
        && !Rect(W / 2 - 118, H - 40, 236, 40).contains(p)
        && !((p.0 < 96 || p.0 >= W - 96) && p.1 >= H - 112)
        && !((p.0 < 48 || p.0 >= W - 48) && p.1 < 84)
}

#[derive(Clone, Copy)]
enum Icon {
    Io(u8),
    House(BuildingKind),
    Board,
}
#[derive(Clone, Copy)]
enum Action {
    Issue(Command),
    Confirm(Edit),
    Page,
}
#[derive(Clone, Copy)]
struct Button(Icon, &'static str, Action);

impl Button {
    fn flag_command(self) -> Option<Command> {
        match self.2 {
            Action::Issue(
                cmd @ Command::Build {
                    edit: Edit::Place(_) | Edit::Finish,
                    ..
                },
            ) => Some(cmd),
            _ => None,
        }
    }
}

fn build(edit: Edit) -> Command {
    Command::Build { player: 0, edit }
}

#[derive(Clone, Copy)]
enum Page {
    Actions,
    Stock(bool),
    Site,
    Confirm,
}

// Opening the window and pressing its flag button are distinct gestures.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FlagButton {
    NewlyOpened,
    Idle,
    Pressed,
}

struct Menu {
    flag: FlagButton,
    node: Node,
    area: Rect,
    title: &'static str,
    page: Page,
    buttons: Vec<Button>,
}

impl Menu {
    fn open(run: &Replay, node: Node, (x, y): Point) -> Option<Self> {
        let net = run.network();
        let economy = run.logistics();
        let mut page = Page::Actions;
        let mut title = "Bauen";
        let mut buttons = Vec::new();
        let mut add =
            |id, label, edit| buttons.push(Button(Icon::Io(id), label, Action::Issue(build(edit))));
        let flag_icon = if net.queries().terrain(node).any_swim() {
            76
        } else {
            52
        };
        if let Some(draft) = net.draft() {
            title = "Straßenbau";
            if !draft.steps.is_empty() && net.check_site(0, node).is_ok() {
                add(flag_icon, "Fahne setzen", Edit::Finish);
            }
            add(92, "Abbrechen", Edit::Cancel);
        } else if economy.is_some_and(|l| node == l.depot().position) {
            page = Page::Stock(false);
            title = "Hauptquartier";
            buttons.push(Button(Icon::Io(66), "Berufe", Action::Page));
        } else if let Some(b) = economy.and_then(|l| l.building_at(node)) {
            page = Page::Site;
            title = match b.kind {
                BuildingKind::Woodcutter => "Holzfäller",
                BuildingKind::Sawmill => "Sägewerk",
            };
        } else if run.world().owner(node) != Some(0) {
            return None;
        } else if let Some(id) = net.flag_at(node) {
            title = "Fahne";
            add(47, "Straße bauen", Edit::Begin(id, Kind::Land));
            if net.queries().terrain(node).any_swim() {
                add(77, "Wasserweg", Edit::Begin(id, Kind::Water));
            }
            if economy.is_some_and(|l| id != l.depot().flag) {
                buttons.push(Button(
                    Icon::Board,
                    "Brett anfordern",
                    Action::Issue(Command::DispatchBoard {
                        player: 0,
                        to: node,
                    }),
                ));
            }
            if !economy.is_some_and(|l| l.protects(id)) {
                buttons.push(Button(
                    Icon::Io(100),
                    "Fahne entfernen",
                    Action::Confirm(Edit::RemoveFlag(id)),
                ));
            }
        } else {
            if net.check_site(0, node).is_ok() {
                add(flag_icon, "Fahne setzen", Edit::Place(node));
            }
            if let Some(road) = net.road_at(node) {
                title = "Straße";
                buttons.push(Button(
                    Icon::Io(1),
                    "Straße entfernen",
                    Action::Confirm(Edit::RemoveRoad(road)),
                ));
            }
            if let Some(l) = economy {
                for (kind, name) in [
                    (BuildingKind::Woodcutter, "Holzfäller"),
                    (BuildingKind::Sawmill, "Sägewerk"),
                ] {
                    if l.plan_site(net, 0, node, kind).is_ok() {
                        buttons.push(Button(
                            Icon::House(kind),
                            name,
                            Action::Issue(Command::Found {
                                player: 0,
                                kind,
                                at: node,
                            }),
                        ));
                    }
                }
            }
            if buttons.is_empty() {
                return None;
            }
        }
        let (w, h) = match page {
            Page::Stock(_) => (164, 374),
            Page::Site => (180, 110),
            _ => (172, 92),
        };
        let top = if y + 22 + h <= H - 44 {
            y + 22
        } else {
            y - 22 - h
        };
        let area = Rect(
            (x - w / 2).clamp(12, W - w - 12),
            top.clamp(12, H - h - 44),
            w,
            h,
        );
        Some(Self {
            flag: FlagButton::NewlyOpened,
            node,
            area,
            title,
            page,
            buttons,
        })
    }
    fn flag_action(&self) -> Option<(Rect, Command)> {
        self.buttons
            .iter()
            .enumerate()
            .find_map(|(i, b)| b.flag_command().map(|cmd| (self.button(i), cmd)))
    }

    fn button(&self, i: usize) -> Rect {
        let Rect(x, y, w, h) = self.area;
        if matches!(self.page, Page::Stock(_)) {
            return Rect(x + 49, y + h - 47, 66, 32);
        }
        Rect(
            x + w / 2 - self.buttons.len() as i32 * 18 + i as i32 * 36,
            y + 25,
            36,
            36,
        )
    }
    fn close(&self) -> Rect {
        Rect(self.area.0 + 1, self.area.1 + 1, 16, 16)
    }
}

/// Interface state has no tick, RNG, or authority to edit the map.
pub struct Interface {
    art: InterfaceArt,
    aid: bool,
    mouse: Option<Point>,
    left: bool,
    right: bool,
    menu: Option<Menu>,
}

impl Interface {
    pub fn new(art: InterfaceArt) -> Self {
        Self {
            art,
            aid: false,
            mouse: None,
            left: false,
            right: false,
            menu: None,
        }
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
        self.menu.take().is_some()
    }

    /// Called by the host after sampling buttons. Consume the request even
    /// if the window system declines it. Never synthesize a press or release.
    pub fn reposition_pointer(&mut self, move_to: impl FnOnce((i32, i32)) -> bool) {
        let Some(menu) = &mut self.menu else { return };
        if menu.flag != FlagButton::NewlyOpened {
            return;
        }
        menu.flag = FlagButton::Idle;
        if let Some((button, _)) = menu.flag_action() {
            let center = button.center();
            if move_to(center) {
                self.mouse = Some(center);
            }
        }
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
        let previous = self.mouse;
        let click = left && !self.left && !right && !self.right;
        let release = !left && self.left && !right && !self.right;
        let dragging = right && self.right;
        self.left = left;
        self.right = right;
        self.mouse = mouse;
        if let Some(menu) = &mut self.menu {
            // An unconsumed focus request expires before the next sample.
            if menu.flag == FlagButton::NewlyOpened {
                menu.flag = FlagButton::Idle;
            }
            if let Some((button, command)) = menu.flag_action() {
                let inside = mouse.is_some_and(|p| button.contains(p));
                if click && inside {
                    menu.flag = FlagButton::Pressed;
                    return None;
                }
                if menu.flag == FlagButton::Pressed {
                    // Gold keeps the originating press while outside. Re-entry
                    // restores the pressed look, but a release outside cancels.
                    if right || (release && !inside) {
                        menu.flag = FlagButton::Idle;
                    } else if release {
                        let current =
                            !matches!(
                                command,
                                Command::Build {
                                    edit: Edit::Finish,
                                    ..
                                }
                            ) || run.network().draft().is_some_and(|d| d.tip() == menu.node);
                        self.dismiss();
                        return current.then_some(command);
                    }
                }
            }
        }
        let p = mouse?;
        if dragging {
            if let Some((x, y)) = previous {
                camera.pan(run.world(), p.0 - x, p.1 - y);
            }
        }
        if !click {
            return None;
        }
        if panel(2).contains(p) {
            self.toggle_aid();
            return None;
        }
        let selected = self.selection();
        if let Some(mut menu) = self.menu.take() {
            if menu.close().contains(p) {
                return None;
            }
            if menu.area.contains(p) {
                let choice = menu
                    .buttons
                    .iter()
                    .enumerate()
                    .find(|(i, _)| menu.button(*i).contains(p));
                match choice.map(|(_, b)| b.2) {
                    Some(Action::Issue(command)) => return Some(command),
                    Some(Action::Page) => {
                        if let Page::Stock(ref mut workers) = menu.page {
                            *workers = !*workers;
                            menu.buttons[0].1 = if *workers { "Waren" } else { "Berufe" };
                        }
                    }
                    Some(Action::Confirm(edit)) => {
                        menu.title = "Entfernen?";
                        menu.page = Page::Confirm;
                        menu.buttons = vec![Button(
                            Icon::Io(14),
                            "Bestätigen",
                            Action::Issue(build(edit)),
                        )];
                    }
                    None => {}
                }
                self.menu = Some(menu);
                return None;
            }
            if matches!(menu.page, Page::Confirm) {
                return None;
            }
        }
        if !field(p) {
            return None;
        }
        let world = run.world();
        let net = run.network();
        let mut n = camera.pick(world, net, p);
        if let Some(draft) = net.draft() {
            if n != draft.tip() {
                let d = Direction::ALL
                    .into_iter()
                    .find(|&d| world.neighbour(draft.tip(), d) == n)?;
                net.preview_step(0, d).ok()?;
                return Some(build(Edit::Step(d)));
            }
        } else if let Some(l) = run.logistics() {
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
            if net.flag_at(n).is_none() && l.building_at(n).is_none() && n != hq {
                let sw = world.neighbour(n, Direction::SouthWest);
                let se = world.neighbour(n, Direction::SouthEast);
                let south = world.neighbour(sw, Direction::SouthEast);
                let foreground = [south, se, sw].into_iter().find(|&node| {
                    if let Some(id) = net.flag_at(node) {
                        let landing = net.flag(id).unwrap().flag.landing;
                        let phase = run.simulation().animation().wrapping_add(id.phase());
                        return hit(node, flags.frames(landing, phase)[1]);
                    }
                    if let Some(b) = l.building_at(node) {
                        let slot = match b.stage {
                            crate::logistics::Stage::Ready => {
                                if b.kind == BuildingKind::Woodcutter {
                                    335
                                } else {
                                    415
                                }
                            }
                            crate::logistics::Stage::Leveling => 450,
                            crate::logistics::Stage::Construction => 455,
                        };
                        return flags.shape(slot).is_some_and(|s| hit(node, s));
                    }
                    false
                });
                if let Some(node) = foreground {
                    n = node;
                } else if flags.shape(250).is_some_and(|s| hit(hq, s)) {
                    n = hq;
                }
            }
        }
        if selected != Some(n) {
            self.menu = Menu::open(run, n, p);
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
    fn flag_target_follows_plain_and_landing_buttons_even_at_the_screen_edges() {
        let mut world = World::new(32, 32).unwrap().with_fixture_owner(0).unwrap();
        let mut terrain = rules(Ground::Meadow);
        terrain.grounds[1] = Ground::Water;
        let n = Node::default();
        for (ground, icon, click) in [(0, 52, (15, 160)), (1, 76, (W - 15, H - 140))] {
            // Both triangles bordering the edge must be water for a landing.
            world.plane_mut(Layer::Lower)[0] = ground;
            world.plane_mut(Layer::Right)[0] = ground;
            let run = Replay::new(crate::world::Queries::new(&world, &terrain), 1234);
            let menu = Menu::open(&run, n, click).unwrap();
            let (button, command) = menu.flag_action().unwrap();
            assert!(matches!(menu.buttons[0].0, Icon::Io(i) if i == icon));
            assert_eq!(command, build(Edit::Place(n)));
            let center = button.center();
            assert_eq!(center, menu.button(0).center());
            assert!(menu.area.contains(center) && field(center));
            assert!(!button.contains(click));
        }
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
