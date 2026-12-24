//! Gold activity pages and building windows. Layout is also the hit map.
//! Keep building type, picture number and native capabilities separate.
use super::*;
use crate::logistics::Stage;

pub(super) const NAMES: usize = 65536;
pub(super) const HOUSE: usize = NAMES + 50;
const HQ: usize = 24;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Build(Size),
    Place,
    Roads,
    Dig,
    Display,
    Draft,
    Stock(bool),
    Site,
    Workshop,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Disabled,
    Page(Page),
    Issue(Command),
    Goto(Node),
    Help(usize),
    Close,
    Roll,
    Move,
}

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Io(u8),
    Coin,
    House(usize),
    Tab(u8, bool),
}

#[derive(Clone, Copy)]
pub(super) struct Button {
    pub rect: Rect,
    pub icon: Icon,
    pub tip: usize,
    pub action: Action,
}

pub(super) struct Menu {
    pub node: Node,
    pub area: Rect,
    pub title: usize,
    pub page: Page,
    pub buttons: Vec<Button>,
    pub folded: bool,
    pub pressed: Option<Action>,
    pub restore: Option<Point>,
    pub focus: Option<Point>,
    pub hover: bool,
    grip: Point,
    height: i32,
}

pub(super) fn build(edit: Edit) -> Command {
    Command::Build { player: 0, edit }
}

fn placement((x, y): Point, w: i32, h: i32) -> Rect {
    let left = if x < W - w - 40 { x + 40 } else { x - w - 40 };
    Rect(left.clamp(0, W - w), (y - h / 2 - 10).clamp(0, H - h), w, h)
}

impl Rect {
    pub(super) fn offset(self, x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect(self.0 + x, self.1 + y, w, h)
    }
}

pub(super) fn stock_pos(i: usize) -> Point {
    let col = i as i32 % 9;
    let y = i as i32 / 9 * 80;
    if col < 4 {
        (col * 28 + 14, y)
    } else {
        ((col - 4) * 28, y + 40)
    }
}

impl Menu {
    pub fn open(run: &Replay, art: &InterfaceArt, node: Node, p: Point) -> Option<Self> {
        let net = run.network();
        let economy = run.logistics();
        let mut m = Self {
            area: placement(p, 202, 78),
            node,
            title: 156,
            page: Page::Display,
            buttons: Vec::new(),
            grip: (0, 0),
            pressed: None,
            folded: false,
            height: 78,
            focus: None,
            restore: None,
            hover: false,
        };
        if net.draft().is_none() {
            if let Some(l) = economy {
                if l.depot_at(node).is_some() {
                    m.area = placement(p, 167, 416);
                    m.title = HOUSE + l.building_at(node).map_or(HQ, |b| b.kind as usize);
                    m.layout(run, art, Some(Page::Stock(false)));
                    return Some(m);
                }
                if let Some(b) = l.building_at(node) {
                    m.area = placement(p, 226, 194);
                    m.title = HOUSE + b.kind as usize;
                    m.layout(
                        run,
                        art,
                        Some(if b.stage == Stage::Ready {
                            Page::Workshop
                        } else {
                            Page::Site
                        }),
                    );
                    return Some(m);
                }
            }
            if net.queries().owner(node) != Some(0) {
                return None;
            }
        }
        m.layout(run, art, None);
        // FillSubs leaves the target on the top row for Dig. Never arm it.
        let row = if matches!(m.page, Page::Dig | Page::Draft) {
            21
        } else {
            65
        };
        m.focus = m
            .buttons
            .iter()
            .find(|b| b.rect.1 == row)
            .map(|b| m.absolute(b.rect).center());
        Some(m)
    }

