use super::*;

const MATERIALS: [Material; 2] = [Material::Board, Material::Stone];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::logistics::campaign) struct Preparation {
    wares: [u16; 2],
    builder: bool,
    inbound: Option<WorkerId>,
}

impl Preparation {
    pub(super) fn ready(&self) -> bool {
        self.builder && self.wares == MATERIALS.map(required)
    }
    fn collect(&mut self, l: &mut Logistics, f: FlagId) {
        for (i, m) in MATERIALS.into_iter().enumerate() {
            let count = (required(m) - self.wares[i]).min(l.stock_left(l.store(f), m) as u16);
            l.store_mut(f).stock.wares[m as usize] -= count;
            self.wares[i] += count;
        }
        let builders = &mut l.store_mut(f).stock.workers[Job::Builder as usize];
        if !self.builder && *builders > 0 {
            self.builder = true;
            *builders -= 1;
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Voyages {
    pub(super) preparing: BTreeMap<FlagId, Preparation>,
    pub(super) returning: BTreeMap<usize, Option<FlagId>>,
}

fn unload(l: &mut Logistics, f: FlagId) {
    let stock = &mut l.store_mut(f).stock;
    stock.workers[Job::Builder as usize] += 1;
    for m in MATERIALS {
        stock.wares[m as usize] += required(m);
    }
    l.works.wake.material(Material::Board);
}

impl Campaign {
    pub(crate) fn preparation(&self, port: FlagId) -> Option<([u16; 2], bool)> {
        let p = self.maritime.voyages.preparing.get(&port)?;
        Some((p.wares, p.builder))
    }
    pub fn preparing(&self, port: FlagId) -> bool {
        self.maritime.voyages.preparing.contains_key(&port)
    }

    pub fn manifest(&self, i: usize) -> Vec<StockItem> {
        if self.ships().get(i).is_some_and(|s| s.expedition) {
            let mut items = Vec::new();
            for m in MATERIALS {
                items.extend(std::iter::repeat_n(
                    StockItem::Ware(m),
                    required(m) as usize,
                ));
            }
            items.push(StockItem::Worker(Job::Builder));
            items
        } else {
            self.maritime.freight_manifest(i)
        }
    }
    pub fn ship_port(&self, i: usize) -> Option<FlagId> {
        let f = &self.maritime;
        self.ships()
            .get(i)?
            .loading
            .or_else(|| f.freight_port(i))
            .or_else(|| f.voyages.returning.get(&i).copied().flatten())
    }
    pub fn recalling(&self, i: usize) -> bool {
        self.maritime.voyages.returning.contains_key(&i)
    }
    pub fn courses(&self, net: &Network, i: usize) -> [Option<Node>; 6] {
        let Some(ship) = self
            .ships()
            .get(i)
            .filter(|s| s.expedition && !s.sailing() && !self.recalling(i))
        else {
            return [None; 6];
        };
        self.maritime.courses(net, ship.position())
    }
}

impl Fleet {
    pub(super) fn count_preparations(&self, totals: &mut Overview) {
        for p in self.voyages.preparing.values() {
            totals.workers[Job::Builder as usize] += u32::from(p.builder);
            for (i, m) in MATERIALS.into_iter().enumerate() {
                totals.wares[m as usize] += u32::from(p.wares[i]);
            }
        }
    }
    pub(super) fn valid_expeditions(&self, l: &Logistics) -> bool {
        let dock = |f: FlagId| {
            l.stores.contains_key(&f)
                && l.building(f)
                    .is_some_and(|b| b.kind == BuildingKind::Harbor)
        };
        let mut assigned = BTreeSet::new();
        self.voyages.preparing.iter().all(|(&f, p)| {
            dock(f)
                && p.inbound.is_none_or(|id| id.0 < l.next_worker)
                && MATERIALS
                    .iter()
                    .enumerate()
                    .all(|(i, &m)| p.wares[i] <= required(m))
        }) && self
            .builders
            .keys()
            .all(|f| self.voyages.preparing.contains_key(f))
            && self
                .vessels
                .iter()
                .filter_map(|s| s.loading)
                .all(|f| self.voyages.preparing.contains_key(&f) && assigned.insert(f))
            && self.voyages.returning.iter().all(|(&i, &f)| {
                f.is_none_or(dock)
                    && self
                        .vessels
                        .get(i)
                        .is_some_and(|s| s.expedition && s.destination.is_none())
            })
    }

    pub(super) fn release_expedition(&mut self, l: &mut Logistics, n: Node, f: FlagId) {
        if let Some(p) = self.voyages.preparing.remove(&f) {
            for (i, m) in MATERIALS.into_iter().enumerate() {
                l.lost[m as usize] += u64::from(p.wares[i]);
            }
            if p.builder {
                let home = l.depots().next().map_or(l.depot.flag, |d| d.flag);
                l.new_worker(
                    home,
                    n,
                    Job::Builder,
                    Direction::SouthEast,
                    Duty::Homeless(0),
                );
            }
        }
        for (&i, target) in &mut self.voyages.returning {
            if *target == Some(f) {
                *target = None;
                self.vessels[i].trip.route.clear();
            }
        }
    }

    pub(super) fn prepare(&mut self, l: &mut Logistics, n: Node) -> Result<(), &'static str> {
        let f = l
            .depot_at(n)
            .filter(|d| {
                l.building(d.flag)
                    .is_some_and(|b| b.kind == BuildingKind::Harbor)
            })
            .ok_or("Select a completed harbor")?
            .flag;
        let std::collections::btree_map::Entry::Vacant(slot) = self.voyages.preparing.entry(f)
        else {
            return Err("Expedition already requested");
        };
        slot.insert(Preparation::default()).collect(l, f);
        Ok(())
    }

    pub(super) fn expedition_needs(&self) -> impl Iterator<Item = (FlagId, StockItem, usize)> + '_ {
        self.voyages
            .preparing
            .iter()
            .flat_map(|(&f, p)| {
                MATERIALS
                    .into_iter()
                    .enumerate()
                    .map(move |(i, m)| {
                        (f, StockItem::Ware(m), usize::from(required(m) - p.wares[i]))
                    })
                    .chain(std::iter::once((
                        f,
                        StockItem::Worker(Job::Builder),
                        usize::from(
                            !p.builder && p.inbound.is_none() && !self.builders.contains_key(&f),
                        ),
                    )))
            })
            .filter(|&(_, _, n)| n != 0)
    }

    pub(super) fn steer(&mut self, net: &Network, order: Order) -> Result<(), &'static str> {
        let available = |i: usize| {
            self.vessels.get(i).is_some_and(|v| {
                v.expedition && !v.sailing() && !self.voyages.returning.contains_key(&i)
            })
        };
        let (i, dest) = match order {
            Order::Explore(index, d) if available(index as usize) => {
                let i = index as usize;
                (i, self.courses(net, self.vessels[i].position())[d as usize])
            }
            Order::Sail(n) if net.base.world.wrap(n) == n => {
                let i = (0..self.vessels.len())
                    .find(|&i| available(i))
                    .ok_or("No idle expedition")?;
                let dest = self
                    .courses(net, self.vessels[i].position())
                    .into_iter()
                    .flatten()
                    .min_by_key(|&p| territory::distance(net.base.world, p, n));
                (i, dest)
            }
            _ => return Err("Schiff nicht bereit"),
        };
        let dest = dest.ok_or("No eligible coast on this heading")?;
        let route = self
            .sea_route(net, self.vessels[i].position(), dest)
            .ok_or("No navigable approach")?;
        let ship = &mut self.vessels[i];
        ship.destination = Some(dest);
        self.sail(i, route);
        Ok(())
    }

