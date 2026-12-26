use super::*;
use field::{water, Journey};
mod expeditions;
mod freight;
mod navigation;
use expeditions::Voyages;
use freight::trade::Trade;
pub(crate) use freight::trade::Trade as TradeState;
pub use freight::trade::{
    MaritimeOrder, NameTarget, ShipOrder, TradeLeg, TradeOrder, TradeRoute, TradeStatus, TradeStop,
    Transfer, TransferList, SHIP_CAPACITY,
};
pub(crate) type MaritimeRecords = (Voyages, freight::Freight);

use shipyard::Yard;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Vessel {
    trip: Journey,
    loading: Option<FlagId>,
    destination: Option<Node>,
    pub expedition: bool,
    revealed: Option<(Node, usize)>,
}
impl Vessel {
    pub(super) fn reveal(&mut self) -> Option<(Node, usize)> {
        let update = (
            self.trip.at,
            if self.destination.is_some() && !self.sailing() {
                6
            } else {
                3
            },
        );
        if self.revealed == Some(update) {
            return None;
        }
        self.revealed = Some(update);
        Some(update)
    }
    pub fn position(&self) -> Node {
        self.trip.at
    }
    pub fn facing(&self) -> Direction {
        self.trip.facing
    }
    pub fn landed(&self) -> bool {
        self.expedition && !self.sailing() && self.destination.is_some()
    }
    pub fn loading(&self) -> bool {
        self.loading.is_some()
    }
    pub fn sailing(&self) -> bool {
        !self.trip.route.is_empty() || self.trip.wait != 0
    }

    /// The position already names the destination node during a crossing.
    pub(crate) fn remaining(&self) -> u8 {
        self.trip.wait * 16
    }
}
// Only vessels starting a course, moving, launched or changing sight
// radius need a tick. Rebuild once after restore. A vessel with an empty
// course can still have a committed edge, or need an arrival callback.
#[derive(Clone, Default, Debug)]
struct Motion {
    known: usize,
    awake: BTreeSet<usize>,
    views: Vec<(Node, usize)>,
}

impl PartialEq for Motion {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for Motion {}

#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Fleet {
    pub(super) yards: BTreeMap<Node, Yard>,
    pub vessels: Vec<Vessel>,
    builders: BTreeMap<FlagId, Journey>,
    pub colonies: BTreeSet<Node>,
    #[serde(skip)]
    chart: navigation::Chart,
    #[serde(skip)]
    voyages: Voyages,
    #[serde(skip)]
    freight: freight::Freight,
    #[serde(skip)]
    trade: Trade,
    #[serde(skip)]
    motion: Motion,
}
fn required(m: Material) -> u16 {
    BuildingKind::Harbor.cost(m).into()
}
impl Campaign {
    pub(crate) fn trade_policy_changed(&mut self, l: &mut Logistics) {
        self.maritime.trade_policy_changed(l);
    }

    pub(crate) fn trade_records(&self, pending: bool) -> Option<&Trade> {
        (pending || self.maritime.trade != Trade::default()).then_some(&self.maritime.trade)
    }
    pub(crate) fn restore_trade(&mut self, trade: Trade) {
        self.maritime.trade = trade;
    }
    pub(crate) fn maritime_records(&self, pending: bool) -> Option<MaritimeRecords> {
        let f = &self.maritime;
        (self.trade_records(pending).is_some()
            || !f.yards.is_empty()
            || !f.vessels.is_empty()
            || f.voyages != Voyages::default()
            || f.freight != Default::default())
        .then(|| (f.voyages.clone(), f.freight.clone()))
    }
    pub(crate) fn restore_maritime(&mut self, state: MaritimeRecords) {
        (self.maritime.voyages, self.maritime.freight) = state;
    }
    pub(crate) fn migrate_maritime(&mut self) {
        for v in &self.maritime.vessels {
            if let Some(f) = v.loading {
                self.maritime.voyages.preparing.entry(f).or_default();
            }
        }
    }

