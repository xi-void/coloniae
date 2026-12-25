use super::*;
use field::{path, water, Journey};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Yard {
    shore: Node,
    boards: u8,
    worker: Option<Journey>,
    returning: bool,
}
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
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Fleet {
    pub(super) yards: BTreeMap<Node, Yard>,
    pub vessels: Vec<Vessel>,
    builders: BTreeMap<FlagId, Journey>,
    pub colonies: BTreeSet<Node>,
}
fn berth(net: &Network, at: Node) -> Option<Node> {
    fields::nearby(net.base.world, at, 2).find(|&n| water(net, n))
}
fn required(m: Material) -> u16 {
    BuildingKind::Harbor.cost(m).into()
}
impl Campaign {
    pub(crate) fn can_demolish(&self, n: Node) -> bool {
        !self.halted()
            && !self.military.battles.iter().any(|b| b.target == n)
            && self
                .maritime
                .yards
                .get(&n)
                .is_none_or(|y| y.worker.is_none())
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
    pub fn hulls(&self) -> impl Iterator<Item = (Node, u8)> + '_ {
        self.maritime
            .yards
            .values()
            .filter_map(|s| (s.boards > 0).then_some((s.shore, s.boards)))
    }
    pub fn shipwrights(&self) -> impl Iterator<Item = (Node, Direction, bool)> + '_ {
        self.maritime
            .yards
            .values()
            .filter_map(|s| s.worker.as_ref().map(|j| (j.at, j.facing, !s.returning)))
    }
    pub fn building_ships(&self, n: Node) -> bool {
        self.maritime.yards.contains_key(&n)
    }
}
impl Fleet {
    pub(super) fn count_expeditions(&self, totals: &mut Overview) {
        let afloat = self.vessels.iter().filter(|v| v.expedition).count() as u32;
        totals.workers[Job::Builder as usize] += self.builders.len() as u32 + afloat;
        for material in [Material::Board, Material::Stone] {
            totals.wares[material as usize] += afloat * u32::from(required(material));
        }
    }

