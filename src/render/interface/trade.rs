//! Host-only trade editor. A route ID or ship index selects what to inspect.
//! Only a stamped campaign order can change a manifest, port or assignment.
use super::{
    context::{stock_pos, NAMES},
    settings::Window,
    *,
};
use crate::logistics::{
    campaign::{Campaign, Order, TradeLeg, TradeOrder, TradeRoute},
    Job, Material, StockItem,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Page {
    #[default]
    Overview,
    Ports {
        new: bool,
    },
    Cargo(u8),
    Delete,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Control {
    Browse(bool),
    Port(usize),
    Cycle(usize, bool),
    New,
    Edit,
    Apply,
    Leg(u8),
    Pause,
    Remove,
    Confirm,
    Back,
    Ship(bool),
    Register,
    Assign,
    Release,
    Workers,
    AllGoods,
    Select(StockItem),
    Focus(StockItem),
    Maximum(u8),
    Adjust(bool),
    Wait(bool),
}
use Control::*;

impl Control {
    pub fn tip(self) -> usize {
        match self {
            Select(StockItem::Ware(m)) | Focus(StockItem::Ware(m)) => NAMES + m as usize,
            Select(StockItem::Worker(j)) | Focus(StockItem::Worker(j)) => NAMES + 120 + j as usize,
            Register => 187,
            Port(_) => 219,
            Workers => 502,
            _ => 0,
        }
    }
}

#[derive(Default)]
pub(super) struct Editor {
    pub page: Page,
    pub id: Option<u32>,
    pub ship: usize,
    pub ports: [Option<Node>; 2],
    pub item: Option<StockItem>,
    pub workers: bool,
    origin: Option<Node>,
}

fn harbors<'a>(run: &'a Replay<'_>) -> impl Iterator<Item = Node> + 'a {
    let l = run.logistics().unwrap();
    l.depots().filter_map(|d| {
        l.building(d.flag)
            .filter(|b| b.kind == BuildingKind::Harbor)
            .map(|b| b.position)
    })
}

fn cycle<T: Copy + Eq>(values: &[T], current: Option<T>, next: bool) -> Option<T> {
    if values.is_empty() {
        return None;
    }
    let Some(i) = values.iter().position(|v| Some(*v) == current) else {
        return Some(values[0]);
    };
    let n = values.len();
    Some(values[if next { (i + 1) % n } else { (i + n - 1) % n }])
}

impl Editor {
    pub fn title(&self) -> &'static [u8] {
        match self.page {
            Page::Overview => b"Handelsrouten",
            Page::Ports { new: true } => b"Neue Handelsroute",
            Page::Ports { new: false } => b"H\x84fen \x84ndern",
            Page::Cargo(_) => b"Ladung",
            Page::Delete => b"Route l\x94schen?",
        }
    }
    pub fn route<'a>(&self, c: &'a Campaign) -> Option<&'a TradeRoute> {
        c.trade_routes().get(&self.id?)
    }
    pub fn leg<'a>(&self, c: &'a Campaign) -> Option<&'a TradeLeg> {
        let Page::Cargo(i) = self.page else {
            return None;
        };
        self.route(c)?.legs.get(usize::from(i))
    }
    pub fn all_goods(leg: &TradeLeg) -> bool {
        Material::ALL
            .iter()
            .all(|&m| leg.limit(StockItem::Ware(m)).is_some())
    }
    fn destinations(&self, run: &Replay) -> Vec<Node> {
        let c = run.campaign().unwrap();
        harbors(run)
            .filter(|&p| self.ports[0].is_some_and(|from| c.can_trade(run.network(), [from, p])))
            .collect()
    }
    fn new_route(&mut self, run: &Replay) {
        self.page = Page::Ports { new: true };
        self.ports[0] = self
            .origin
            .filter(|&o| harbors(run).any(|p| o == p))
            .or_else(|| harbors(run).next());
        self.ports[1] = self.destinations(run).first().copied();
    }
    fn port_pair(&self) -> Option<[Node; 2]> {
        Some([self.ports[0]?, self.ports[1]?])
    }
    pub fn buttons(&self, art: &InterfaceArt, mut add: impl FnMut(Control, Rect)) {
        let mut button = |a, x, y, w, h| add(a, Rect(x, y, w, h));
        match self.page {
            Page::Overview => {
                button(Browse(false), 16, 26, 28, 24);
                button(Browse(true), 280, 26, 28, 24);
                button(Port(0), 16, 56, 94, 28);
                button(Edit, 114, 56, 96, 28);
                button(Port(1), 214, 56, 94, 28);
                button(Leg(0), 16, 90, 144, 30);
                button(Leg(1), 164, 90, 144, 30);
                button(New, 16, 126, 150, 30);
                button(Pause, 170, 126, 91, 30);
                button(Remove, 265, 126, 43, 30);
                button(Ship(false), 16, 170, 28, 24);
                button(Register, 48, 168, 228, 28);
                button(Ship(true), 280, 170, 28, 24);
                button(Assign, 16, 233, 144, 30);
                button(Release, 164, 233, 144, 30);
            }
            Page::Ports { .. } => {
                for i in 0..2 {
                    let y = 46 + i as i32 * 52;
                    button(Cycle(i, false), 16, y, 28, 24);
                    button(Port(i), 48, y - 2, 228, 28);
                    button(Cycle(i, true), 280, y, 28, 24);
                }
                button(Apply, 16, 154, 144, 30);
                button(Back, 164, 154, 144, 30);
            }
            Page::Delete => {
                button(Confirm, 16, 72, 144, 32);
                button(Back, 164, 72, 144, 32);
            }
            Page::Cargo(_) => {
                button(Leg(0), 16, 26, 144, 26);
                button(Leg(1), 164, 26, 144, 26);
                let mut cell = |i, item| {
                    let (dx, dy) = stock_pos(i);
                    // The icon toggles transport. Its count field selects
                    // that item for editing without changing a live limit.
                    button(Select(item), 18 + dx, 65 + dy, 28, 26);
                    button(Focus(item), 18 + dx, 91 + dy, 28, 14);
                };
                if self.workers {
                    for (i, &(job, _)) in art.jobs.iter().enumerate() {
                        cell(i, StockItem::Worker(Job::ALL[job]));
                    }
                } else {
                    for (i, &m) in Material::ALL.iter().enumerate() {
                        cell(i, StockItem::Ware(m));
                    }
                }
                button(Workers, 168, 65, 140, 30);
                button(AllGoods, 168, 99, 140, 28);
                button(Adjust(false), 168, 181, 30, 26);
                button(Adjust(true), 278, 181, 30, 26);
                for (i, n) in [5, 10, 20, 40].into_iter().enumerate() {
                    button(Maximum(n), 168 + 35 * i as i32, 211, 35, 26);
                }
                button(Maximum(0), 168, 241, 140, 26);
                button(Wait(false), 16, 347, 144, 30);
                button(Wait(true), 164, 347, 144, 30);
                button(Back, 16, 380, 144, 28);
            }
        }
    }

    fn replacement(&self, leg: &TradeLeg, control: Control) -> Option<(StockItem, Option<u8>)> {
        let item = if let Select(i) = control {
            i
        } else {
            self.item?
        };
        let now = leg.limit(item);
        let limit = match control {
            Select(_) => now.is_none().then_some(0),
            Maximum(n) => Some(n),
            Adjust(true) => Some(now.unwrap_or(0).checked_add(1)?),
            Adjust(false) => Some(now?.checked_sub(1)?),
            _ => return None,
        };
        (limit != now && leg.fits(item, limit)).then_some((item, limit))
    }

    pub fn port(&self, c: &Campaign, i: usize) -> Option<Node> {
        if matches!(self.page, Page::Ports { .. }) {
            self.ports[i]
        } else {
            Some(self.route(c)?.ports[i])
        }
    }

    pub fn enabled(&self, run: &Replay, control: Control) -> bool {
        let Some(c) = run.campaign() else {
            return false;
        };
        let route = self.route(c);
        match control {
            New | Back => true,
            Browse(_) => c.trade_routes().len() > 1,
            Port(i) => self.port(c, i).is_some(),
            Cycle(0, _) => harbors(run).any(|p| Some(p) != self.ports[0]),
            Cycle(..) => self
                .destinations(run)
                .iter()
                .any(|&p| Some(p) != self.ports[1]),
            Apply => self.port_pair().is_some_and(|p| {
                p.iter().all(|n| harbors(run).any(|h| h == *n))
                    && match self.page {
                        Page::Ports { new: true } => c.can_trade(run.network(), p),
                        Page::Ports { new: false } => self
                            .id
                            .is_some_and(|id| c.can_edit_trade(run.network(), id, p)),
                        _ => false,
                    }
            }),
            Edit | Leg(_) | Remove | Pause | Confirm => route.is_some(),
            Ship(_) => c.ships().len() > 1,
            Register => self.ship < c.ships().len(),
            Assign => {
                self.ship < c.ships().len()
                    && route.is_some()
                    && self.id.is_some_and(|id| {
                        c.assigned_route(self.ship) != Some(id)
                            && c.can_assign(run.network(), self.ship, id)
                    })
            }
            Release => self.ship < c.ships().len() && c.assigned_route(self.ship).is_some(),
            AllGoods => {
                !self.workers
                    && self.leg(c).is_some_and(|leg| {
                        Self::all_goods(leg)
                            || Job::ALL
                                .iter()
                                .map(|&j| usize::from(leg.limit(StockItem::Worker(j)).unwrap_or(0)))
                                .sum::<usize>()
                                < crate::logistics::campaign::SHIP_CAPACITY
                    })
            }
            Workers | Focus(_) | Wait(_) => self.leg(c).is_some(),
            Select(_) | Maximum(_) | Adjust(_) => self
                .leg(c)
                .is_some_and(|leg| self.replacement(leg, control).is_some()),
        }
    }

    fn activate(&mut self, run: &Replay, control: Control) -> Option<TradeOrder> {
        let c = run.campaign()?;
        match control {
            Browse(next) => {
                let ids: Vec<_> = c.trade_routes().keys().copied().collect();
                self.id = cycle(&ids, self.id, next);
            }
            Ship(next) => {
                let n = c.ships().len();
                self.ship = if next {
                    (self.ship + 1) % n
                } else {
                    (self.ship + n - 1) % n
                };
            }
            New => self.new_route(run),
            Edit => {
                self.ports = self.route(c)?.ports.map(Some);
                self.page = Page::Ports { new: false };
            }
            Cycle(i, next) => {
                let ports = if i == 0 {
                    harbors(run).collect()
                } else {
                    self.destinations(run)
                };
                self.ports[i] = cycle(&ports, self.ports[i], next);
                if i == 0 {
                    let options = self.destinations(run);
                    if !self.ports[1].is_some_and(|p| options.contains(&p)) {
                        self.ports[1] = options.first().copied();
                    }
                }
            }
            Apply => {
                let Page::Ports { new } = self.page else {
                    return None;
                };
                self.page = Page::Overview;
                let ports = self.port_pair()?;
                if new {
                    self.id = Some(c.next_trade_id());
                    return Some(TradeOrder::Create(ports));
                }
                return Some(TradeOrder::Ports(self.id?, ports));
            }
            Remove => self.page = Page::Delete,
            Confirm => {
                self.page = Page::Overview;
                let id = self.id?;
                self.id = c.trade_routes().keys().copied().find(|&k| k != id);
                return Some(TradeOrder::Delete(id));
            }
            Back => self.page = Page::Overview,
            Leg(i) => {
                self.page = Page::Cargo(i);
                self.workers = false;
                self.item = None;
            }
            Workers => {
                self.workers = !self.workers;
                self.item = None;
            }
            Focus(item) => self.item = Some(item),
            Pause => return Some(TradeOrder::Pause(self.id?, !self.route(c)?.paused)),
            Assign | Release => {
                return Some(TradeOrder::Assign(
                    self.ship.try_into().ok()?,
                    if control == Assign { self.id } else { None },
                ))
            }
            AllGoods | Wait(_) | Select(_) | Maximum(_) | Adjust(_) => {
                let Page::Cargo(i) = self.page else {
                    return None;
                };
                let id = self.id?;
                let leg = self.leg(c)?;
                return Some(match control {
                    AllGoods => TradeOrder::AllGoods(id, i, !Self::all_goods(leg)),
                    Wait(full) => TradeOrder::Wait(id, i, full),
                    _ => {
                        let (item, limit) = self.replacement(leg, control)?;
                        self.item = Some(item);
                        TradeOrder::Set(id, i, item, limit)
                    }
                });
            }
            Register | Port(_) => {}
        }
        None
    }
}