    pub(super) fn recall(&mut self, i: usize) -> Result<(), &'static str> {
        let ship = self
            .vessels
            .get_mut(i)
            .filter(|s| s.expedition && !self.voyages.returning.contains_key(&i))
            .ok_or("No active expedition")?;
        ship.destination = None;
        self.motion.awake.insert(i);
        ship.trip.route.clear();
        // Keep the committed step and the complete manifest.
        self.voyages.returning.insert(i, None);
        Ok(())
    }

    fn return_cargo(&mut self, net: &Network, l: &mut Logistics) {
        let waiting: Vec<_> = self
            .voyages
            .returning
            .iter()
            .filter(|&(&i, _)| !self.vessels[i].sailing())
            .map(|(&i, &f)| (i, f))
            .collect();
        for (i, target) in waiting {
            if let Some(f) = target {
                unload(l, f);
                self.vessels[i].expedition = false;
                self.voyages.returning.remove(&i);
            } else {
                let at = self.vessels[i].position();
                if let Some((f, route)) = l
                    .stores
                    .values()
                    .filter(|s| {
                        l.building(s.flag)
                            .is_some_and(|b| b.kind == BuildingKind::Harbor)
                    })
                    .filter_map(|s| Some((s.flag, self.sea_route(net, at, s.position)?)))
                    .min_by_key(|(_, p)| p.len())
                {
                    self.voyages.returning.insert(i, Some(f));
                    self.sail(i, route);
                }
            }
        }
    }

    pub(super) fn supply_expeditions(&mut self, net: &Network, l: &mut Logistics) -> bool {
        self.return_cargo(net, l);
        let mut loaded = false;
        for f in self.voyages.preparing.keys().copied().collect::<Vec<_>>() {
            let p = self.voyages.preparing.get_mut(&f).unwrap();
            p.inbound = p.inbound.filter(|id| {
                l.workers.get(id).is_some_and(|w| {
                    w.job == Job::Builder
                        && (w.duty == Duty::Transfer(f)
                            || (w.duty == Duty::Returning && w.home == f))
                })
            });
            // Legacy journeys finish on their original path. New hires use
            // the same visible gate, road and recovery as other transfers.
            if self.builders.contains_key(&f) {
                continue;
            }
            p.collect(l, f);
            if !p.builder && p.inbound.is_none() {
                if let Ok(src) = l.hiring(net, f, Job::Builder) {
                    if src == f {
                        l.take_employee(f, Job::Builder);
                        p.builder = true;
                    } else {
                        l.take_employee(src, Job::Builder);
                        let id = l.send_from(net, src, Duty::Transfer(f), None);
                        l.workers.get_mut(&id).unwrap().job = Job::Builder;
                        p.inbound = Some(id);
                    }
                }
            }
            for (i, m) in MATERIALS.into_iter().enumerate() {
                let missing = usize::from(required(m) - p.wares[i]);
                if missing == 0 {
                    continue;
                }
                let inbound = l
                    .wares
                    .values()
                    .filter(|w| w.material == m && w.target == f && w.to_building)
                    .count();
                for _ in inbound..missing {
                    let Some(src) = l.supply(net, f, m) else {
                        break;
                    };
                    let id = l.reserve(m, f, true, l.tick);
                    l.wares.get_mut(&id).unwrap().source = src;
                }
            }
            if !p.ready() {
                continue;
            }
            let port = l.store(f).position;
            let index = if let Some(i) = self.vessels.iter().position(|v| v.loading == Some(f)) {
                i
            } else {
                let Some((i, route)) = self
                    .vessels
                    .iter()
                    .enumerate()
                    .filter(|(i, v)| {
                        !self.busy(*i) && !v.expedition && !v.sailing() && !v.loading()
                    })
                    .filter_map(|(i, v)| Some((i, self.sea_route(net, v.position(), port)?)))
                    .min_by_key(|(_, route)| route.len())
                else {
                    continue;
                };
                self.vessels[i].loading = Some(f);
                self.sail(i, route);
                i
            };
            let ship = &self.vessels[index];
            if ship.sailing() {
                continue;
            }
            let at = ship.position();
            self.voyages.preparing.remove(&f);
            self.vessels[index].loading = None;
            if self.courses(net, at).iter().all(Option::is_none) {
                unload(l, f);
                continue;
            }
            self.vessels[index].expedition = true;
            l.mailbox.located(l.tick, mail::Notice::ExpeditionReady, at);
            loaded = true;
        }
        loaded
    }
}