    pub(crate) fn can_demolish(&self, n: Node) -> bool {
        !self.halted() && !self.military.battles.iter().any(|b| b.target == n)
    }
    pub(crate) fn removed(&mut self, net: &mut Network, l: &mut Logistics, n: Node, f: FlagId) {
        self.release_site(net, l, n, f);
        self.share_fire(net, l, n, 0);
        self.borders(net, l);
    }
    pub(super) fn release_site(&mut self, net: &Network, l: &mut Logistics, n: Node, f: FlagId) {
        self.domain.captured.remove(&n);
        self.combat.builders.remove(&n);
        self.military.posts.withdraw_post(net, l, n);
        self.maritime.yards.remove(&n);
        l.shipyards.remove(&n);
        self.maritime.colonies.remove(&n);
        self.maritime.release_freight(l, n, f);
        self.maritime.interrupt_trade(net, l, n, f);
        self.maritime.release_expedition(l, n, f);
        if let Some(t) = self.maritime.builders.remove(&f) {
            l.recover_field(net, t.at, Job::Builder, t.facing);
        }
        for v in &mut self.maritime.vessels {
            if v.loading == Some(f) {
                v.loading = None;
                v.trip.route.clear();
            }
        }
    }
}
impl Fleet {
    pub(super) fn launch(&mut self, water_node: Node) {
        self.vessels.push(Vessel {
            trip: Journey::new(water_node, VecDeque::new()),
            loading: None,
            expedition: false,
            destination: None,
            revealed: None,
        });
    }
    pub(super) fn count_expeditions(&self, totals: &mut Overview) {
        self.count_freight(totals);
        self.count_preparations(totals);
        let afloat = self.vessels.iter().filter(|v| v.expedition).count() as u32;
        totals.workers[Job::Builder as usize] += self.builders.len() as u32 + afloat;
        for material in [Material::Board, Material::Stone] {
            totals.wares[material as usize] += afloat * u32::from(required(material));
        }
    }

