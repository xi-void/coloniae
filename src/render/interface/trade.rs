//! The draft, selection and map caches belong to one window. Only a
//! confirmed plan or an explicit fleet action enters the command stream.
use super::{
    context::{stock_pos, NAMES},
    minimap::Minimap,
    settings::Window,
    *,
};
use crate::logistics::{
    campaign::{Campaign, MaritimeOrder, NameTarget, Order, TradeOrder, TradeRoute},
    Job, Material, StockItem,
};
use minifb::Key;
mod captain;
pub(super) use captain::{Captain, ShipPage};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Page {
    #[default]
    Overview,
    Cargo,
    Ships,
    Delete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum List {
    Routes,
    Stops,
    Fleet,
    Choices,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Control {
    Scroll(List, bool),
    Route(u32),
    Stop(usize),
    Ship(usize),
    Choose(usize),
    Harbor(Node),
    Vessel(usize),
    Locate,
    Zoom,
    Details(bool),
    Register,
    Rename,
    NameRoute,
    New,
    Edit,
    Apply,
    Back,
    Pause,
    Remove,
    Confirm,
    Add,
    Replace,
    Drop,
    Move(bool),
    Cargo,
    Assign,
    Release,
    AcceptShip,
    Partner(bool),
    Unload(bool),
    Workers,
    AllGoods,
    Select(StockItem),
    Focus(StockItem),
    Maximum(u8),
    Adjust(bool),
    Wait(bool),
    Done,
    SaveName,
    CancelName,
    ResetName,
    Services,
    Direct(ShipPage),
    Summon,
    CancelOrder,
    FreeShip,
    Auto(bool),
    Clear,
}
use Control::*;

impl Control {
    pub fn tip(self) -> usize {
        match self {
            Select(StockItem::Ware(m)) | Focus(StockItem::Ware(m)) => NAMES + m as usize,
            Select(StockItem::Worker(j)) | Focus(StockItem::Worker(j)) => NAMES + 120 + j as usize,
            _ => 0,
        }
    }
}

pub(super) struct Naming {
    pub target: NameTarget,
    pub text: Vec<u8>,
    pub cursor: usize,
    pub selected: bool,
}

#[derive(Default)]
pub(super) struct Editor {
    pub page: Page,
    pub captain: Option<Box<Captain>>,
    pub port_name: bool,
    pub id: Option<u32>,
    pub draft: Option<TradeRoute>,
    pub name: Option<Vec<u8>>,
    pub naming: Option<Naming>,
    pub focus: Option<NameTarget>,
    pub side: usize,
    pub other: usize,
    pub unload: bool,
    pub workers: bool,
    pub item: Option<StockItem>,
    pub replacing: bool,
    pub map: Minimap,
    pub paths: Vec<Vec<Node>>,
    pub ports: Vec<(Node, bool)>,
    pub ships: Vec<usize>,
    ids: Vec<u32>,
    pub markers: Vec<(usize, Point)>,
    offset: [usize; 4],
    total: usize,
    origin: Option<Node>,
    previous: Option<u32>,
    world: Point,
    width: i32,
    height: i32,
    pub pending: Option<u64>,
    pub rejected: bool,
    pub paused: bool,
    pub detail: usize,
    pub details: Vec<(StockItem, u8, bool, Option<usize>)>,
    last_tick: Option<u64>,
}

pub(super) fn label(art: &InterfaceArt, c: &Campaign, target: NameTarget) -> Vec<u8> {
    if let Some(name) = c.maritime_name(target) {
        return name.to_vec();
    }
    match target {
        NameTarget::Ship(i) => {
            let mut n = art.labels[&(65536 + 200 + if i < 39 { i } else { 0 })].clone();
            if i >= 39 {
                n.extend(format!(" {}", i - 37).bytes());
            }
            n
        }
        NameTarget::Route(id) => art
            .catalog
            .format("trade.route_name", &[("id", id.to_string().as_bytes())]),
        NameTarget::Harbor(n) => art.catalog.format(
            "trade.port_name",
            &[
                ("x", n.x.to_string().as_bytes()),
                ("y", n.y.to_string().as_bytes()),
            ],
        ),
    }
}

fn harbors<'a>(run: &'a Replay<'_>) -> impl Iterator<Item = Node> + 'a {
    let l = run.logistics().unwrap();
    l.depots().filter_map(|d| {
        l.building(d.flag)
            .filter(|b| b.kind == BuildingKind::Harbor && d.owner == l.depot().owner)
            .map(|b| b.position)
    })
}

impl Editor {
    pub(super) fn resize(&mut self, w: i32, h: i32) {
        self.width = w;
        self.height = h;
        self.map.invalidate();
    }
    pub fn title<'a>(&self, art: &'a InterfaceArt) -> &'a [u8] {
        if self.naming.is_some() {
            return art.tr("common.change_name");
        }
        if let Some(v) = &self.captain {
            return v.title(art);
        }
        match self.page {
            Page::Cargo => art.tr("ship.hold"),
            Page::Ships => art.tr("trade.add_ship"),
            Page::Delete => art.tr("trade.delete_confirm"),
            _ if self.draft.is_some() => art.tr("trade.edit_title"),
            _ => art.tr("trade.title"),
        }
    }
    pub fn route<'a>(&'a self, c: &'a Campaign) -> Option<&'a TradeRoute> {
        self.draft
            .as_ref()
            .or_else(|| c.trade_routes().get(&self.id?))
    }
    pub fn chart(&self) -> Rect {
        if self.captain.is_some() {
            return Rect(16, 54, 328, 236);
        }
        if self.port_name {
            return Rect(0, 0, self.width, self.height);
        }
        Rect(15, 27, self.sidebar().0 - 23, self.height - 145)
    }
    pub fn sidebar(&self) -> Rect {
        let w = if self.width < 700 {
            310
        } else {
            (self.width * 2 / 5).clamp(340, 460)
        };
        Rect(self.width - w - 15, 26, w, self.height - 42)
    }
    pub fn rows(&self, list: List) -> usize {
        if self.captain.is_some() {
            return if list == List::Choices { 7 } else { 9 };
        }
        let extra = (self.height - 472).max(0) as usize;
        match list {
            List::Routes => 3 + extra / 100,
            List::Fleet => 2 + extra / 150,
            List::Stops => {
                (self.height as usize
                    - 148
                    - self.rows(List::Routes) * 22
                    - self.rows(List::Fleet) * 44)
                    / 40
            }
            List::Choices => (self.height as usize - 128) / 38,
        }
    }
    fn count(&self, list: List) -> usize {
        match list {
            List::Routes => self.ids.len(),
            List::Stops => self.total,
            List::Fleet => self.ships.len(),
            List::Choices => self.markers.len(),
        }
    }
    fn offset(&self, list: List) -> usize {
        self.offset[list as usize]
    }
    fn reveal(&mut self, list: List, index: usize) {
        let rows = self.rows(list);
        self.offset[list as usize] = self
            .offset(list)
            .clamp((index + 1).saturating_sub(rows), index);
    }
    pub fn selected_ship(&self) -> Option<usize> {
        if let Some(NameTarget::Ship(i)) = self.focus {
            Some(i)
        } else {
            None
        }
    }
    fn select_route(&mut self, c: &Campaign, id: Option<u32>) {
        self.replacing = false;
        self.detail = 0;
        self.id = id;
        self.offset[1..].fill(0);
        self.side = 0;
        self.focus = self
            .route(c)
            .and_then(|r| r.stops.first())
            .map(|s| NameTarget::Harbor(s.port));
        self.paths.clear();
        if let Some(i) = c.trade_routes().keys().position(|k| Some(*k) == id) {
            self.reveal(List::Routes, i);
        }
    }
    fn select_stop(&mut self, c: &Campaign, i: usize) {
        if let Some(r) = self.route(c) {
            let Some(s) = r.stops.get(i) else {
                return;
            };
            let (n, len) = (s.port, r.stops.len());
            self.detail = 0;
            self.side = i;
            self.other = (i + 1) % len;
            self.focus = Some(NameTarget::Harbor(n));
            self.reveal(List::Stops, i);
        }
    }
    pub fn columns(&self) -> usize {
        ((self.chart().2 - 54) / 76) as usize
    }
    fn cargo_details(&mut self, c: &Campaign) {
        let mut lines = std::mem::take(&mut self.details);
        lines.clear();
        if let Some(i) = self.selected_ship() {
            for item in c.manifest(i) {
                if let Some((_, n, _, _)) = lines.iter_mut().find(|line| line.0 == item) {
                    *n += 1;
                } else {
                    lines.push((item, 1, false, None));
                }
            }
        } else if let Some(plan) = self.route(c) {
            if let Some(stop) = plan
                .stops
                .get(self.side)
                .filter(|s| self.focus == Some(NameTarget::Harbor(s.port)))
            {
                for (i, s) in plan.stops.iter().enumerate() {
                    for r in s.loads.iter().filter(|r| r.to == stop.id) {
                        lines.push((r.item, r.limit, true, Some(i)));
                    }
                }
                for r in &stop.loads {
                    lines.push((r.item, r.limit, false, plan.index(r.to)));
                }
            }
        }
        self.detail = self
            .detail
            .min(lines.len().saturating_sub(1) / self.columns());
        self.details = lines;
    }
    pub fn refresh(&mut self, run: &Replay) {
        if self.last_tick.replace(run.simulation().ticks()) == Some(run.simulation().ticks()) {
            return;
        }
        let Some(c) = run.campaign() else {
            return;
        };
        if self.port_name {
            return;
        }
        if self.captain.is_some() {
            self.refresh_vessel(run, c);
            return;
        }
        if self.pending.is_some_and(|t| t < run.simulation().ticks()) {
            self.pending = None;
            if let Some(d) = &self.draft {
                if self
                    .id
                    .and_then(|id| c.trade_routes().get(&id))
                    .is_some_and(|r| {
                        (r.revision == d.revision.saturating_add(1) || r == d)
                            && r.stops == d.stops
                            && self.name.as_deref().is_none_or(|n| {
                                c.maritime_name(NameTarget::Route(self.id.unwrap())) == Some(n)
                            })
                    })
                {
                    self.draft = None;
                    self.name = None;
                    self.replacing = false;
                    self.rejected = false;
                    self.page = Page::Overview;
                } else {
                    self.rejected = true;
                }
            }
        }
        if self.draft.is_none()
            && self
                .id
                .is_some_and(|id| !c.trade_routes().contains_key(&id))
        {
            // A vanished route must not transfer its open delete or ship
            // confirmation to whichever service now comes first.
            self.page = Page::Overview;
            self.naming = None;
            self.select_route(c, c.trade_routes().keys().next().copied());
        }
        self.ids.clear();
        self.ids.extend(c.trade_routes().keys().copied());
        self.total = self.route(c).map_or(0, |r| r.stops.len());
        self.ports.clear();
        for p in harbors(run).filter(|&p| c.seen(p)) {
            let reachable = self.route(c).is_none_or(|r| {
                r.ports().any(|n| n == p) || {
                    c.can_add_port(run.network(), r, p, self.replacing.then_some(self.side))
                }
            });
            self.ports.push((p, reachable));
        }
        if self.map.region.is_some()
            && self
                .places(c)
                .any(|p| !self.chart().contains(self.project(p)))
        {
            self.fit(c);
        }
        self.cargo_details(c);
        self.ships.clear();
        self.markers.clear();
        for (i, v) in c.ships().iter().enumerate() {
            if self.id.is_some() && self.id == c.assigned_route(i) {
                self.ships.push(i);
            }
            self.mark_ship(i, v.position());
        }
        for list in [List::Routes, List::Stops, List::Fleet, List::Choices] {
            self.offset[list as usize] = self
                .offset(list)
                .min(self.count(list).saturating_sub(self.rows(list)));
        }
        if self.paths.is_empty() && self.total >= 2 {
            let r = self.route(c).unwrap();
            self.paths = r
                .stops
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    c.trade_path(
                        run.network(),
                        s.port,
                        r.stops[(i + 1) % r.stops.len()].port,
                        r,
                    )
                    .unwrap_or_default()
                })
                .collect();
        }
    }
    fn mark_ship(&mut self, i: usize, n: Node) {
        let (x, y) = self.project(n);
        let area = self.chart();
        let mut center = (x, y);
        // A moored vessel must not swallow a harbor's mouse target.
        for (dx, dy) in [
            (0, 0),
            (0, -21),
            (21, 0),
            (-21, 0),
            (21, -21),
            (-21, -21),
            (0, 36),
            (21, 36),
            (-21, 36),
        ] {
            let p = (
                (x + dx).clamp(area.0 + 9, area.0 + area.2 - 10),
                (y + dy).clamp(area.1 + 9, area.1 + area.3 - 10),
            );
            if !self.ports.iter().any(|&(n, _)| {
                let h = self.project(n);
                (p.0 - h.0).abs() < 22 && (p.1 - h.1).abs() < 21
            }) && !self
                .markers
                .iter()
                .any(|(_, q)| (q.0 - p.0).abs() < 18 && (q.1 - p.1).abs() < 18)
            {
                center = p;
                break;
            }
        }
        self.markers.push((i, center));
    }
    fn begin(&mut self, run: &Replay, new: bool) {
        let c = run.campaign().unwrap();
        self.previous = self.id;
        self.name = None;
        if new {
            let mut draft = TradeRoute::default();
            let origin = match self.focus {
                Some(NameTarget::Harbor(p)) => Some(p),
                _ => self.origin,
            };
            if let Some(n) = origin.filter(|p| harbors(run).any(|h| h == *p)) {
                draft.add(n);
            }
            self.select_route(c, Some(c.next_trade_id()));
            self.draft = Some(draft);
            self.select_stop(c, 0);
        } else {
            self.draft = self.route(c).cloned();
        }
    }
    pub fn pair(&self) -> Option<(usize, u32)> {
        let (a, b) = if self.unload {
            (self.other, self.side)
        } else {
            (self.side, self.other)
        };
        Some((a, self.draft.as_ref()?.stops.get(b)?.id))
    }
    pub fn limit(&self, item: StockItem) -> Option<u8> {
        let (a, to) = self.pair()?;
        self.draft.as_ref()?.stops.get(a)?.limit(to, item)
    }
    fn proposed(&self, control: Control) -> Option<(StockItem, Option<u8>)> {
        let item = if let Select(i) = control {
            i
        } else {
            self.item?
        };
        let now = self.limit(item);
        let limit = match control {
            Select(_) => now.is_none().then_some(0),
            Maximum(n) => Some(n),
            Adjust(true) => Some(now.unwrap_or(0).checked_add(1)?),
            // Some(0) means unlimited. Removing the last unit disables
            // this shipment instead of turning it into an unlimited one.
            Adjust(false) => Some(now?.checked_sub(1)?).filter(|&n| n != 0),
            _ => return None,
        };
        let (a, to) = self.pair()?;
        let s = &self.draft.as_ref()?.stops[a];
        let mut slots = 0;
        let mut unlimited = false;
        for n in s
            .loads
            .iter()
            .filter(|r| r.item != item || r.to != to)
            .map(|r| r.limit)
            .chain(limit)
        {
            slots += usize::from(n);
            unlimited |= n == 0;
        }
        (limit != now
            && slots + usize::from(unlimited) <= crate::logistics::campaign::SHIP_CAPACITY)
            .then_some((item, limit))
    }
    pub fn all(&self) -> bool {
        Material::ALL
            .iter()
            .all(|&m| self.limit(StockItem::Ware(m)).is_some())
    }
    pub fn enabled(&self, run: &Replay, ctl: Control) -> bool {
        if self.paused
            && (matches!(
                ctl,
                Apply | Pause | Confirm | Release | AcceptShip | Rename | ResetName
            ) || (self.draft.is_none() && matches!(ctl, NameRoute | SaveName)))
        {
            return false;
        }
        if self.pending.is_some() {
            return false;
        }
        if self.page != Page::Overview
            && matches!(
                ctl,
                Route(_)
                    | New
                    | Remove
                    | NameRoute
                    | Edit
                    | Pause
                    | Apply
                    | Move(_)
                    | Drop
                    | Replace
                    | Assign
                    | Release
                    | Add
                    | Cargo
                    | Ship(_)
                    | Stop(_)
            )
        {
            return false;
        }
        if self.naming.is_some() {
            return matches!(ctl, SaveName | CancelName | ResetName);
        }
        let Some(c) = run.campaign() else {
            return false;
        };
        if let Some(v) = &self.captain {
            return self.vessel_enabled(run, c, v, ctl);
        }
        let r = self.route(c);
        let draft = self.draft.is_some();
        let ship = self.selected_ship();
        match ctl {
            Scroll(l, next) => {
                if next {
                    self.offset(l) + self.rows(l) < self.count(l)
                } else {
                    self.offset(l) > 0
                }
            }
            Route(_) | New => !draft,
            Apply => r.is_some_and(|r| {
                r.valid_plan()
                    && c.can_plan(run.network(), r)
                    && r.ports().all(|n| self.ports.iter().any(|&(p, _)| p == n))
            }),
            Edit | Pause | Remove | Confirm | NameRoute => r.is_some(),
            Move(up) => {
                if up {
                    self.side > 0
                } else {
                    self.side + 1 < self.total
                }
            }
            Drop | Replace => self.total > 0,
            Cargo => self.total >= 2,
            Details(false) => self.detail > 0,
            Details(true) => (self.detail + 1) * self.columns() < self.details.len(),
            Add => r.is_some() && self.ports.iter().any(|&(p, _)| self.available(c, p)),
            Assign => r.is_some() && !draft,
            Release => {
                !draft && ship.is_some_and(|i| self.id.is_some() && c.assigned_route(i) == self.id)
            }
            AcceptShip => ship.zip(self.id).is_some_and(|(i, id)| {
                c.assigned_route(i) != Some(id) && c.can_assign(run.network(), i, id)
            }),
            Locate => self.focus.is_some(),
            Rename => {
                self.focus.is_some()
                    && (!draft || matches!(self.focus, Some(NameTarget::Harbor(_))))
            }
            Register => ship.is_some() && !draft,
            Select(_) | Maximum(_) | Adjust(_) => self.proposed(ctl).is_some(),
            Partner(_) => self.total > 2,
            AllGoods => !self.workers,
            _ => true,
        }
    }
    fn available(&self, c: &Campaign, p: Node) -> bool {
        self.ports.contains(&(p, true)) && self.route(c).is_some_and(|r| !r.ports().any(|n| n == p))
    }
    fn naming(&mut self, art: &InterfaceArt, c: &Campaign, target: NameTarget) {
        let text = if matches!(target, NameTarget::Route(_)) {
            self.name.clone()
        } else {
            None
        }
        .unwrap_or_else(|| label(art, c, target));
        self.naming = Some(Naming {
            target,
            cursor: text.len(),
            text,
            selected: true,
        });
    }
    fn finish_name(&mut self) -> Option<Command> {
        let n = self.naming.as_ref()?;
        let draft = self.draft.is_some() && matches!(n.target, NameTarget::Route(_));
        if self.paused && !draft {
            return None;
        }
        if n.text.iter().all(|&b| b == b' ') {
            return None;
        }
        let n = self.naming.take()?;
        if draft {
            self.name = Some(n.text);
            None
        } else {
            Some(Command::Maritime(Box::new(MaritimeOrder::Rename(
                n.target, n.text,
            ))))
        }
    }
    fn back(&mut self, c: &Campaign) {
        if self.naming.take().is_some() {
            return;
        }
        if self.page != Page::Overview {
            self.page = Page::Overview;
            return;
        }
        self.replacing = false;
        self.draft = None;
        self.name = None;
        self.rejected = false;
        self.select_route(c, self.previous);
    }
    fn activate(&mut self, art: &InterfaceArt, run: &Replay, ctl: Control) -> Option<Command> {
        let c = run.campaign()?;
        if self.captain.is_some()
            && !matches!(
                ctl,
                Rename | SaveName | CancelName | ResetName | Zoom | Workers | Scroll(..)
            )
        {
            return self.vessel_action(run, c, ctl);
        }
        let order = |o| Some(Command::Campaign(Order::Trade(o)));
        match ctl {
            Scroll(l, next) => {
                let offset = &mut self.offset[l as usize];
                if next {
                    *offset += 1;
                } else {
                    *offset -= 1;
                }
            }
            Route(id) => self.select_route(c, Some(id)),
            New | Edit => self.begin(run, ctl == New),
            Back | Done | CancelName => self.back(c),
            Apply => {
                self.pending = Some(run.simulation().ticks());
                return Some(Command::Maritime(Box::new(MaritimeOrder::Apply {
                    id: self.id?,
                    plan: self.draft.clone()?,
                    name: self.name.clone(),
                })));
            }
            Pause => return order(TradeOrder::Pause(self.id?, !self.route(c)?.paused)),
            Remove => self.page = Page::Delete,
            Confirm => {
                self.page = Page::Overview;
                return order(TradeOrder::Delete(self.id?));
            }
            Rename => self.naming(art, c, self.focus?),
            NameRoute => self.naming(art, c, NameTarget::Route(self.id?)),
            ResetName => {
                let key = self.naming.take()?.target;
                return Some(Command::Maritime(Box::new(MaritimeOrder::Rename(
                    key,
                    Vec::new(),
                ))));
            }
            SaveName => return self.finish_name(),
            Stop(i) => self.select_stop(c, i),
            Harbor(p) => {
                self.focus = Some(NameTarget::Harbor(p));
                if let Some(i) = self.route(c).and_then(|r| r.ports().position(|n| n == p)) {
                    self.select_stop(c, i);
                } else if self.draft.is_some() && self.available(c, p) {
                    self.add(c, p);
                }
            }
            Details(next) => {
                self.detail = if next {
                    self.detail + 1
                } else {
                    self.detail - 1
                }
            }
            Zoom => {
                if self.map.region.take().is_none() {
                    self.fit(c);
                }
                self.map.invalidate();
            }
            Add => {
                if self.draft.is_none() {
                    self.begin(run, false);
                }
                self.replacing = false;
                if let Some(NameTarget::Harbor(p)) = self.focus {
                    if self.available(c, p) {
                        self.add(c, p);
                    } else {
                        self.pick_next(c);
                    }
                } else {
                    self.pick_next(c);
                }
            }
            Replace => self.replacing = !self.replacing,
            Move(up) => {
                let to = if up { self.side - 1 } else { self.side + 1 };
                self.draft.as_mut()?.stops.swap(self.side, to);
                self.select_stop(c, to);
                self.paths.clear();
            }
            Drop => {
                let r = self.draft.as_mut()?;
                r.remove(self.side);
                let i = self.side.min(r.stops.len().saturating_sub(1));
                self.replacing = false;
                self.focus = None;
                self.select_stop(c, i);
                self.paths.clear();
            }
            Cargo => {
                if self.draft.is_none() {
                    self.begin(run, false);
                }
                self.select_stop(c, self.side);
                self.page = Page::Cargo;
                self.item = None;
                self.unload = false;
                self.workers = false;
            }
            Partner(next) => loop {
                self.other = (self.other + if next { 1 } else { self.total - 1 }) % self.total;
                if self.other != self.side {
                    break;
                }
            },
            Unload(unload) => self.unload = unload,
            Workers => {
                self.workers = !self.workers;
                self.item = None;
            }
            Wait(wait) => self.draft.as_mut()?.stops[self.side].wait = wait,
            AllGoods => {
                let (a, to) = self.pair()?;
                let limit = (!self.all()).then_some(0);
                let s = &mut self.draft.as_mut()?.stops[a];
                let mut proposed = s.clone();
                for m in Material::ALL {
                    proposed.set(to, StockItem::Ware(m), limit);
                }
                if proposed.fits() {
                    *s = proposed;
                }
            }
            Focus(item) => self.item = Some(item),
            Select(_) | Maximum(_) | Adjust(_) => {
                let (item, n) = self.proposed(ctl)?;
                let (a, to) = self.pair()?;
                self.item = Some(item);
                self.draft.as_mut()?.stops[a].set(to, item, n);
            }
            Ship(i) | Vessel(i) | Choose(i) => {
                self.detail = 0;
                self.focus = Some(NameTarget::Ship(i));
                if let Some(k) = self.ships.iter().position(|&id| id == i) {
                    self.reveal(List::Fleet, k);
                }
            }
            Assign => {
                self.page = Page::Ships;
                self.focus = None;
                self.offset[List::Choices as usize] = 0;
            }
            Release | AcceptShip => {
                let ship = self.selected_ship()?;
                let expected = c.assigned_route(ship);
                let route = if ctl == Release { None } else { self.id };
                self.page = Page::Overview;
                return Some(Command::Maritime(Box::new(MaritimeOrder::Assign {
                    ship,
                    expected,
                    route,
                })));
            }
            Locate | Register | Services | Direct(_) | FreeShip | CancelOrder | Summon
            | Auto(_) | Clear => {}
        }
        None
    }
    // A suggested harbor is only selected. Adding it requires a second click.
    fn pick_next(&mut self, c: &Campaign) {
        self.focus = self
            .ports
            .iter()
            .find(|&&(p, _)| self.available(c, p))
            .map(|&(p, _)| NameTarget::Harbor(p));
    }
    fn add(&mut self, c: &Campaign, p: Node) {
        let r = self.draft.as_mut().unwrap();
        let side = if self.replacing {
            r.stops[self.side].port = p;
            self.side
        } else {
            r.add(p);
            r.stops.len() - 1
        };
        self.replacing = false;
        self.select_stop(c, side);
        self.paths.clear();
    }
}