    pub fn absolute(&self, Rect(x, y, w, h): Rect) -> Rect {
        self.area.offset(x, y, w, h)
    }
    pub fn change(&mut self, run: &Replay, art: &InterfaceArt, page: Page) {
        self.layout(run, art, Some(page));
    }
    fn button(&mut self, rect: Rect, icon: Icon, tip: usize, action: Action) {
        self.buttons.push(Button {
            rect,
            icon,
            tip,
            action,
        });
    }
    fn layout(&mut self, run: &Replay, art: &InterfaceArt, requested: Option<Page>) {
        self.buttons.clear();
        self.height = match requested {
            Some(page @ (Page::Stock(_) | Page::Site | Page::Workshop)) => {
                self.information(run, page)
            }
            _ => self.activity(run, art, requested),
        };
        self.fit();
    }
    fn information(&mut self, run: &Replay, page: Page) -> i32 {
        let net = run.network();
        let n = self.node;
        let economy = run.logistics();
        self.page = page;
        let (w, h, flag) = if matches!(page, Page::Stock(_)) {
            (167, 416, economy.unwrap().depot_at(n).unwrap().flag)
        } else {
            (226, 194, economy.unwrap().building_at(n).unwrap().flag)
        };
        self.area.2 = w;
        self.area.0 = self.area.0.clamp(0, W - w);
        let go = net
            .flag(flag)
            .map_or(Action::Disabled, |f| Action::Goto(f.position));
        self.button(Rect(w - 47, h - 47, 30, 32), Icon::Io(89), 219, go);
        self.button(
            Rect(16, h - 47, 30, 32),
            Icon::Io(3),
            504,
            Action::Help(self.title - HOUSE),
        );
        if let Page::Stock(workers) = page {
            self.button(
                Rect(50, h - 47, 66, 32),
                Icon::Io(66),
                502,
                Action::Page(Page::Stock(!workers)),
            );
            for (i, (icon, tip)) in [(193, 547), (194, 548), (205, 553)].into_iter().enumerate() {
                self.button(
                    Rect(16 + 47 * i as i32, h - 81, 43, 32),
                    Icon::Io(icon),
                    tip,
                    Action::Disabled,
                );
            }
        } else {
            self.button(Rect(50, h - 47, 34, 32), Icon::Io(5), 503, Action::Disabled);
            if page == Page::Workshop
                && economy.unwrap().building_at(n).unwrap().kind.garrison() > 0
            {
                self.button(Rect(90, h - 47, 32, 32), Icon::Coin, 273, Action::Disabled);
            } else if page == Page::Workshop {
                self.button(
                    Rect(90, h - 47, 32, 32),
                    Icon::Io(178),
                    545,
                    Action::Disabled,
                );
            }
        }

        h
    }