    pub fn valid(&self, net: &Network, l: &Logistics) -> bool {
        let w = net.base.world;
        let dock = |&f: &FlagId| {
            l.stores.contains_key(&f)
                && l.building(f)
                    .is_some_and(|b| b.kind == BuildingKind::Harbor)
        };
        self.valid_freight(w, l)
            && self.valid_expeditions(l)
            && self.builders.keys().all(dock)
            && self.colonies.iter().all(|&n| w.wrap(n) == n && w.harbor(n))
            && self.valid_yards(w, l)
            && self.vessels.iter().enumerate().all(|(i, v)| {
                let endpoint = v.trip.route.back().copied().unwrap_or(v.trip.at);
                let port = v
                    .loading
                    .or_else(|| self.freight_port(i))
                    .or_else(|| self.voyages.returning.get(&i).copied().flatten());
                v.trip.valid(w)
                    && water(net, v.trip.at)
                    && v.trip.route.iter().all(|&n| water(net, n))
                    && port.is_none_or(|f| {
                        dock(&f) && territory::distance(w, endpoint, l.store(f).position) <= 2
                    })
                    && v.trip.wait < 16
                    && v.loading.as_ref().is_none_or(dock)
                    && (!v.expedition || v.loading.is_none())
                    && (v.destination.is_none() || v.expedition)
                    && v.destination.is_none_or(|n| {
                        n == w.wrap(n) && w.harbor(n) && territory::distance(w, endpoint, n) <= 2
                    })
            })
            // Trade validation indexes the sea chart by the assigned
            // vessels' positions. Check every journey's bounds first.
            && self.valid_trade(net, l)
            && self.builders.values().all(|t| t.valid(w))
    }
    pub fn command(
        &mut self,
        order: Order,
        net: &mut Network,
        l: &mut Logistics,
    ) -> Result<(), &'static str> {
        match order {
            Order::Trade(action) => return self.trade_order(net, l, action),
            Order::Ships(n) => return self.toggle_yard(l, n),
            Order::Expedition(n) => return self.prepare(l, n),
            Order::Sail(_) | Order::Explore(..) => return self.steer(net, order),
            Order::Recall(i) => return self.recall(usize::from(i)),
            Order::Found | Order::Land(_) => {
                let (i, ship) = self
                    .vessels
                    .iter_mut()
                    .enumerate()
                    .find(|(i, v)| {
                        v.landed()
                            && !self.voyages.returning.contains_key(i)
                            && (order == Order::Found || order == Order::Land(*i as u16))
                    })
                    .ok_or("Wait for expedition landfall")?;
                let at = ship.destination.unwrap();
                if territory::distance(net.base.world, ship.position(), at) > 2 || !land(net, l, at)
                {
                    return Err("Landing blocked, cargo retained");
                }
                self.colonies.insert(at);
                ship.expedition = false;
                ship.destination = None;
                self.motion.awake.insert(i);
            }
            _ => return Err("Unknown harbor order"),
        }
        Ok(())
    }
    fn sail(&mut self, i: usize, path: VecDeque<Node>) {
        self.vessels[i].trip.route = path;
        self.motion.awake.insert(i);
    }

    pub(super) fn views(&self) -> &[(Node, usize)] {
        &self.motion.views
    }

    pub fn advance(&mut self, net: &mut Network, l: &mut Logistics, frame: u16) -> bool {
        let mut notify = false;
        self.builders.retain(|&f, t| {
            if t.wait == 0 && !t.road_intact(net) {
                l.recover_field(net, t.at, Job::Builder, t.facing);
                return false;
            }
            if !t.walk(net.base.world, 16) {
                return true;
            }
            l.store_mut(f).stock.workers[Job::Builder as usize] += 1;
            false
        });
        let motion = &mut self.motion;
        motion.awake.extend(motion.known..self.vessels.len());
        motion.known = self.vessels.len();
        motion.views.clear();
        let mut docked = Vec::new();
        motion.awake.retain(|&i| {
            let v = &mut self.vessels[i];
            let was_sailing = v.sailing();
            v.trip.walk(net.base.world, 16);
            if was_sailing && v.landed() {
                l.mailbox
                    .located(l.tick, crate::logistics::mail::Notice::Landed, v.position());
            }
            if let Some(view) = v.reveal() {
                motion.views.push(view);
            }
            if !v.sailing() {
                docked.push(i);
            }
            v.sailing()
        });
        if frame % 100 == 99 {
            notify |= self.supply_expeditions(net, l);
        }
        self.advance_freight(net, l, frame, &docked);
        notify
    }
}
// Unload exactly the builder and materials on board. Normal construction
// steps then finish the depot. A blocked landing keeps its cargo.
fn land(net: &mut Network, l: &mut Logistics, n: Node) -> bool {
    let w = net.base.world;
    if net.queries().owner(n).is_some() {
        return false;
    }
    let mut trial = Network {
        base: net.base,
        state: net.state.clone(),
    };
    for p in std::iter::once(n).chain(fields::nearby(w, n, 1)) {
        if trial.queries().owner(p).is_some_and(|o| o != 0) {
            return false;
        }
        trial.state.claims.insert(p, 0);
        trial.state.borders.insert(p, false);
    }
    let Ok(f) = l.found_site(&mut trial, 0, n, BuildingKind::Harbor) else {
        return false;
    };
    net.state = trial.state;
    let home = l.depots().next().map_or(l.depot.flag, |d| d.flag);
    let id = l
        .new_worker(
            home,
            n,
            Job::Builder,
            Direction::SouthEast,
            Duty::Workplace(f, Task::Builder),
        )
        .id;
    let b = l.works.buildings.get_mut(&f).unwrap();
    b.assigned = Some(id);
    b.home = true;
    b.builder_since = l.tick;
    for m in [Material::Board, Material::Stone] {
        b.stock[m as usize] = b.cost(m)
    }
    l.works.vacant.remove(&f);
    l.works.index(f);
    true
}

pub(crate) use freight::trade::LegacyTrade;