mod layout;
impl Interface {
    fn replace_window(&mut self, view: View) -> Option<&mut Window> {
        if let Some(i) = self
            .desktop
            .stack
            .iter()
            .position(|p| p.settings().is_some_and(|w| w.view == view))
        {
            self.desktop.remove(i);
        }
        self.desktop.toggle(view, &self.art);
        let Pane::Settings(win) = self.desktop.stack.last_mut()? else {
            return None;
        };
        (win.view == view).then_some(win)
    }

    pub(super) fn open_register(&mut self, run: &Replay, index: usize) {
        if let Some(win) = self.replace_window(View::Fleet) {
            win.page = index;
        }
        self.refresh_windows(run);
    }

    pub(crate) fn open_trade(&mut self, run: &Replay, origin: Option<Node>, ship: Option<usize>) {
        let Some(c) = run.campaign() else {
            return;
        };
        let Some(w) = self.replace_window(View::Trade) else {
            return;
        };
        let e = w.trade.as_mut().unwrap();
        e.world = (run.world().width(), run.world().height());
        e.width = w.area.2;
        e.height = w.height;
        e.origin = origin;
        let id = ship
            .and_then(|i| c.assigned_route(i))
            .or_else(|| {
                c.trade_routes()
                    .iter()
                    .find(|(_, r)| r.ports().any(|n| Some(n) == origin))
                    .map(|(&id, _)| id)
            })
            .or_else(|| c.trade_routes().keys().next().copied());
        e.select_route(c, id);
        if let Some(p) = origin {
            if let Some(i) = e.route(c).and_then(|r| r.ports().position(|n| n == p)) {
                e.select_stop(c, i);
            }
            e.focus = Some(NameTarget::Harbor(p));
        }
        if let Some(i) = ship.filter(|&i| i < c.ships().len()) {
            e.focus = Some(NameTarget::Ship(i));
        }
        if id.is_none() {
            e.begin(run, true);
        }
        e.fit(c);
        e.refresh(run);
    }