impl Window {
    fn fit_trade(&mut self, size: Resolution) {
        let Some(editor) = &self.trade else { return };
        let height = match editor.page {
            Page::Overview => 296,
            Page::Cargo(_) => 424,
            Page::Ports { .. } => 210,
            Page::Delete => 128,
        };
        self.area.1 = (self.area.1 + (self.height - height) / 2).clamp(0, size.h - height);
        self.area.3 = height;
        self.height = height;
    }
}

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

    pub(super) fn open_trade(&mut self, run: &Replay, origin: Option<Node>, ship: Option<usize>) {
        let Some(c) = run.campaign() else { return };
        let size = self.size;
        let Some(w) = self.replace_window(View::Trade) else {
            return;
        };
        let e = w.trade.as_mut().unwrap();
        e.origin = origin;
        e.id = ship
            .filter(|&i| i < c.ships().len())
            .and_then(|i| c.assigned_route(i))
            .or_else(|| {
                c.trade_routes()
                    .iter()
                    .find(|(_, r)| origin.is_some_and(|p| r.ports.contains(&p)))
                    .map(|(&id, _)| id)
            })
            .or_else(|| c.trade_routes().keys().next().copied());
        e.ship = ship
            .or_else(|| {
                (0..c.ships().len()).find(|&i| e.id.is_some() && c.assigned_route(i) == e.id)
            })
            .unwrap_or(0);
        if e.id.is_none() {
            e.new_route(run)
        }
        w.fit_trade(size);
    }

    pub(super) fn route_action(
        &mut self,
        run: &Replay,
        camera: &mut Camera,
        control: Control,
    ) -> Option<Command> {
        let Pane::Settings(win) = self.desktop.stack.last_mut()? else {
            return None;
        };
        let editor = win.trade.as_mut()?;
        if !editor.enabled(run, control) {
            return None;
        }
        match control {
            Register => {
                let i = editor.ship;
                self.open_register(run, i);
                None
            }
            Port(i) => {
                let target = editor.port(run.campaign()?, i)?;
                self.goto(run, camera, target);
                None
            }
            _ => {
                let order = editor.activate(run, control);
                win.fit_trade(self.size);
                order.map(|o| Command::Campaign(Order::Trade(o)))
            }
        }
    }
}

#[cfg(test)]
mod tests;