    pub fn valid(&self, w: &World, l: &Logistics) -> bool {
        let dock = |&f: &FlagId| {
            l.stores.contains_key(&f)
                && l.building(f)
                    .is_some_and(|b| b.kind == BuildingKind::Harbor)
        };
        self.builders.keys().all(dock)
            && self.colonies.iter().all(|&n| w.wrap(n) == n && w.harbor(n))
            && self.yards.iter().all(|(&n, y)| {
                l.building_at(n)
                    .is_some_and(|b| b.kind == BuildingKind::Shipyard)
                    && n == w.wrap(n)
                    && y.shore == w.wrap(y.shore)
                    && y.boards < 13
                    && y.worker.as_ref().is_none_or(|t| t.valid(w))
            })
            && self.vessels.iter().all(|v| {
                v.trip.valid(w)
                    && v.trip.wait < 16
                    && v.loading.as_ref().is_none_or(dock)
                    && (!v.expedition || v.loading.is_none())
                    && (v.destination.is_none() || v.expedition)
                    && v.destination.is_none_or(|n| n == w.wrap(n) && w.harbor(n))
            })
            && self.builders.values().all(|t| t.valid(w))
    }
    pub fn command(
        &mut self,
        order: Order,
        net: &mut Network,
        l: &mut Logistics,
    ) -> Result<(), &'static str> {
        match order {
            Order::Ships(n) => {
                if let Some(y) = self.yards.get(&n) {
                    if y.boards > 0 || y.worker.is_some() {
                        return Err("Finish the current hull first");
                    }
                    self.yards.remove(&n);
                    l.shipyards.remove(&n);
                    return Ok(());
                }
                let b = l
                    .building_at(n)
                    .filter(|b| {
                        b.kind == BuildingKind::Shipyard && b.stage == Stage::Ready && b.staffed()
                    })
                    .ok_or("Select a working shipyard")?;
                if b.started.is_some() || b.pending_output().is_some() {
                    return Err("Shipwright is busy");
                }
                let Some(shore) = fields::nearby(net.base.world, n, 8).find(|&p| {
                    net.queries().terrain(p).any_walk()
                        && net.queries().object(p) == 0
                        && !net.queries().has_road(p)
                        && berth(net, p).is_some()
                        && self.yards.values().all(|y| y.shore != p)
                        && path(net, n, p, 16, false).is_some()
                }) else {
                    l.mailbox.post(
                        l.tick,
                        crate::logistics::mail::Notice::NoShore,
                        Some(n),
                        Some(BuildingKind::Shipyard as u8),
                        0,
                    );
                    return Err("No reachable shipbuilding shore");
                };
                self.yards.insert(
                    n,
                    Yard {
                        shore,
                        boards: 0,
                        worker: None,
                        returning: false,
                    },
                );
                l.shipyards.insert(n);
            }
            Order::Expedition(n) => {
                let harbor = l
                    .depot_at(n)
                    .filter(|d| {
                        d.flag != l.depot.flag
                            && l.building(d.flag)
                                .is_some_and(|b| b.kind == BuildingKind::Harbor)
                    })
                    .ok_or("Select a completed harbor")?;
                if self.vessels.iter().any(|v| v.loading == Some(harbor.flag)) {
                    return Err("Expedition already requested");
                }
                let to = berth(net, n).ok_or("Harbor has no berth")?;
                let (i, steps) = self
                    .vessels
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| v.loading.is_none() && !v.expedition && !v.sailing())
                    .filter_map(|(i, v)| Some((i, path(net, v.trip.at, to, 65536, true)?)))
                    .min_by_key(|(_, p)| p.len())
                    .ok_or("No reachable free ship")?;
                let ship = &mut self.vessels[i];
                ship.loading = Some(harbor.flag);
                ship.trip.route = steps;
            }
            Order::Sail(_) | Order::Explore(..) => {
                let w = net.base.world;
                let (v, n) = if let Order::Explore(index, d) = order {
                    let v = self
                        .vessels
                        .get_mut(usize::from(index))
                        .filter(|v| v.expedition && !v.sailing())
                        .ok_or("Schiff nicht bereit")?;
                    let target = (0..12).fold(v.position(), |at, _| w.neighbour(at, d));
                    (v, target)
                } else {
                    let Order::Sail(n) = order else {
                        unreachable!()
                    };
                    let v = self
                        .vessels
                        .iter_mut()
                        .find(|v| v.expedition && !v.sailing())
                        .ok_or("No idle expedition")?;
                    (v, n)
                };
                if w.wrap(n) != n {
                    return Err("Invalid target");
                }
                let here = v.position();
                let mut options: Vec<_> = w
                    .plane(Layer::Lower)
                    .iter()
                    .enumerate()
                    .filter(|(_, bits)| **bits & 0x40 != 0)
                    .map(|(i, _)| Node {
                        x: i as i32 % w.width(),
                        y: i as i32 / w.width(),
                    })
                    .filter(|&p| {
                        v.destination != Some(p)
                            && net.queries().owner(p).is_none()
                            && net.queries().site(p).allows(crate::world::Size::Large)
                    })
                    .map(|p| (territory::distance(w, p, n), p))
                    .collect();
                options.sort_unstable();
                let (dest, route) = options
                    .into_iter()
                    .find_map(|(_, p)| {
                        let dock = berth(net, p)?;
                        let route = path(net, here, dock, 65536, true)?;
                        Some((p, route))
                    })
                    .ok_or("No unowned port on this sea")?;
                v.destination = Some(dest);
                v.trip.route = route;
                if v.landed() {
                    l.mailbox
                        .located(l.tick, crate::logistics::mail::Notice::Landed, v.position());
                }
            }
            Order::Found | Order::Land(_) => {
                let ship = self
                    .vessels
                    .iter_mut()
                    .enumerate()
                    .find(|(i, v)| {
                        v.landed() && (order == Order::Found || order == Order::Land(*i as u16))
                    })
                    .map(|(_, v)| v)
                    .ok_or("Wait for expedition landfall")?;
                let at = ship.destination.unwrap();
                if !land(net, l, at) {
                    return Err("Landing blocked, cargo retained");
                }
                self.colonies.insert(at);
                ship.expedition = false;
                ship.destination = None;
            }
            _ => return Err("Unknown harbor order"),
        }
        Ok(())
    }
    pub fn advance(&mut self, net: &mut Network, l: &mut Logistics, frame: u16) -> bool {
        let mut notify = false;
        for (&n, y) in &mut self.yards {
            let Some(b) = l.building_at(n) else { continue };
            let f = b.flag;
            if let Some(trip) = &mut y.worker {
                // A shipwright's work runs here, outside the boat batch
                // logic. Count ongoing trips even when new work is stopped.
                if frame % 48 == 46 {
                    l.works.buildings.get_mut(&f).unwrap().shipwright_work();
                }
                if trip.walk(net.base.world, 16) {
                    if y.returning {
                        y.worker = None;
                        y.returning = false
                    } else {
                        let Some(back) = path(net, y.shore, n, 16, false) else {
                            continue;
                        };
                        if y.boards == 12 {
                            let Some(at) = berth(net, y.shore) else {
                                continue;
                            };
                            self.vessels.push(Vessel {
                                trip: Journey::new(at, VecDeque::new()),
                                loading: None,
                                expedition: false,
                                destination: None,
                                revealed: None,
                            });
                            l.mailbox.located(
                                l.tick,
                                crate::logistics::mail::Notice::ShipBuilt,
                                at,
                            );
                            y.boards = 0;
                            notify = true;
                        } else {
                            y.boards += 1
                        }
                        y.returning = true;
                        trip.route = back;
                    }
                }
            } else if l.management().producing(f)
                && frame % 48 == 46
                && b.stock[1] > 0
                && b.staffed()
                && b.home
            {
                let Some(route) = path(net, n, y.shore, 16, false) else {
                    continue;
                };
                let b = l.works.buildings.get_mut(&f).unwrap();
                b.stock[1] -= 1;
                b.shipwright_work();
                l.works.production.used[1] += 1;
                l.works.index(f);
                y.worker = Some(Journey::new(n, route));
            }
        }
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
        for v in &mut self.vessels {
            let was_sailing = v.sailing();
            let arrived = v.trip.walk(net.base.world, 16);
            if was_sailing && v.landed() {
                l.mailbox
                    .located(l.tick, crate::logistics::mail::Notice::Landed, v.position());
            }
            if !arrived || v.destination.is_some() {
                continue;
            }
            if frame % 100 != 99 {
                continue;
            }
            let Some(f) = v.loading else { continue };
            if !l.stores.contains_key(&f) {
                continue;
            }
            let mut ready = true;
            for m in [Material::Board, Material::Stone] {
                let have = l.stock_left(l.store(f), m);
                let need = usize::from(required(m));
                if have >= need {
                    continue;
                }
                ready = false;
                let ordered = l
                    .wares
                    .values()
                    .filter(|w| w.material == m && w.target == f && w.to_building)
                    .count();
                if have + ordered < need {
                    if let Some(src) = l.nearest(net, f, |d| {
                        d.flag != f
                            && l.stock_left(d, m) > 0
                            && net.freight(d.flag, f, &l.load).is_some()
                    }) {
                        let id = l.reserve(m, f, true, l.tick);
                        l.wares.get_mut(&id).unwrap().source = src;
                    }
                }
            }
            let builder = Job::Builder as usize;
            if l.store(f).stock.workers[builder] == 0 {
                if let std::collections::btree_map::Entry::Vacant(request) = self.builders.entry(f)
                {
                    if let Ok(src) = l.hiring(net, f, Job::Builder) {
                        if src == f {
                            // Make a builder from a local helper and hammer once.
                            l.take_employee(src, Job::Builder);
                            l.store_mut(src).stock.workers[builder] += 1;
                        } else if let Some(mut route) = field::road_path(net, src, f) {
                            route.push_front(net.flag(src).unwrap().position);
                            route.push_back(l.store(f).position);
                            l.take_employee(src, Job::Builder);
                            request.insert(Journey::new(l.store(src).position, route));
                        }
                    }
                }
                continue;
            }
            if ready {
                let s = &mut l.store_mut(f).stock;
                for m in [Material::Board, Material::Stone] {
                    s.wares[m as usize] -= required(m)
                }
                s.workers[builder] -= 1;
                l.mailbox.located(
                    l.tick,
                    crate::logistics::mail::Notice::ExpeditionReady,
                    v.position(),
                );
                v.expedition = true;
                v.loading = None;
                notify = true;
            }
        }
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
    let id = WorkerId(l.next_worker);
    l.next_worker += 1;
    l.workers.insert(
        id,
        Worker {
            id,
            job: Job::Builder,
            home: l.depot.flag,
            owner: 0,
            node: n,
            motion: None,
            facing: Direction::SouthEast,
            duty: Duty::Workplace(f, Task::Builder),
            cargo: None,
            pickup: None,
            waiting: None,
            last_progress: l.tick,
            goal: None,
            walk: None,
            path: Default::default(),
            entering: None,
            retry_revision: None,
        },
    );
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