    fn activity(&mut self, run: &Replay, art: &InterfaceArt, requested: Option<Page>) -> i32 {
        let net = run.network();
        let n = self.node;
        let issue = |edit| Action::Issue(build(edit));
        let swim = net.queries().terrain(n).any_swim();
        let (flag, tip) = if swim { (76, 245) } else { (52, 243) };
        let can_flag = net.check_site(0, n).is_ok();
        if let Some(draft) = net.draft() {
            self.page = Page::Draft;
            let finish = !draft.steps.is_empty() && can_flag && draft.tip() == n;
            if finish {
                self.button(
                    Rect(11, 21, 36, 36),
                    Icon::Io(flag),
                    tip,
                    issue(Edit::Finish),
                );
            }
            self.button(
                Rect(if finish { 47 } else { 11 }, 21, 36, 36),
                Icon::Io(92),
                259,
                issue(Edit::Cancel),
            );
            return 98;
        }
        let site = net.queries().site(n);
        let sizes: Vec<_> = [
            (Size::Small, 49, 239),
            (Size::Medium, 50, 240),
            (Size::Large, 51, 241),
            (Size::Mine, 58, 242),
        ]
        .into_iter()
        .filter(|&(size, _, _)| site.allows(size))
        .collect();
        let mut pages = Vec::new();
        if let Some(&(size, _, _)) = sizes.first() {
            pages.push((Page::Build(size), 0, 230));
        }
        if can_flag {
            pages.push((Page::Place, 27, 231));
        }
        if net.flag_at(n).is_some() {
            pages.push((Page::Roads, 52, 234));
        }
        if net.road_at(n).is_some() {
            pages.push((Page::Dig, 1, 235));
        }
        pages.push((Page::Display, 18, 252));
        let page = requested.unwrap_or(pages[0].0);
        self.page = page;
        for (i, (target, id, label)) in pages.into_iter().enumerate() {
            let active =
                page == target || matches!((page, target), (Page::Build(_), Page::Build(_)));
            self.button(
                Rect(11 + 36 * i as i32, 21, 36, 44),
                Icon::Tab(id, active),
                label,
                Action::Page(target),
            );
        }

        if let Page::Build(selected) = page {
            return self.houses(run, art, selected, sizes);
        }
        let economy = run.logistics();
        let mut actions = Vec::new();
        match page {
            Page::Place => actions.push((flag, tip, issue(Edit::Place(n)))),
            Page::Dig => {
                if let Some(id) = net.road_at(n) {
                    actions.push((14, 235, issue(Edit::RemoveRoad(id))));
                }
            }
            Page::Roads => {
                if let Some(id) = net.flag_at(n) {
                    actions.push((47, 246, issue(Edit::Begin(id, Kind::Land))));
                    if swim {
                        actions.push((77, 248, issue(Edit::Begin(id, Kind::Water))));
                    }
                    if !economy.is_some_and(|l| id == l.depot().flag) {
                        let remove = if economy.is_some_and(|l| l.protects(id)) {
                            Action::Disabled
                        } else {
                            issue(Edit::RemoveFlag(id))
                        };
                        actions.extend([
                            (100, 234, remove),
                            (2, 254, Action::Disabled),
                            (78, 255, Action::Disabled),
                        ]);
                    }
                }
            }
            Page::Display => actions.extend([
                (90, 158, Action::Disabled),
                (161, 257, Action::Disabled),
                (
                    162,
                    258,
                    economy.map_or(Action::Disabled, |l| Action::Goto(l.depot().position)),
                ),
            ]),
            _ => {}
        }
        let width = 180 / actions.len().max(1) as i32;
        for (i, (id, label, action)) in actions.into_iter().enumerate() {
            self.button(
                Rect(11 + width * i as i32, 65, width, 36),
                Icon::Io(id),
                label,
                action,
            );
        }

        138
    }
    fn houses(
        &mut self,
        run: &Replay,
        art: &InterfaceArt,
        selected: Size,
        sizes: Vec<(Size, u8, usize)>,
    ) -> i32 {
        let n = self.node;
        let net = run.network();
        let economy = run.logistics();
        for (i, (size, id, label)) in sizes.into_iter().enumerate() {
            self.button(
                Rect(11 + i as i32 * 36, 65, 36, 44),
                Icon::Tab(id, selected == size),
                label,
                Action::Page(Page::Build(size)),
            );
        }
        let restricted = economy.is_some_and(|l| l.military_near(net, n));
        let mut count = 0;
        for (id, entry) in art.catalogue.iter().enumerate() {
            if id == HQ
                || entry.size != selected
                || entry.locked
                || (entry.military && restricted)
                || (id == 23 && !run.world().harbor(n))
            {
                continue;
            }
            let action = BuildingKind::ALL
                .into_iter()
                .find(|&k| k as usize == id)
                .filter(|&k| economy.is_some_and(|l| l.plan_site(net, 0, n, k).is_ok()))
                .map_or(Action::Disabled, |kind| {
                    Action::Issue(Command::Found {
                        player: 0,
                        kind,
                        at: n,
                    })
                });
            self.button(
                Rect(11 + 36 * (count % 5), 109 + 36 * (count / 5), 36, 36),
                Icon::House(entry.picture),
                HOUSE + id,
                action,
            );
            count += 1;
        }
        138 + if count > 0 {
            8 + 36 * ((count + 4) / 5)
        } else {
            0
        }
    }
    fn fit(&mut self) {
        self.area.3 = if self.folded { 32 } else { self.height };
        self.area.1 = self.area.1.clamp(0, H - self.area.3);
    }
    pub fn fold(&mut self) {
        self.folded = !self.folded;
        self.fit();
    }
    pub fn hit(&self, p: Point) -> Option<Action> {
        let w = self.area.2;
        if self.area.offset(1, 1, 16, 16).contains(p) {
            return Some(Action::Close);
        }
        if self.area.offset(w - 17, 1, 16, 16).contains(p) {
            return Some(Action::Roll);
        }
        if self.area.offset(17, 1, w - 34, 20).contains(p) {
            return Some(Action::Move);
        }
        if self.folded {
            return None;
        }
        self.buttons
            .iter()
            .find(|b| self.absolute(b.rect).contains(p))
            .map(|b| b.action)
    }
    pub fn sample(&mut self, mouse: Option<Point>, click: bool, release: bool) -> Option<Action> {
        let hit = mouse.and_then(|p| self.hit(p));
        if click {
            self.pressed = hit;
            if let Some((x, y)) = mouse {
                self.grip = (x - self.area.0, y - self.area.1);
            }
        }
        if matches!(self.pressed, Some(Action::Move)) {
            if let Some((x, y)) = mouse {
                self.area.0 = (x - self.grip.0).clamp(0, W - self.area.2);
                self.area.1 = (y - self.grip.1).clamp(0, H - self.area.3);
            }
        }
        if release {
            let pressed = self.pressed.take()?;
            if hit == Some(pressed) {
                return Some(pressed);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::{Graphics, Map},
        logistics::{schedule_timber, GoldStart, Stock},
        world::{Ground, Layer, Queries, World, WorldRules},
    };

    #[test]
    fn original_placement_and_inventory_geometry() {
        assert_eq!(
            placement((467, 310), 167, 416)
                .offset(50, 369, 66, 32)
                .center(),
            (590, 477)
        );
        assert_eq!(
            placement((W - 1, H - 1), 226, 194).center(),
            (W - 154, H - 97)
        );
        assert_eq!(placement((428, 412), 226, 194).center(), (581, 402));
        assert_eq!(stock_pos(0), (14, 0));
        assert_eq!(stock_pos(4), (0, 40));
        assert_eq!(stock_pos(8), (112, 40));
        assert_eq!(stock_pos(30), (98, 240));
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn german_gold_catalogue_fonts_availability_and_flag_focus() {
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let g = Graphics::load(&root, 0).unwrap();
        let art = InterfaceArt::load(&root, &g).unwrap();
        assert_eq!(art.labels[&156], b"Aktionsfenster");
        assert_eq!(art.labels[&HOUSE], b"Holzf\x84ller");
        for &c in b"0123456789\x81\x84\x94" {
            let (advance, glyph) = art.font[(c - 32) as usize].as_ref().unwrap();
            assert!(*advance > 0 && !glyph.spans.is_empty());
        }
        let mut world = World::new(32, 32).unwrap().with_fixture_owner(0).unwrap();
        let n = Node::default();
        let mut terrain = WorldRules::uniform_fixture(Ground::Meadow);
        terrain.grounds[1] = Ground::Water;
        for (ground, icon, click) in [(0, 52, (15, 160)), (1, 76, (W - 15, H - 140))] {
            world.plane_mut(Layer::Lower)[0] = ground;
            world.plane_mut(Layer::Right)[0] = ground;
            let run = Replay::new(Queries::new(&world, &terrain), 1234);
            let mut menu = Menu::open(&run, &art, n, click).unwrap();
            if ground == 0 {
                assert!(menu.page == Page::Build(Size::Small));
                let first = menu.focus.unwrap();
                assert!(matches!(
                    menu.hit(first),
                    Some(Action::Page(Page::Build(Size::Small)))
                ));
                for (size, total) in [(Size::Small, 9), (Size::Medium, 13), (Size::Large, 4)] {
                    menu.change(&run, &art, Page::Build(size));
                    let houses = menu
                        .buttons
                        .iter()
                        .filter(|b| matches!(b.icon, Icon::House(_)));
                    assert_eq!(houses.clone().count(), total);
                    for b in houses {
                        let Icon::House(pic) = b.icon else {
                            unreachable!()
                        };
                        assert_eq!(pic, art.catalogue[b.tip - HOUSE].picture);
                        assert!(b.action == Action::Disabled);
                    }
                }
            }
            menu.change(&run, &art, Page::Place);
            let flag = menu
                .buttons
                .iter()
                .find(|b| matches!(b.icon,Icon::Io(i) if i==icon))
                .unwrap();
            let rect = menu.absolute(flag.rect);
            assert!(field(rect.center()) && !rect.contains(click));
            assert!(flag.action == Action::Issue(build(Edit::Place(n))));
        }
        let rock = WorldRules::uniform_fixture(Ground::Mountain1);
        let run = Replay::new(Queries::new(&world, &rock), 1234);
        let m = Menu::open(&run, &art, n, (500, 400)).unwrap();
        assert!(m.page == Page::Build(Size::Mine));
        assert_eq!(
            m.buttons
                .iter()
                .filter(|b| matches!(b.icon, Icon::House(_)))
                .count(),
            4
        );
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn contextual_right_press_owns_release_and_terrain_drag_keeps_selection() {
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let mut map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
        let g = Graphics::load(&root, map.set).unwrap();
        let flags = FlagSprites::load(&root, map.set).unwrap();
        let mut ui = Interface::new(InterfaceArt::load(&root, &g).unwrap());
        let mut run = Replay::with_hq(
            &mut map.world,
            g.rules(),
            map.start.unwrap(),
            GoldStart::load(&root, Stock::Normal).unwrap(),
            1234,
        )
        .unwrap();
        schedule_timber(&mut run).unwrap();
        let world = run.world();
        let home = Camera::at(world, Node { x: 33, y: 39 });
        let mut c = home;
        macro_rules! input {
            ($p:expr,$l:expr,$r:expr) => {
                assert_eq!(ui.input(&run, &mut c, &flags, Some($p), $l, $r), None)
            };
        }
        macro_rules! click {
            ($p:expr) => {{
                input!($p, true, false);
                input!($p, false, false);
            }};
        }
        let before = run.checkpoint();
        click!((624, 440));
        let n = ui.selection().unwrap();
        // The forester is now actionable. Releasing outside cancels the order.
        assert!(matches!(
            ui.menu.as_ref().unwrap().hit((729, 518)),
            Some(Action::Issue(Command::Found {
                kind: BuildingKind::Forester,
                ..
            }))
        ));
        input!((729, 518), true, false);
        input!((120, 125), false, false);
        assert_eq!(ui.selection(), Some(n));
        let anchor = (120, 125);
        input!(anchor, false, true);
        input!((122, 123), false, true);
        assert_eq!(c, home);
        input!((155, 139), false, true);
        input!((165, 144), false, true);
        assert_eq!(ui.mouse, Some(anchor));
        let mut shifted = home;
        shifted.pan(world, 135, 57);
        assert_eq!(c, shifted);
        input!((765, 475), true, true);
        input!((765, 475), true, false);
        assert!(ui.scroll.is_none());
        assert_eq!(ui.mouse, Some(anchor));
        assert_eq!(ui.selection(), Some(n));
        let mut restore = None;
        ui.reposition_pointer(|p| {
            restore = Some(p);
            true
        });
        assert_eq!(restore, Some(anchor));
        ui.reposition_pointer(|_| panic!("repeated release"));
        input!((121, 126), false, false);
        assert_eq!(ui.mouse, Some((121, 126)));
        assert!(ui.dismiss());
        c = home;
        // A right press cancels an armed action. Neither the underlying
        // map nor an adjacent window receives either button release.
        click!((456, 440));
        input!((597, 474), true, false);
        input!((597, 474), true, true);
        input!((299, 227), false, true);
        input!((300, 225), false, false);
        assert!(ui.selection().is_none());
        assert_eq!(c, home);
        assert!(before == run.checkpoint());
        for t in [0, 21, 3360] {
            while run.simulation().ticks() < t {
                run.step();
            }
            let before = run.checkpoint();
            let point = if t == 0 { (467, 310) } else { (428, 412) };
            click!(point);
            let m = ui.menu.as_ref().unwrap();
            assert!(
                m.page
                    == match t {
                        0 => Page::Stock(false),
                        21 => Page::Site,
                        _ => Page::Workshop,
                    }
            );
            if t == 0 {
                click!((590, 477));
                assert!(ui.menu.as_ref().unwrap().page == Page::Stock(true));
                click!((538, 477));
                assert!(ui.help_on_top());
                input!((480, 62), false, true);
                input!((480, 62), false, false);
                assert!(!ui.help_on_top() && ui.selection().is_some());
            } else {
                click!((534, 466));
                assert!(ui.selection().is_some());
            }
            let over = ui.menu.as_ref().unwrap().area.center();
            input!(over, false, true);
            assert!(ui.selection().is_none());
            input!((420, 379), true, true);
            input!((420, 379), false, false);
            assert_eq!(c, home);
            assert!(before == run.checkpoint());
        }
    }
}

#[cfg(test)]
mod installed_buildings {
    use super::*;
    use crate::assets::{Graphics, Workers};
    use crate::logistics::{GoldStart, Stock};
    use crate::render::Renderer;
    use crate::sim::replay::{Outcome, Stamp};
    use crate::world::{Ground, Layer, World, WorldRules};
    use BuildingKind::*;

    fn click(
        ui: &mut Interface,
        run: &Replay,
        c: &mut Camera,
        flags: &FlagSprites,
        p: Point,
    ) -> Option<Command> {
        assert_eq!(ui.input(run, c, flags, Some(p), true, false), None);
        ui.input(run, c, flags, Some(p), false, false)
    }
    fn button(ui: &Interface, action: Action) -> Point {
        let m = ui.menu.as_ref().unwrap();
        let b = m
            .buttons
            .iter()
            .find(|b| b.action == action)
            .expect("enabled menu choice");
        m.absolute(b.rect).center()
    }
    fn apply(run: &mut Replay, command: Command) {
        let tick = run.simulation().ticks() + 1;
        run.schedule(Stamp { tick, sequence: 0 }, command).unwrap();
        let events = run.step();
        assert!(
            matches!(
                events[0].outcome,
                Outcome::Build(Ok(_)) | Outcome::Found(Ok(_))
            ),
            "{events:?}"
        );
    }
    #[test]
    #[ignore = "requires German Gold game files"]
    fn all_new_buildings_use_gold_icons_real_construction_and_live_windows() {
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let g = Graphics::load(&root, 0).unwrap();
        let flags = FlagSprites::load(&root, 0).unwrap();
        let workers = Workers::load(&root, &g, &flags).unwrap();
        let mut ui = Interface::new(InterfaceArt::load(&root, &g).unwrap());
        let stock = GoldStart::load(&root, Stock::High).unwrap();
        let terrain = WorldRules::uniform_fixture(Ground::Meadow);
        let at = Node { x: 22, y: 16 };
        let hq = Node { x: 16, y: 16 };
        let mut frames = Vec::new();
        assert_eq!(BuildingKind::ALL.len(), 31);
        for (i, &kind) in BuildingKind::ALL.iter().enumerate() {
            assert_eq!(kind as usize, if i < 24 { i } else { i + 1 });
            let pic = ui.art.catalogue[kind as usize].picture;
            assert!(flags.shape(250 + 5 * pic).is_some(), "{kind:?} art");
        }
        for kind in [
            Forester,
            Quarry,
            Hunter,
            DonkeyBreeder,
            Armory,
            Mint,
            Shipyard,
            Brewery,
            Storehouse,
            Harbor,
            Barracks,
            Guardhouse,
            Watchtower,
            Fortress,
            Lookout,
            Catapult,
        ] {
            let mut world = World::new(32, 32).unwrap();
            world.plane_mut(Layer::Lower)[22 + 16 * 32] = 0x40;
            let mut run = Replay::with_hq(&mut world, &terrain, hq, stock.clone(), 1234).unwrap();
            apply(
                &mut run,
                Command::BeginLand {
                    player: 0,
                    at: hq.adjacent(Direction::SouthEast),
                },
            );
            for _ in 0..6 {
                apply(&mut run, build(Edit::Step(Direction::East)));
            }
            apply(&mut run, build(Edit::Finish));
            let mut c = Camera::at_site(run.world(), run.network(), at);
            let mut renderer = Renderer::new(run.world(), &g);
            let center = (W / 2, H / 2);
            assert_eq!(click(&mut ui, &run, &mut c, &flags, center), None);
            let tab = button(&ui, Action::Page(Page::Build(kind.size())));
            assert_eq!(click(&mut ui, &run, &mut c, &flags, tab), None);
            let cmd = Command::Found {
                player: 0,
                at,
                kind,
            };
            let pos = button(&ui, Action::Issue(cmd));
            assert_eq!(click(&mut ui, &run, &mut c, &flags, pos), Some(cmd));
            apply(&mut run, cmd);
            assert_eq!(click(&mut ui, &run, &mut c, &flags, center), None);
            assert!(ui.menu.as_ref().unwrap().page == Page::Site);
            renderer.draw_play(c, 3, &run, &flags, &workers, &ui);
            for _ in 0..14000 {
                run.step();
            }
            let l = run.logistics().unwrap();
            let b = l.building_at(at).unwrap();
            assert!(
                b.stage == Stage::Ready && b.staffed(),
                "{kind:?} {:?}",
                b.blocked
            );
            assert_eq!(l.economy().built, 1);
            let before = run.checkpoint();
            assert_eq!(
                ui.input(&run, &mut c, &flags, Some(center), false, false),
                None
            );
            let menu = ui.menu.as_ref().unwrap();
            assert_eq!(menu.title, HOUSE + kind as usize);
            assert!(
                menu.page
                    == if kind.store() {
                        Page::Stock(false)
                    } else {
                        Page::Workshop
                    }
            );
            let hash = |frame: &[u32]| {
                frame.iter().fold(0xcbf29ce484222325u64, |h, &p| {
                    (h ^ u64::from(p)).wrapping_mul(0x100000001b3)
                })
            };
            let value = hash(renderer.draw_play(c, 3, &run, &flags, &workers, &ui));
            assert_eq!(
                value,
                hash(Renderer::new(run.world(), &g).draw_play(c, 3, &run, &flags, &workers, &ui))
            );
            frames.push(value);
            let p = ui.menu.as_ref().unwrap().area.center();
            if kind.store() {
                let book = button(&ui, Action::Page(Page::Stock(true)));
                assert_eq!(click(&mut ui, &run, &mut c, &flags, book), None);
                renderer.draw_play(c, 3, &run, &flags, &workers, &ui);
            }
            for right in [true, false] {
                assert_eq!(ui.input(&run, &mut c, &flags, Some(p), false, right), None);
            }
            assert!(ui.menu.is_none());
            assert!(before == run.checkpoint());
        }
        // Native reference frames, not DOS captures.
        assert_eq!(
            frames,
            [
                0x1287175e808d773a,
                0x18ab16f694b852b9,
                0xa2038f96431566c6,
                0xeb05b1e98fee9637,
                0xa76447f44d432244,
                0x45853bae7ec4e1b9,
                0xbba6580467285824,
                0xa3f8b59a91001d3e,
                0x7043b8392f33436b,
                0x4c6ce8ddb467c8dd,
                0xe49e9a1f5bb578c,
                0x444ad45e794e7953,
                0x19e0927ef13dc38e,
                0x2851e0f148bfa04b,
                0x7a0e00efc2c5b9e0,
                0xa40380e9a1aed65
            ]
        );
    }
}
