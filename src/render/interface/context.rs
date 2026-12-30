//! Gold activity pages and building windows. Layout is also the hit map.
//! Keep building type, picture number and native capabilities separate.
use super::*;
use crate::logistics::{campaign::Order, Job, Manage, Material, Policy, Stage, StockItem};

pub(super) const NAMES: usize = 65536;
pub(super) const HOUSE: usize = NAMES + 50;
pub(super) const HQ: usize = 24;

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
    Reserve,
    Destroy(bool),
    Attack,
    Watch(u8, u8),
}

#[derive(Clone, PartialEq, Eq)]
pub(super) enum Action {
    Disabled,
    Page(Page),
    Issue(Command),
    Stay(Command),
    Mode(Policy),
    SelectAll(FlagId, bool),
    HouseLabels,
    Observe,
    Follow,
    RenameHarbor,
    Count(u8),
    Strong(bool),
    Confirm(Node, bool),
    Goto(Node),
    Help(usize),
    Close,
    Roll,
    Move,
}

// Keep the picture's meaning even if an unavailable action has been
// replaced by Disabled. Discriminants are the installed Gold fallback.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Shared {
    Help = 3,
    Demolish = 5,
    Strong = 12,
    Weak = 13,
    Confirm = 14,
    Cancel = 22,
    Page = 66,
    Go = 89,
    Increase = 120,
    Decrease = 121,
    Expedition = 158,
    ProductionEnabled = 178,
    ProductionStopped = 179,
    Export = 193,
    Stop = 194,
    ShipMode = 200,
    BoatMode = 201,
    Apply = 205,
}

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Shared(Shared),
    Io(u8),
    Coin(bool),
    Cell,
    Label(&'static str),
    Sign(bool),
    House(usize),
    Tab(u8, bool),
}

#[derive(Clone)]
pub(super) struct Button {
    pub rect: Rect,
    pub icon: Icon,
    pub tip: usize,
    pub action: Action,
}

// An entrance can outlive a demolition. Check the inspected building
// as well as its location, even while a button is held or a panel folded.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Subject {
    Headquarters(FlagId),
    Building(FlagId, BuildingKind, Option<u64>),
}

impl Subject {
    fn at(run: &Replay, n: Node) -> Option<Self> {
        if run.campaign().is_some_and(|c| c.lost_post(n)) {
            return None;
        }
        let l = run.logistics()?;
        if let Some(b) = l.building_at(n) {
            Some(Self::Building(b.flag, b.kind, b.completed))
        } else {
            l.depot_at(n).map(|d| Self::Headquarters(d.flag))
        }
    }
}

pub(super) struct Menu {
    subject: Option<Subject>,
    pub(super) size: Resolution,
    pub node: Node,
    pub area: Rect,
    pub title: usize,
    pub page: Page,
    pub buttons: Vec<Button>,
    pub folded: bool,
    pub pressed: Option<Action>,
    pub restore: Option<Point>,
    pub focus: Option<Point>,
    pub mode: Policy,
    pub all_on: bool,
    pub strong: bool,
    pub strength: u8,
    pub available: u8,
    follow: Option<(u8, crate::logistics::WorkerId)>,
    refreshed: u64,
    pub hover: bool,
    grip: Point,
    pub(super) height: i32,
}

pub(super) fn build(edit: Edit) -> Command {
    Command::Build { player: 0, edit }
}

