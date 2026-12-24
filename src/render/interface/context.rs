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

fn near_headquarters(run: &Replay, mut n: Node) -> bool {
    let Some(l) = run.logistics() else {
        return false;
    };
    let world = run.world();
    for ring in 1..=4 {
        n = world.neighbour(n, Direction::NorthWest);
        for d in Direction::ALL {
            for _ in 0..ring {
                n = world.neighbour(n, d);
                if n == l.depot().position {
                    return true;
                }
            }
        }
    }
    false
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
                if l.depot().position == node {
                    m.area = placement(p, 167, 416);
                    m.title = HOUSE + HQ;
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
            if run.world().owner(node) != Some(0) {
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
            (167, 416, economy.unwrap().depot().flag)
        } else {
            (226, 194, economy.unwrap().building_at(n).unwrap().flag)
        };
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
            if page == Page::Workshop {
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
        let restricted = near_headquarters(run, n);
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
        // An unavailable forester stays grey and never becomes a native job.
        click!((729, 518));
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