    pub(super) fn route_action(
        &mut self,
        run: &Replay,
        camera: &mut Camera,
        ctl: Control,
    ) -> Option<Command> {
        let Pane::Settings(win) = self.desktop.stack.last_mut()? else {
            return None;
        };
        let e = win.trade.as_mut()?;
        if !e.enabled(run, ctl) {
            return None;
        }
        match ctl {
            Services => {
                let v = e.captain.as_ref()?;
                let origin = v
                    .dock
                    .and_then(|f| run.logistics()?.building(f))
                    .map(|b| b.position);
                let ship = v.ship;
                self.open_trade(run, origin, Some(ship));
            }
            Register => {
                let i = e.selected_ship()?;
                self.open_register(run, i);
            }
            Locate => {
                let at = match e.focus? {
                    NameTarget::Harbor(p) => p,
                    NameTarget::Ship(i) => run.campaign()?.ships().get(i)?.position(),
                    _ => return None,
                };
                win.folded = true;
                win.area.3 = 32;
                self.goto(run, camera, at);
            }
            _ => {
                let command = e.activate(&self.art, run, ctl);
                e.last_tick = None;
                e.refresh(run);
                return command;
            }
        }
        None
    }

    pub fn naming(&self) -> bool {
        self.desktop
            .front()
            .and_then(|w| w.trade.as_ref())
            .is_some_and(|e| e.naming.is_some())
    }
    pub fn name_input(&mut self, key: Option<Key>, ch: Option<char>) -> Option<Command> {
        let Pane::Settings(win) = self.desktop.stack.last_mut()? else {
            return None;
        };
        let e = win.trade.as_mut()?;
        let n = e.naming.as_mut()?;
        if let Some(ch) = ch {
            let Some(code) = crate::assets::locale::code(ch) else {
                eprintln!("Unsupported Gold glyph {ch:?}");
                return None;
            };
            let font = &self.art.font;
            font.get(usize::from(code - 32))?.as_ref()?;
            if n.selected {
                n.text.clear();
                n.cursor = 0;
            }
            let width: i32 = n
                .text
                .iter()
                .chain([&code])
                .filter_map(|&b| font.get(usize::from(b - 32))?.as_ref().map(|g| g.0))
                .sum();
            if n.text.len() < 32 && width <= 238 {
                n.text.insert(n.cursor, code);
                n.cursor += 1;
            }
        } else {
            match key? {
                Key::Escape => {
                    e.naming = None;
                    return None;
                }
                Key::Enter | Key::NumPadEnter => return e.finish_name(),
                Key::Home => n.cursor = 0,
                Key::End => n.cursor = n.text.len(),
                Key::Left => n.cursor = n.cursor.saturating_sub(1),
                Key::Right => n.cursor = (n.cursor + 1).min(n.text.len()),
                Key::Backspace | Key::Delete if n.selected => {
                    n.text.clear();
                    n.cursor = 0;
                }
                Key::Backspace if n.cursor > 0 => {
                    n.cursor -= 1;
                    n.text.remove(n.cursor);
                }
                Key::Delete if n.cursor < n.text.len() => {
                    n.text.remove(n.cursor);
                }
                _ => return None,
            }
        }
        n.selected = false;
        None
    }

    pub(super) fn back_trade(&mut self) -> bool {
        let Some(Pane::Settings(w)) = self.desktop.stack.last_mut() else {
            return false;
        };
        let Some(e) = w.trade.as_mut() else {
            return false;
        };
        if e.naming.take().is_some() {
            return true;
        }
        if e.captain.is_some() {
            return e.back_vessel();
        }
        if e.page != Page::Overview {
            e.page = Page::Overview;
            return true;
        }
        false
    }
}
#[cfg(test)]
mod tests;