fn placement(size: Resolution, (x, y): Point, w: i32, h: i32) -> Rect {
    let left = if x < size.w - w - 40 {
        x + 40
    } else {
        x - w - 40
    };
    Rect(
        left.clamp(0, (size.w - w).max(0)),
        (y - h / 2 - 10).clamp(0, (size.h - h).max(0)),
        w,
        h,
    )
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
    pub fn open(
        size: Resolution,
        run: &Replay,
        art: &InterfaceArt,
        node: Node,
        p: Point,
    ) -> Option<Self> {
        let net = run.network();
        let economy = run.logistics();
        let mut m = Self {
            size,
            subject: None,
            area: placement(size, p, 202, 78),
            node,
            title: 156,
            page: Page::Display,
            buttons: Vec::new(),
            grip: (0, 0),
            pressed: None,
            folded: false,
            height: 78,
            focus: None,
            mode: Policy::Export,
            all_on: false,
            strong: true,
            strength: 1,
            available: 0,
            follow: None,
            refreshed: run.simulation().ticks(),
            restore: None,
            hover: false,
        };
        if net.draft().is_none() {
            if run.campaign().is_some_and(|c| c.enemy_post(node)) {
                m.change(run, art, Page::Attack);
                return Some(m);
            }
            if run.campaign().is_some_and(|c| !c.seen(node)) {
                return None;
            }
            m.subject = Subject::at(run, node);
            if let Some(l) = economy.filter(|_| m.subject.is_some()) {
                if l.depot_at(node).is_some() {
                    m.area = placement(size, p, 167, 416);
                    m.title = HOUSE + l.building_at(node).map_or(HQ, |b| b.kind as usize);
                    m.layout(run, art, Some(Page::Stock(false)));
                    return Some(m);
                }
                if let Some(b) = l.building_at(node) {
                    m.area = placement(size, p, 226, 194);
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
            Some(Page::Destroy(remove)) => self.confirm(run, remove),
            Some(Page::Attack) => self.attack(run),
            Some(Page::Watch(size, zoom)) => self.watch(size, zoom),
            Some(page @ (Page::Stock(_) | Page::Reserve | Page::Site | Page::Workshop)) => {
                self.information(run, art, page)
            }
            _ => self.activity(run, art, requested),
        };
        self.fit();
    }
    pub fn is_activity(&self) -> bool {
        self.subject.is_none() && !matches!(self.page, Page::Watch(..))
    }

    fn watch(&mut self, size: u8, zoom: u8) -> i32 {
        self.page = Page::Watch(size, zoom);
        self.title = 158;
        let (w, h) = [(262, 192), (302, 248), (342, 312)][usize::from(size)];
        self.area.2 = w;
        self.area.0 = self.area.0.clamp(0, (self.size.w - w).max(0));
        for (i, (icon, tip, action)) in [
            (
                Icon::Io(18),
                206,
                Action::Page(Page::Watch(size, (zoom + 1) % 3)),
            ),
            (Icon::Io(25), 207, Action::Follow),
            (Icon::Shared(Shared::Go), 219, Action::Goto(self.node)),
            (
                Icon::Io(91),
                0,
                Action::Page(Page::Watch((size + 1) % 3, zoom)),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                Rect(w / 2 - 72 + i as i32 * 36, h - 50, 36, 36),
                icon,
                tip,
                action,
            );
        }
        h
    }

    pub fn follow_next(&mut self, run: &Replay) {
        use crate::logistics::{Duty, Task};
        let center =
            Camera::at_site(run.world(), run.network(), self.node).with_resolution(self.size);
        let mut candidates = Vec::new();
        for l in run
            .logistics()
            .into_iter()
            .chain(run.campaign().into_iter().flat_map(|c| c.opponents()))
        {
            for w in l.workers() {
                if matches!(w.duty, Duty::Workplace(_, Task::Inside | Task::Builder))
                    || run.campaign().is_some_and(|c| !c.seen(w.node))
                {
                    continue;
                }
                let (x, y) = center.screen(run.world(), run.network(), w.node);
                let key = (w.owner, w.id);
                candidates.push((
                    Some(key) == self.follow,
                    (x - self.size.w / 2).abs() + (y - self.size.h / 2).abs(),
                    key,
                ));
            }
        }
        self.follow = candidates.into_iter().min().map(|(_, _, key)| key);
    }

    pub fn refresh(&mut self, run: &Replay, art: &InterfaceArt) -> bool {
        if let Some(key) = self.follow {
            let at = run
                .logistics()
                .into_iter()
                .chain(run.campaign().into_iter().flat_map(|c| c.opponents()))
                .flat_map(|l| l.workers())
                .find(|w| (w.owner, w.id) == key)
                .map(|w| w.node);
            if let Some(at) = at.filter(|n| run.campaign().is_none_or(|c| c.seen(*n))) {
                if self.node != at {
                    self.node = at;
                    self.change(run, art, self.page);
                }
            } else {
                self.follow = None;
            }
        }
        if self.subject.is_some() && self.subject != Subject::at(run, self.node) {
            return false;
        }
        if self.page == Page::Attack && run.campaign().is_none_or(|c| !c.enemy_post(self.node)) {
            return false;
        }
        if self.page == Page::Roads && run.network().flag_at(self.node).is_none() {
            return false;
        }
        if self.page == Page::Draft && run.network().draft().is_none_or(|d| d.tip() != self.node) {
            return false;
        }
        // Gold closes the order before MakeReady. Drop any captured
        // button with it so the release cannot act on the new workplace.
        if self.page == Page::Site
            && run
                .logistics()
                .and_then(|l| l.building_at(self.node))
                .is_none_or(|b| b.stage == Stage::Ready)
        {
            return false;
        }
        if self.refreshed == run.simulation().ticks() || self.pressed.is_some() {
            return true;
        }
        let due = self.refreshed / 4 != run.simulation().ticks() / 4;
        self.refreshed = run.simulation().ticks();
        match self.page {
            Page::Roads | Page::Attack if !due => return true,
            Page::Roads | Page::Workshop | Page::Attack | Page::Site | Page::Stock(_) => {}
            _ => return true,
        }
        self.change(run, art, self.page);
        true
    }
    pub fn ask(&mut self, run: &Replay, art: &InterfaceArt, n: Node, remove: bool, p: Point) {
        self.node = n;
        self.subject = Subject::at(run, n);
        self.title = 197;
        self.area = placement(self.size, p, 200, 200);
        self.change(run, art, Page::Destroy(remove));
    }
    fn confirm(&mut self, run: &Replay, remove_flag: bool) -> i32 {
        self.page = Page::Destroy(remove_flag);
        let b = run.logistics().unwrap().building_at(self.node).unwrap();
        self.button(
            Rect(14, 140, 66, 40),
            Icon::Shared(Shared::Confirm),
            219,
            Action::Issue(Command::Demolish {
                at: self.node,
                entrance: b.flag,
                remove_flag,
            }),
        );
        self.button(
            Rect(82, 140, 66, 40),
            Icon::Shared(Shared::Cancel),
            219,
            Action::Close,
        );
        self.button(
            Rect(150, 140, 36, 40),
            Icon::Shared(Shared::Go),
            219,
            Action::Goto(self.node),
        );
        200
    }
    fn attack(&mut self, run: &Replay) -> i32 {
        self.page = Page::Attack;
        self.button(
            Rect(11, 21, 36, 44),
            Icon::Tab(7, true),
            236,
            Action::Page(Page::Attack),
        );
        self.button(
            Rect(47, 21, 36, 44),
            Icon::Tab(18, false),
            252,
            Action::Page(Page::Display),
        );
        let n =
            run.campaign()
                .unwrap()
                .attackers(run.network(), run.logistics().unwrap(), self.node);
        self.available = n;
        // FillAttack contributes its body to a direct page (no sub-row).
        if n == 0 {
            return 98 + 30;
        }
        self.strength = self.strength.min(n);
        self.button(
            Rect(13, 69, 24, 32),
            Icon::Shared(Shared::Decrease),
            270,
            Action::Count(self.strength.saturating_sub(1).max(1)),
        );
        self.button(
            Rect(97, 69, 24, 32),
            Icon::Shared(Shared::Increase),
            269,
            Action::Count(self.strength.saturating_add(1).min(n)),
        );
        for (x, id, tip, strong) in [
            (125, Shared::Strong, 267, true),
            (157, Shared::Weak, 268, false),
        ] {
            self.button(
                Rect(x, 69, 32, 32),
                Icon::Shared(id),
                tip,
                Action::Strong(strong),
            );
        }
        let count = i32::from(n.min(4));
        let step = 110 / count;
        for i in 0..count {
            let value = if i == 0 {
                1
            } else {
                i32::from(n) * (i + 1) / count
            };
            self.button(
                Rect(13 + i * step, 103, step, 30),
                Icon::Io(186 + i as u8),
                266,
                Action::Count(value as u8),
            );
        }
        self.button(
            Rect(125, 103, 64, 30),
            Icon::Io(7),
            271,
            Action::Issue(Command::Campaign(Order::Sortie(
                self.node,
                self.strength,
                self.strong,
            ))),
        );
        98 + 80
    }
    fn information(&mut self, run: &Replay, art: &InterfaceArt, page: Page) -> i32 {
        let n = self.node;
        let l = run.logistics().unwrap();
        self.page = page;
        let b = l.building_at(n);
        let store = matches!(page, Page::Stock(_) | Page::Reserve);
        let harbor = store && b.is_some_and(|b| b.kind == BuildingKind::Harbor);
        let (w, h, flag) = if store {
            (167, 416, l.depot_at(n).unwrap().flag)
        } else {
            let b = b.unwrap();
            let academy = b.kind == BuildingKind::Academy && page == Page::Workshop;
            (226, if academy { 278 } else { 194 }, b.flag)
        };
        self.area.2 = w;
        self.area.0 = self.area.0.clamp(0, (self.size.w - w).max(0));
        let go = run
            .network()
            .flag(flag)
            .map_or(Action::Disabled, |f| Action::Goto(f.position));
        self.button(
            Rect(w - 47, h - 47, 30, 32),
            Icon::Shared(Shared::Go),
            219,
            go,
        );
        self.button(
            Rect(16, h - 47, 30, 32),
            Icon::Shared(Shared::Help),
            504,
            Action::Help(self.title - HOUSE),
        );
        if b.is_some() {
            let action = if run.can_demolish(n) {
                Action::Confirm(n, false)
            } else {
                Action::Disabled
            };
            self.button(
                Rect(50, h - 47, 34, 32),
                Icon::Shared(Shared::Demolish),
                503,
                action,
            );
        }
        let stay = |m| Action::Stay(Command::Manage(m));
        if store {
            let hq = b.is_none();
            let next = match page {
                Page::Stock(false) => Page::Stock(true),
                Page::Stock(true) if hq => Page::Reserve,
                _ => Page::Stock(false),
            };
            self.button(
                if hq {
                    Rect(50, h - 47, 66, 32)
                } else {
                    Rect(84, h - 47, 34, 32)
                },
                Icon::Shared(Shared::Page),
                502,
                Action::Page(next),
            );
            let d = if harbor { 33 } else { 45 };
            let workers = page == Page::Stock(true);
            for (i, (icon, tip, action)) in [
                (Shared::Export, 547, Action::Mode(Policy::Export)),
                (Shared::Stop, 548, Action::Mode(Policy::Stop)),
                (Shared::Apply, 553, Action::SelectAll(flag, workers)),
            ]
            .into_iter()
            .enumerate()
            {
                self.button(
                    Rect(16 + (d + 2) * i as i32, h - 81, d - 2, 32),
                    Icon::Shared(icon),
                    tip,
                    if page == Page::Reserve {
                        Action::Disabled
                    } else {
                        action
                    },
                );
            }
            if harbor && run.campaign().is_some() {
                self.button(
                    Rect(16, h - 12, 135, 24),
                    Icon::Label("common.rename"),
                    0,
                    Action::RenameHarbor,
                );
                let action = if run.campaign().is_some_and(|c| c.preparing(flag)) {
                    Action::Disabled
                } else {
                    Action::Stay(Command::Campaign(Order::Expedition(n)))
                };
                self.button(
                    Rect(16 + (d + 2) * 3, h - 81, d - 2, 32),
                    Icon::Shared(Shared::Expedition),
                    535,
                    action,
                );
            }
            if page == Page::Reserve {
                for i in 0..5 {
                    for (x, up) in [(52, false), (116, true)] {
                        self.button(
                            Rect(x, 109 + 30 * i, 24, 24),
                            Icon::Sign(up),
                            NAMES + 142 + i as usize,
                            stay(Manage::Reserve(i as u8, up)),
                        );
                    }
                }
            } else {
                let jobs = art
                    .jobs
                    .iter()
                    .map(|&(j, _)| (StockItem::Worker(Job::ALL[j]), NAMES + 120 + j))
                    .take(if workers { 30 } else { 0 });
                let wares = Material::ALL
                    .into_iter()
                    .map(|m| (StockItem::Ware(m), NAMES + m as usize))
                    .take(if workers { 0 } else { 31 });
                for (i, (item, tip)) in jobs.chain(wares).enumerate() {
                    let (dx, dy) = stock_pos(i);
                    self.button(
                        // BLDWIN::Event uses BLDPIC's origin. FillWares
                        // offsets the separate hover region by (+4, -1).
                        Rect(11 + dx, 22 + dy, 28, 40),
                        Icon::Cell,
                        tip,
                        stay(Manage::Storage(flag, item, self.mode)),
                    );
                }
            }
        } else if page == Page::Workshop {
            let k = b.unwrap().kind;
            if k == BuildingKind::Academy {
                let target = l.academy_target(flag);
                for (x, up) in [(65, false), (137, true)] {
                    let places = if up {
                        target + 1
                    } else {
                        target.wrapping_sub(1)
                    };
                    let action = if places <= crate::logistics::ACADEMY_CAPACITY {
                        Action::Stay(Command::Academy {
                            entrance: flag,
                            places,
                        })
                    } else {
                        Action::Disabled
                    };
                    self.button(Rect(x, 195, 24, 24), Icon::Sign(up), self.title, action);
                }
            }
            if k.garrison() > 0 {
                let on = l.management().coins(flag);
                self.button(
                    Rect(90, h - 47, 32, 32),
                    Icon::Coin(on),
                    273,
                    stay(Manage::Coins(flag, !on)),
                );
            } else if k != BuildingKind::Lookout
                // BLDWIN omits the switch for the catapult. A native
                // game stopped under M014 must still be able to resume.
                && (k != BuildingKind::Catapult || !l.management().producing(flag))
            {
                let mut x = 90;
                if let Some(c) = run
                    .campaign()
                    .filter(|c| k == BuildingKind::Shipyard && c.ship_selection())
                {
                    let ship = c.building_ships(n);
                    self.button(
                        Rect(x, h - 47, 48, 32),
                        Icon::Shared(if ship {
                            Shared::ShipMode
                        } else {
                            Shared::BoatMode
                        }),
                        519,
                        Action::Stay(Command::Campaign(Order::Ships(n))),
                    );
                    x += 54;
                }
                let on = l.management().producing(flag);
                self.button(
                    Rect(x, h - 47, 32, 32),
                    Icon::Shared(if on {
                        Shared::ProductionEnabled
                    } else {
                        Shared::ProductionStopped
                    }),
                    545,
                    stay(Manage::Production(flag, !on)),
                );
            }
        }
        if harbor && run.campaign().is_some() {
            // Keep the Gold hover line and both inventory control rows intact.
            h + 26
        } else {
            h
        }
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
        if run.campaign().is_some_and(|c| c.enemy_post(n)) {
            pages.clear();
            pages.push((Page::Attack, 7, 236));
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
                    if let Some(l) =
                        economy.filter(|l| !l.has_headquarters() || id != l.depot().flag)
                    {
                        let remove = if let Some(b) = l.building(id) {
                            if run.can_demolish(b.position) {
                                Action::Confirm(b.position, true)
                            } else {
                                Action::Disabled
                            }
                        } else if l.protects(id) {
                            Action::Disabled
                        } else {
                            issue(Edit::RemoveFlag(id))
                        };
                        actions.push((100, 234, remove));
                        // Gold's MayGeologist and MayScout only exclude ready
                        // stores here. Resolving a worker and a route belongs
                        // to the simulation, never to the menu or its tips.
                        for (icon, tip, job, order) in [
                            (2, 254, Job::Geologist, Order::Survey(n)),
                            (78, 255, Job::Scout, Order::Scout(n)),
                        ] {
                            if l.can_expedition(net, n, job).is_ok() {
                                actions.push((icon, tip, Action::Issue(Command::Campaign(order))));
                            }
                        }
                    }
                }
            }
            Page::Display => actions.extend([
                (90, 158, Action::Observe),
                (161, 257, Action::HouseLabels),
                (
                    162,
                    258,
                    economy
                        .and_then(|l| l.depots().next())
                        .map_or(Action::Disabled, |d| Action::Goto(d.position)),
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
            let Some(kind) = BuildingKind::ALL.into_iter().find(|&k| k as usize == id) else {
                continue;
            };
            if run.campaign().is_some_and(|c| !c.permits(kind))
                || entry.size != selected
                || entry.locked
                || (entry.military && restricted)
                || (id == 23 && !run.world().harbor(n))
            {
                continue;
            }
            let action = economy
                .and_then(|l| l.plan_site(net, 0, n, kind).ok())
                .map(|_| kind)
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
        self.area.1 = self.area.1.clamp(0, (self.size.h - self.area.3).max(0));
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
            .map(|b| b.action.clone())
    }
    pub fn sample(&mut self, mouse: Option<Point>, click: bool, release: bool) -> Option<Action> {
        let hit = mouse.and_then(|p| self.hit(p));
        if click {
            self.pressed = hit.clone();
            if let Some((x, y)) = mouse {
                self.grip = (x - self.area.0, y - self.area.1);
            }
            // Stock cells act on EV_LDOWN. Capture through release to
            // avoid firing twice or handing a drag to a lower window.
            if matches!(
                hit,
                Some(Action::Stay(Command::Manage(Manage::Storage(..))))
            ) {
                return hit;
            }
        }
        if matches!(self.pressed, Some(Action::Move)) {
            if let Some((x, y)) = mouse {
                self.area.0 = (x - self.grip.0).clamp(0, (self.size.w - self.area.2).max(0));
                self.area.1 = (y - self.grip.1).clamp(0, (self.size.h - self.area.3).max(0));
            }
        }
        if release {
            let pressed = self.pressed.take()?;
            if matches!(pressed, Action::Stay(Command::Manage(Manage::Storage(..)))) {
                return None;
            }
            if hit.as_ref() == Some(&pressed) {
                // CONTROL::Event clears the tip on a captured release, even
                // when a disabled control suppresses its command.
                self.hover = false;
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
    fn corners_keep_context_windows_on_the_original_desktop_or_wide_map() {
        for size in Resolution::ALL {
            for x in [0, size.w / 2, size.w - 1] {
                for y in [0, size.h / 2, size.h - 1] {
                    for (w, h) in [(202, 218), (167, 416), (226, 194), (200, 200)] {
                        let Rect(l, t, r, b) = placement(size, (x, y), w, h);
                        assert_eq!((r, b), (w, h));
                        assert!(size.contains((l, t)) && size.contains((l + w - 1, t + h - 1)));
                    }
                }
            }
        }
    }

    #[test]
    fn original_placement_and_inventory_geometry() {
        assert_eq!(
            placement(Resolution::default(), (467, 310), 167, 416)
                .offset(50, 369, 66, 32)
                .center(),
            (590, 477)
        );
        assert_eq!(
            placement(Resolution::default(), (W - 1, H - 1), 226, 194).center(),
            (W - 154, H - 97)
        );
        assert_eq!(
            placement(Resolution::default(), (428, 412), 226, 194).center(),
            (581, 402)
        );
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
        assert_eq!(art.labels[&254], b"Gelehrten rufen");
        assert_eq!(art.labels[&255], b"Erkunder aussenden");
        assert_eq!(art.labels[&(NAMES + 142)], b"Sch\x81tze");
        for (tip, width) in [(254, 107), (255, 141)] {
            let advance: i32 = art.labels[&tip]
                .iter()
                .map(|&c| art.font[(c - 32) as usize].as_ref().unwrap().0)
                .sum();
            assert_eq!(advance, width);
        }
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
            let mut menu = Menu::open(Resolution::default(), &run, &art, n, click).unwrap();
            if ground == 0 {
                assert!(menu.page == Page::Build(Size::Small));
                let first = menu.focus.unwrap();
                assert!(matches!(
                    menu.hit(first),
                    Some(Action::Page(Page::Build(Size::Small)))
                ));
                for (size, total) in [(Size::Small, 9), (Size::Medium, 13), (Size::Large, 5)] {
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
            assert!(field(Resolution::default(), rect.center()) && !rect.contains(click));
            assert!(flag.action == Action::Issue(build(Edit::Place(n))));
        }
        let rock = WorldRules::uniform_fixture(Ground::Mountain1);
        let run = Replay::new(Queries::new(&world, &rock), 1234);
        let m = Menu::open(Resolution::default(), &run, &art, n, (500, 400)).unwrap();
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
            ui.menu().unwrap().hit((729, 518)),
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
            let m = ui.menu().unwrap();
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
                assert!(ui.menu().unwrap().page == Page::Stock(true));
                click!((538, 477));
                assert!(matches!(
                    ui.desktop.front().map(|w| w.view),
                    Some(View::Help(_))
                ));
                input!((480, 62), false, true);
                input!((480, 62), false, false);
                assert!(
                    !matches!(ui.desktop.front().map(|w| w.view), Some(View::Help(_)))
                        && ui.selection().is_some()
                );
            } else {
                click!((534, 466));
                assert!(ui.selection().is_some());
            }
            let over = ui.menu().unwrap().area.center();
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
        let m = ui.menu().unwrap();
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
                Outcome::Build(Ok(_)) | Outcome::Found(Ok(_)) | Outcome::Campaign(Ok(()))
            ),
            "{events:?}"
        );
    }

    #[test]
    #[ignore = "requires installed Gold art"]
    fn zoom_preserves_active_placement_road_and_scaled_button_hits() {
        placement_and_road(&Default::default());
    }

    #[test]
    #[ignore = "requires installed Gold art and Cozy"]
    fn visual_sakura_placement_and_road() {
        use crate::assets::{VisualProfile, Visuals};
        placement_and_road(
            &Visuals::load(VisualProfile::Cozy, std::path::Path::new("visuals/cozy")).unwrap(),
        );
    }

    fn placement_and_road(visuals: &crate::assets::Visuals) {
        use crate::render::{UiScale, Zoom};
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let g = Graphics::load(&root, 0).unwrap().with_visuals(visuals);
        let flags = FlagSprites::load(&root, 0).unwrap();
        let stock = GoldStart::load(&root, Stock::High).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let hq = Node { x: 16, y: 16 };
        let site = Node { x: 20, y: 16 };
        let gate = site.adjacent(Direction::SouthEast);
        let size = Resolution::ALL[5];
        for z in Zoom::ALL {
            let mut world = World::new(32, 32).unwrap();
            let mut run = Replay::with_hq(&mut world, &rules, hq, stock.clone(), 1234).unwrap();
            run.initialize_reserve();
            let mut ui = Interface::with_resolution(InterfaceArt::load(&root, &g).unwrap(), size);
            ui.set_ui_scale(UiScale::Large);
            let mut c = Camera::at(run.world(), site)
                .with_resolution(size)
                .with_zoom(z);
            assert!(ui.zoom_target(size.center(), &run));
            assert!(!ui.zoom_target(ui.layout.screen(panel(ui.size, 2).center()), &run));
            assert_eq!(click(&mut ui, &run, &mut c, &flags, size.center()), None);
            assert_eq!(ui.selection(), Some(site));
            let found = Command::Found {
                player: 0,
                at: site,
                kind: Woodcutter,
            };
            let p = ui.layout.screen(button(&ui, Action::Issue(found.clone())));
            assert!(!ui.zoom_target(p, &run));
            let before = run.checkpoint();
            c.zoom_at(run.world(), z.step(z != Zoom::ALL[5]), size.center());
            assert_eq!(
                ui.layout.screen(button(&ui, Action::Issue(found.clone()))),
                p
            );
            assert_eq!(click(&mut ui, &run, &mut c, &flags, p), Some(found.clone()));
            assert!(before == run.checkpoint());
            apply(&mut run, found);
            let f = run.logistics().unwrap().depot().flag;
            let at = run.network().flag(f).unwrap().position;
            c = Camera::at_site(run.world(), run.network(), at)
                .with_resolution(size)
                .with_zoom(z);
            // The host consumes focus after the press and before release.
            ui.reposition_pointer(|_| true);
            assert_eq!(
                ui.input(&run, &mut c, &flags, Some(size.center()), true, false),
                None
            );
            let begin = build(Edit::Begin(f, Kind::Land));
            let p = ui.layout.screen(button(&ui, Action::Issue(begin.clone())));
            ui.reposition_pointer(|q| q == p);
            assert_eq!(ui.world_mouse, Some(p));
            assert_eq!(ui.input(&run, &mut c, &flags, Some(p), false, false), None);
            assert_eq!(click(&mut ui, &run, &mut c, &flags, p), Some(begin.clone()));
            apply(&mut run, begin);
            let state = run.checkpoint();
            for next in Zoom::ALL {
                c.zoom_at(run.world(), next, size.center());
            }
            c = c.with_zoom(z);
            assert!(state == run.checkpoint());
            let p = c.screen(run.world(), run.network(), gate);
            let path = Command::RoadTo {
                player: 0,
                at: gate,
            };
            assert_eq!(
                ui.input(&run, &mut c, &flags, Some(p), true, false),
                Some(path.clone())
            );
            apply(&mut run, path);
            assert!(run.network().draft().is_none());
        }
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn busy_entrance_keeps_gold_specialist_tips_and_one_order_per_release() {
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let g = Graphics::load(&root, 0).unwrap();
        let flags = FlagSprites::load(&root, 0).unwrap();
        let mut ui = Interface::new(InterfaceArt::load(&root, &g).unwrap());
        let mut world = World::new(32, 32).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let hq = Node { x: 16, y: 16 };
        let stock = GoldStart::load(&root, Stock::High).unwrap();
        let mut run = Replay::with_hq(&mut world, &rules, hq, stock, 1234).unwrap();
        let home = run.logistics().unwrap().depot().flag;
        let start = run.network().flag(home).unwrap().position;
        let gate = start.adjacent(Direction::East).adjacent(Direction::East);
        let menu = Menu::open(Resolution::default(), &run, &ui.art, start, (512, 384)).unwrap();
        assert!(menu.buttons.iter().all(|b| !matches!(b.tip, 254 | 255)));
        for edit in [
            Edit::Begin(home, Kind::Land),
            Edit::Step(Direction::East),
            Edit::Step(Direction::East),
            Edit::Finish,
        ] {
            apply(&mut run, build(edit));
        }
        for _ in 0..128 {
            if run.logistics().unwrap().depot().door_open() {
                break;
            }
            run.step();
        }
        assert!(run.logistics().unwrap().depot().door_open());
        let mut c = Camera::at_site(run.world(), run.network(), gate);
        let origin = c.screen(run.world(), run.network(), gate);
        let before = run.checkpoint();
        let mut orders = Vec::new();
        // Freeze the replay as the host does while paused. The only possible
        // change is the command returned to the host on a matching release.
        for (tip, icon, order, expected_crc) in [
            (254, 2, Order::Survey(gate), 0x8841_ab96),
            (255, 78, Order::Scout(gate), 0xa4a2_dbfc),
        ] {
            assert_eq!(
                ui.input(&run, &mut c, &flags, Some(origin), true, false),
                None
            );
            let road = button(
                &ui,
                Action::Issue(build(Edit::Begin(
                    run.network().flag_at(gate).unwrap(),
                    Kind::Land,
                ))),
            );
            ui.reposition_pointer(|p| p == road);
            assert_eq!(ui.mouse, Some(road));
            assert_eq!(
                ui.input(&run, &mut c, &flags, Some(road), false, false),
                None
            );
            let m = ui.menu().unwrap();
            let b = m.buttons.iter().find(|b| b.tip == tip).unwrap();
            assert!(matches!(b.icon, Icon::Io(id) if id == icon));
            // Hover high enough that the hand does not cover the tip line.
            let r = m.absolute(b.rect);
            let p = (r.0 + 2, r.1 + 2);
            let Rect(x, y, w, h) = m.area.offset(11, 107, 180, 14);
            assert_eq!(ui.input(&run, &mut c, &flags, Some(p), false, false), None);
            let mut frame = Surface::new(Resolution::default(), 0);
            ui.draw(&mut frame, &g, c, &run, (&flags, None), || None);
            let mut hash = crc32fast::Hasher::new();
            for row in y..y + h {
                let i = row as usize * WIDTH + x as usize;
                hash.update(&frame[i..i + w as usize]);
            }
            assert_eq!(hash.finalize(), expected_crc);
            // Dragging off cannot issue either action. Repeated sampling of
            // the next press and release must issue exactly one.
            assert_eq!(ui.input(&run, &mut c, &flags, Some(p), true, false), None);
            assert_eq!(
                ui.input(&run, &mut c, &flags, Some(road), false, false),
                None
            );
            let commands = [true, true, true, false, false]
                .map(|down| ui.input(&run, &mut c, &flags, Some(p), down, false));
            assert_eq!(
                commands,
                [None, None, None, Some(Command::Campaign(order)), None]
            );
            orders.extend(commands.into_iter().flatten());
            assert!(ui.menu().is_none());
            ui.reposition_pointer(|p| p == origin);
            assert_eq!(ui.mouse, Some(origin));
        }
        assert!(run.checkpoint() == before);

        // Submit the same two releases together to the next running tick.
        // The carrier is still leaving when both specialist orders arrive.
        let tick = run.simulation().ticks() + 1;
        for (sequence, command) in orders.into_iter().enumerate() {
            run.schedule(
                Stamp {
                    tick,
                    sequence: sequence as u32,
                },
                command,
            )
            .unwrap();
        }
        let events = run.step();
        assert_eq!(events.len(), 2);
        assert!(events
            .iter()
            .all(|e| e.outcome == Outcome::Campaign(Ok(()))));
        let mut walked = [false; 2];
        for _ in 0..256 {
            for worker in run
                .logistics()
                .unwrap()
                .expeditions()
                .filter(|w| w.at != hq)
            {
                match worker.job {
                    Job::Geologist => walked[0] = true,
                    Job::Scout => walked[1] = true,
                    _ => panic!("unexpected expedition job"),
                }
            }
            run.step();
        }
        assert_eq!(walked, [true; 2]);
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn settlement_controls_match_ordered_headless_and_restored_play() {
        use crate::sim::replay::save::{Save, Scenario};
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let g = Graphics::load(&root, 0).unwrap();
        let flags = FlagSprites::load(&root, 0).unwrap();
        let workers = Workers::load(&root, &g, &flags).unwrap();
        let mut ui = Interface::new(InterfaceArt::load(&root, &g).unwrap());
        let stock = GoldStart::load(&root, Stock::High).unwrap();
        let mut world = World::new(32, 32).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let hq = Node { x: 16, y: 16 };
        let site = Node { x: 20, y: 16 };
        let gate = site.adjacent(Direction::SouthEast);
        let mut run = Replay::with_hq(&mut world, &rules, hq, stock, 1234).unwrap();
        run.initialize_reserve();
        let snapshot = |r: &Replay| {
            Save::capture(r, "PLAYER.WLD", Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap()
        };
        let mut headless = Save::decode(&snapshot(&run)).unwrap().resume(&run).unwrap();
        let mut c: Camera;
        let mut renderer = Renderer::new(run.world(), &g);
        let center = (W / 2, H / 2);
        let mut total = 0;
        macro_rules! left {
            ($p:expr) => {{
                let p = $p;
                let down = ui.input(&run, &mut c, &flags, Some(p), true, false);
                assert!(ui
                    .input(&run, &mut c, &flags, Some(p), true, false)
                    .is_none());
                let up = ui.input(&run, &mut c, &flags, Some(p), false, false);
                assert!(down.is_none() || up.is_none());
                down.or(up)
            }};
        }
        macro_rules! open {
            ($n:expr) => {{
                c = Camera::at_site(run.world(), run.network(), $n);
                assert_eq!(left!(center), None);
                assert_eq!(ui.selection(), Some($n));
                renderer.draw_play(c, 3, &run, &flags, &workers, &ui);
            }};
        }
        macro_rules! order {
            ($actual:expr,$expected:expr) => {{
                let expected = $expected;
                let cmd = $actual.expect("mouse order");
                assert_eq!(cmd, expected);
                let stamp = Stamp {
                    tick: run.simulation().ticks() + 1,
                    sequence: 0,
                };
                run.schedule(stamp, cmd).unwrap();
                headless.schedule(stamp, expected).unwrap();
                let result = run.step();
                assert_eq!(result, headless.step());
                assert!(
                    matches!(
                        result[0].outcome,
                        Outcome::Campaign(Ok(())) | Outcome::Build(Ok(_)) | Outcome::Found(Ok(_))
                    ),
                    "{result:?}"
                );
                assert!(headless.checkpoint() == run.checkpoint());
                total += 1;
            }};
        }
        macro_rules! act {
            ($action:expr) => {{
                let p = button(&ui, $action);
                left!(p)
            }};
        }
        macro_rules! close {
            ($p:expr) => {{
                let p = $p;
                let before = run.checkpoint();
                for right in [true, true, false] {
                    assert_eq!(ui.input(&run, &mut c, &flags, Some(p), false, right), None);
                }
                assert!(before == run.checkpoint());
            }};
        }
        macro_rules! wait {
            ($n:expr) => {{
                for _ in 0..$n {
                    run.step();
                    headless.step();
                }
                assert!(run.checkpoint() == headless.checkpoint());
            }};
        }
        for cancel in [true, false] {
            open!(site);
            let found = Command::Found {
                player: 0,
                at: site,
                kind: Woodcutter,
            };
            order!(act!(Action::Issue(found)), found.clone());
            let f = run.network().flag_at(gate).unwrap();
            if !cancel {
                let h = run.logistics().unwrap().depot().flag;
                open!(hq.adjacent(Direction::SouthEast));
                let start = build(Edit::Begin(h, Kind::Land));
                order!(act!(Action::Issue(start)), start.clone());
                order!(
                    left!(c.screen(run.world(), run.network(), gate)),
                    Command::RoadTo {
                        player: 0,
                        at: gate
                    }
                );
                wait!(12_000);
                assert!(run.logistics().unwrap().building(f).unwrap().staffed());
                for order in [Order::Survey(gate), Order::Scout(gate)] {
                    open!(gate);
                    let command = Command::Campaign(order);
                    order!(act!(Action::Issue(command)), command.clone());
                    wait!(32);
                }
                let bytes = snapshot(&run);
                // Active road use is persisted alongside both expeditions.
                assert_eq!(&bytes[8..10], &8u16.to_le_bytes());
                run = Save::decode(&bytes).unwrap().resume(&run).unwrap();
                assert!(headless.checkpoint() == run.checkpoint());
                ui.after_load();
                open!(site);
                let menu = ui.menu().unwrap();
                let switch = menu.buttons.iter().find(|b| b.tip == 545).unwrap();
                assert!(matches!(
                    switch.icon,
                    Icon::Shared(Shared::ProductionEnabled)
                ));
                let stop = Command::Manage(Manage::Production(f, false));
                order!(act!(Action::Stay(stop)), stop.clone());
                assert!(!run.logistics().unwrap().management().producing(f));
                close!(ui.menu().unwrap().area.center());
            }
            open!(site);
            assert_eq!(act!(Action::Confirm(site, false)), None);
            renderer.draw_play(c, 3, &run, &flags, &workers, &ui);
            close!(ui.menu().unwrap().area.center());
            assert!(run.logistics().unwrap().building(f).is_some());
            open!(site);
            assert_eq!(act!(Action::Confirm(site, false)), None);
            let remove = Command::Demolish {
                at: site,
                entrance: f,
                remove_flag: false,
            };
            order!(act!(Action::Issue(remove)), remove.clone());
            assert!(run.logistics().unwrap().building(f).is_none());
            assert_eq!(run.network().flag_at(gate), Some(f));
        }
        let road = site.adjacent(Direction::SouthWest);
        let id = run.network().road_at(road).unwrap();
        open!(road);
        if ui.menu().unwrap().page != Page::Dig {
            assert_eq!(act!(Action::Page(Page::Dig)), None);
        }
        order!(
            act!(Action::Issue(build(Edit::RemoveRoad(id)))),
            build(Edit::RemoveRoad(id))
        );
        run = Save::decode(&snapshot(&run)).unwrap().resume(&run).unwrap();
        wait!(6000);
        open!(gate);
        // The disconnected flag still offers both orders. No attempted
        // recruitment is needed to open or dismiss its menu.
        for order in [Order::Survey(gate), Order::Scout(gate)] {
            button(&ui, Action::Issue(Command::Campaign(order)));
        }
        close!(ui.menu().unwrap().area.center());
        open!(hq);
        let h = run.logistics().unwrap().depot().flag;
        assert_eq!(act!(Action::Mode(Policy::Stop)), None);
        let settings = Command::Manage(Manage::Storage(
            h,
            StockItem::Ware(Material::Log),
            Policy::Stop,
        ));
        order!(act!(Action::Stay(settings)), settings.clone());
        assert_eq!(act!(Action::Page(Page::Stock(true))), None);
        assert_eq!(act!(Action::Page(Page::Reserve)), None);
        let reserve = ui.menu().unwrap();
        for b in &reserve.buttons {
            if let Action::Stay(Command::Manage(Manage::Reserve(rank, _))) = b.action {
                assert_eq!(b.tip, NAMES + 142 + usize::from(rank));
            }
        }
        let disabled = button(&ui, Action::Disabled);
        assert_eq!(left!(disabled), None);
        assert!(ui.menu().unwrap().page == Page::Reserve);
        assert!(!ui.menu().unwrap().hover);
        let more = Command::Manage(Manage::Reserve(0, true));
        order!(act!(Action::Stay(more)), more.clone());
        close!(ui.menu().unwrap().area.center());
        assert_eq!(left!(panel(Resolution::default(), 1).center()), None);
        for (main, ctrl, expected) in [
            ((512, 405), (457, 273), Manage::Military(0, false)),
            ((512, 308), (561, 463), Manage::Transport(4, 0)),
        ] {
            assert_eq!(left!(main), None);
            renderer.draw_play(c, 3, &run, &flags, &workers, &ui);
            order!(left!(ctrl), Command::Manage(expected));
            close!(center);
        }
        close!(center);
        assert!(ui.desktop.stack.is_empty());
        assert_eq!(snapshot(&headless), snapshot(&run));
        eprintln!(
            "M012 mouse and ordered replay matched {total} orders at tick {}",
            run.simulation().ticks()
        );
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn catapult_window_tracks_delivered_stones_and_can_resume_a_legacy_stop() {
        check_workshop_stock(Catapult, Material::Stone, 4);
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn academy_window_lights_only_delivered_coins_and_can_resume() {
        check_workshop_stock(Academy, Material::Coin, 6);
    }

    fn check_workshop_stock(kind: BuildingKind, material: Material, slots: u8) {
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let g = Graphics::load(&root, 0).unwrap();
        let flags = FlagSprites::load(&root, 0).unwrap();
        let workers = Workers::load(&root, &g, &flags).unwrap();
        let mut ui = Interface::new(InterfaceArt::load(&root, &g).unwrap());
        let mut world = World::new(32, 32).unwrap();
        let terrain = WorldRules::uniform_fixture(Ground::Meadow);
        let hq = Node { x: 16, y: 16 };
        let at = Node { x: 22, y: 16 };
        let mut stock = GoldStart::load(&root, Stock::High).unwrap();
        if kind == Academy {
            stock.inventory.wares[Material::Coin as usize] = 80;
            stock.inventory.workers[Job::Private as usize] = 60;
        }
        let mut run = Replay::with_hq(&mut world, &terrain, hq, stock, 1234).unwrap();
        apply(
            &mut run,
            Command::Found {
                player: 0,
                at,
                kind,
            },
        );
        apply(
            &mut run,
            Command::BeginLand {
                player: 0,
                at: at.adjacent(Direction::SouthEast),
            },
        );
        apply(
            &mut run,
            Command::RoadTo {
                player: 0,
                at: hq.adjacent(Direction::SouthEast),
            },
        );
        let mut c = Camera::at_site(run.world(), run.network(), at);
        let mut renderer = Renderer::new(run.world(), &g);
        let id = material as usize;
        let icon = g.shape(ui.art.wares[id]).unwrap();
        let flag = run.logistics().unwrap().building_at(at).unwrap().flag;
        for count in 0..=slots {
            loop {
                let b = run.logistics().unwrap().building(flag).unwrap();
                if b.stage == Stage::Ready && b.stock[id] == count {
                    break;
                }
                assert!(run.simulation().ticks() < 18000, "{kind:?} stock {count}");
                run.step();
            }
            if count == 0 {
                assert_eq!(click(&mut ui, &run, &mut c, &flags, (W / 2, H / 2)), None);
            }
            let menu = ui.menu().unwrap();
            assert_eq!(menu.buttons.iter().any(|b| b.tip == 545), kind == Academy);
            let frame = renderer.draw_live_indexed(c, 3, &run, (&flags, &workers), &ui, || None);
            for slot in 0..slots {
                let x = menu.area.0 + 124 - 12 * i32::from(slots) + 24 * i32::from(slot);
                let y = menu.area.1 + 72;
                for span in &icon.spans {
                    let start = ((y + span.y) * W + x + span.x) as usize;
                    for (i, &color) in span.pixels.iter().enumerate() {
                        let dark = |v: u8| g.shadow[usize::from(v)];
                        let expected = if slot < count {
                            color
                        } else {
                            dark(dark(dark(color)))
                        };
                        assert_eq!(
                            frame.indices[start + i],
                            expected,
                            "stock {count} slot {slot}"
                        );
                    }
                }
            }
        }
        apply(&mut run, Command::Manage(Manage::Production(flag, false)));
        ui.input(&run, &mut c, &flags, None, false, false);
        let menu = ui.menu().unwrap();
        let switch = menu.buttons.iter().find(|b| b.tip == 545).unwrap();
        assert!(matches!(
            switch.icon,
            Icon::Shared(Shared::ProductionStopped)
        ));
        let resume = Command::Manage(Manage::Production(flag, true));
        let p = button(&ui, Action::Stay(resume.clone()));
        assert_eq!(
            click(&mut ui, &run, &mut c, &flags, p),
            Some(resume.clone())
        );
        apply(&mut run, resume);
        ui.input(&run, &mut c, &flags, None, false, false);
        assert_eq!(
            ui.menu().unwrap().buttons.iter().any(|b| b.tip == 545),
            kind == Academy
        );
        assert!(run.logistics().unwrap().management().producing(flag));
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
        assert_eq!(BuildingKind::ALL.len(), 32);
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
            let pos = button(&ui, Action::Issue(cmd.clone()));
            assert_eq!(click(&mut ui, &run, &mut c, &flags, pos), Some(cmd.clone()));
            apply(&mut run, cmd);
            let entrance = at.adjacent(Direction::SouthEast);
            let has_specialists = |run: &Replay, art: &InterfaceArt| {
                let menu = Menu::open(Resolution::default(), run, art, entrance, center).unwrap();
                menu.buttons
                    .iter()
                    .filter(|b| matches!(b.tip, 254 | 255))
                    .count()
            };
            assert_eq!(has_specialists(&run, &ui.art), 2);
            assert_eq!(click(&mut ui, &run, &mut c, &flags, center), None);
            assert!(ui.menu().unwrap().page == Page::Site);
            // Keep the existing whole-frame oracle for the inspection.
            // Isolate exactly the Post button, which was empty in M008.
            let Rect(px, py, pw, ph) = panel(ui.size, 3);
            let stride = ui.size.w;
            let ranges = || {
                (py..py + ph).map(|row| {
                    let first = (row * stride + px) as usize;
                    first..first + pw as usize
                })
            };
            let site = renderer.draw_play(c, 3, &run, &flags, &workers, &ui);
            let empty: Vec<_> = ranges().map(|r| site[r].to_vec()).collect();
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
            // Pin the simulation state behind the changed inspection frames.
            if kind == Forester {
                assert_eq!(l.production_stats().trees_planted, 33);
                for dir in [Direction::West, Direction::NorthWest, Direction::NorthEast] {
                    let rear = run.world().neighbour(at, dir);
                    assert_eq!(run.network().queries().object(rear) & 0xfc38, 0xc430);
                }
            }
            if kind.garrison() > 0 {
                assert!(!l.management().coins(b.flag), "{kind:?}");
            }
            if kind == Shipyard {
                // Refilling the board buffer sooner advances the shipwright's
                // pose at this fixed tick. Check what the window represents.
                let j = Material::Board as usize;
                assert_eq!(
                    (b.stock[j], b.inbound[j]),
                    (kind.capacity(Material::Board), 0)
                );
                assert_eq!(l.production_stats().produced[Material::Boat as usize], 14);
            }
            assert_eq!(
                has_specialists(&run, &ui.art),
                if kind.store() { 0 } else { 2 }
            );
            let before = run.checkpoint();
            assert_eq!(
                ui.input(&run, &mut c, &flags, Some(center), false, false),
                None
            );
            assert!(
                ui.menu().is_none(),
                "completed {kind:?} kept the order open"
            );
            assert_eq!(click(&mut ui, &run, &mut c, &flags, center), None);
            let menu = ui.menu().unwrap();
            assert_eq!(menu.title, HOUSE + kind as usize);
            // This settlement has no Roman campaign ship orders.
            assert!(!menu.buttons.iter().any(|b| b.tip == 519));
            if kind == Catapult {
                assert_eq!(b.stock[Material::Stone as usize], 4);
                assert!(!menu.buttons.iter().any(|button| button.tip == 545));
                assert!(menu.buttons.iter().any(|button| button.tip == 503));
                assert!(menu.buttons.iter().any(|button| button.tip == 219));
            }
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
            let mut inspection = renderer
                .draw_play(c, 3, &run, &flags, &workers, &ui)
                .to_vec();
            let received = matches!(
                kind,
                Quarry
                    | Storehouse
                    | Harbor
                    | Barracks
                    | Guardhouse
                    | Watchtower
                    | Fortress
                    | Lookout
            );
            assert_eq!(l.mailbox().fresh(), received, "{kind:?}");
            let mut changed = false;
            for (r, buttons) in ranges().zip(empty) {
                changed |= inspection[r.clone()] != buttons;
                inspection[r].copy_from_slice(&buttons);
            }
            assert_eq!(changed, received, "{kind:?} Post indicator");
            frames.push(hash(&inspection));
            // Cover the workshop or store, dismiss only the foreground
            // settings panel and compare the restored composition.
            ui.toggle_priorities();
            renderer.draw_play(c, 3, &run, &flags, &workers, &ui);
            assert_eq!(ui.selection(), Some(at));
            assert!(ui.dismiss());
            assert_eq!(
                hash(renderer.draw_play(c, 3, &run, &flags, &workers, &ui)),
                value
            );
            let p = ui.menu().unwrap().area.center();
            if kind.store() {
                let book = button(&ui, Action::Page(Page::Stock(true)));
                assert_eq!(click(&mut ui, &run, &mut c, &flags, book), None);
                renderer.draw_play(c, 3, &run, &flags, &workers, &ui);
            }
            for right in [true, false] {
                assert_eq!(ui.input(&run, &mut c, &flags, Some(p), false, right), None);
            }
            assert!(ui.menu().is_none());
            assert!(before == run.checkpoint());
            if kind.garrison() > 0 {
                let flag = run.logistics().unwrap().building_at(at).unwrap().flag;
                for _ in 0..2 {
                    assert_eq!(click(&mut ui, &run, &mut c, &flags, center), None);
                    let on = run.logistics().unwrap().management().coins(flag);
                    let menu = ui.menu().unwrap();
                    let coin = menu.buttons.iter().find(|b| b.tip == 273).unwrap();
                    assert!(matches!(coin.icon, Icon::Coin(value) if value == on));
                    let target = menu.absolute(coin.rect).center();
                    let cmd = Command::Manage(Manage::Coins(flag, !on));
                    assert_eq!(
                        click(&mut ui, &run, &mut c, &flags, target),
                        Some(cmd.clone())
                    );
                    apply(&mut run, cmd);
                    assert_eq!(run.logistics().unwrap().management().coins(flag), !on);
                    assert!(ui.dismiss());
                }
            }
        }
        // Full frames include the corrected M015.5 stone border and corner figures.
        assert_eq!(
            frames,
            [
                0xd44af65d68ca39fb,
                0x9c47760c6af8a290,
                0x17c4224869c511c9,
                0xeeef673ce5921ec4,
                0xbf276c791e09b27a,
                0xc3a2cc9615e2324f,
                0xc2662f8f9c6e54ad,
                0x0f5894bd44a5aa10,
                // Storehouse and harbor keep the raised, highlighted
                // export mode (DOS button crops in installation.rs).
                0xff1e3d5e053f3c1c,
                // The completed Roman harbor also shows its shared beacon.
                0x9c6f945adc12d993,
                0x5ad00e7c29ce2a18,
                0xdfff808c79d928c5,
                0x04c6f953fdd7e4be,
                0xc98c4296d422058f,
                0x1e468c82d832e861,
                // BLDWIN omits both the switch and gauge on catapults.
                0x2c94fb09ffb210ec,
            ]
        );
    }
}
