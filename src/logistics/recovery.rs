//! Evacuation is a change of destination, never a change of position.
//! Doors, carried wares and unfinished steps survive topology edits.
use super::*;
use crate::world::Size;

impl Logistics {
    pub fn can_demolish(&self, net: &Network, player: u8, position: Node) -> bool {
        // The headquarters is not a workplace. Gold omits its destroy button.
        player == self.depot.owner
            && self
                .building_at(position)
                .is_some_and(|b| net.flag(b.flag).is_some_and(|j| j.flag.owner == player))
    }

    /// Stock consumed by explicit demolition, separate from recipe inputs
    /// and materials already built into a site.
    pub fn demolition_losses(&self) -> &[u64; 31] {
        &self.lost
    }

    pub(crate) fn demolish(&mut self, net: &mut Network, player: u8, position: Node) -> bool {
        if !self.can_demolish(net, player, position) {
            return false;
        }
        let f = self.works.at.remove(&position).unwrap();
        let b = self.works.buildings.remove(&f).unwrap();
        self.works.vacant.remove(&f);
        self.works.garrisons.remove(&f);
        for consumers in &mut self.works.consumers {
            consumers.remove(&f);
        }
        self.clear_controls(f);
        if !self.contest && b.kind.garrison() > 0 {
            let mut posts = std::mem::take(&mut self.local_posts);
            posts.withdraw_post(net, self, position);
            self.local_posts = posts;
        }
        self.shipyards.remove(&position);
        net.detach(position, f, b.kind.size() == Size::Large);
        // BUILDINGS::Remove skips ignition for an unfinished site.
        if b.stage == Stage::Ready {
            self.place_fire(net, position, crate::world::Remains::ignite(b.kind.size()));
        }
        if b.kind == BuildingKind::Hunter {
            self.works.hunting = self
                .works
                .buildings
                .values()
                .any(|b| b.kind == BuildingKind::Hunter);
        }
        if let Some(tree) = b.cutting {
            self.works.claims.remove(&tree);
            // No log exists before the final chop. Restore an interrupted
            // falling tree to the mature phase without producing timber.
            let object = net.queries().object(tree);
            if object & 0xfc38 != 0xc430 && object & 0xfc08 == 0xc408 {
                net.set_object(tree, (object & !0x38) | 0x30);
            }
        }
        if let Some(id) = b.assigned {
            self.dismiss(net, id);
        }
        for (total, count) in self.lost.iter_mut().zip(b.destroyed()) {
            *total += count;
        }
        if let Some(store) = self.stores.remove(&f) {
            for (total, &count) in self.lost.iter_mut().zip(store.stock.wares()) {
                *total += u64::from(count);
            }
            // Workers already outside keep their jobs. A porter is the
            // gate's transient actor, never an extra recruitable helper.
            for w in self.workers.values_mut() {
                if w.home == f {
                    w.home = self.depot.flag;
                    w.retry_revision = None;
                    if w.porter() {
                        w.duty = Duty::EvacuatingPorter;
                    }
                    if matches!(w.duty, Duty::Returning | Duty::EvacuatingPorter) {
                        w.walk = None;
                        w.path.clear();
                    }
                }
                if w.duty == Duty::Transfer(f) {
                    w.duty = Duty::Returning;
                }
            }
            for job in Job::ALL {
                for _ in 0..store.stock.workers[job as usize] {
                    self.recover_field(net, position, job, Direction::SouthEast);
                }
            }
        }
        self.cancel_deliveries(net, f);
        // The campaign owns contested land and recalculates it from all
        // players' live origins. A lone settlement has only the HQ baseline
        // and the surviving staffed garrisons' overlapping additions.
        if !self.contest && b.kind.garrison() > 0 && b.staffed() {
            self.depot.land = self
                .depot
                .land
                .saturating_sub(net.state.claims.len() as u16);
            net.state.claims.clear();
            net.state.borders.clear();
            net.state.edges.clear();
            for id in &self.works.garrisons {
                let other = &self.works.buildings[id];
                if other.staffed() {
                    let delta = depot::extend(net, other.position, player, other.kind.radius());
                    self.depot.land = self.depot.land.saturating_add(delta);
                }
            }
        }
        true
    }

    fn cancel_deliveries(&mut self, net: &Network, removed: FlagId) {
        // Reserved stock has not left the warehouse. Retire only the
        // reservation. A vanished source has already accounted for its stock.
        self.requests.retain(|id| {
            let v = &self.wares[id];
            if v.source != removed && !(v.to_building && v.target == removed) {
                return true;
            }
            if v.to_building && !self.stores.contains_key(&v.target) {
                if let Some(b) = self.works.buildings.get_mut(&v.target) {
                    b.inbound[v.material as usize] -= 1;
                    self.works.index(v.target);
                }
            }
            self.wares.remove(id);
            false
        });
        let interrupted: Vec<_> = self
            .wares
            .iter()
            .filter_map(|(&id, v)| (v.to_building && v.target == removed).then_some(id))
            .collect();
        for id in interrupted {
            let v = &self.wares[&id];
            let flag = match v.location {
                Location::Reserved => unreachable!(),
                Location::Flag { flag, .. } => flag,
                Location::Carried(by) => {
                    let actor = &self.workers[&by];
                    net.flag_at(actor.node).or(actor.goal).unwrap_or(removed)
                }
            };
            if let Some(target) = self.nearest(net, flag, |d| {
                self.accepts(d.flag, StockItem::Ware(v.material))
            }) {
                self.wares.get_mut(&id).unwrap().target = target;
            } else {
                // A porter blocked by a full flag must keep this load in
                // hand instead of recreating the cancelled reservation.
                if let Location::Carried(by) = v.location {
                    if let Some(w) = self.workers.get_mut(&by).filter(|w| w.duty == Duty::Porter) {
                        w.duty = Duty::EvacuatingPorter;
                    }
                }
                self.mark_unassigned(id);
            }
            let ware = self.wares.get_mut(&id).unwrap();
            if let Some(by) = ware.claimed_by.take() {
                let w = self.workers.get_mut(&by).unwrap();
                w.pickup = None;
                w.goal = None;
                self.works.stats.lost_claims += 1;
            }
        }
        // A carrier can be halfway through the door. Complete the physical
        // step, turn around and put the same load back into circulation.
        let inside: Vec<_> = self
            .workers
            .values()
            .filter_map(|w| (w.entering == Some(removed)).then_some(w.id))
            .collect();
        for id in inside {
            self.dismiss(net, id);
        }
        self.reroute(net);
    }

    pub(super) fn mark_unassigned(&mut self, id: WareId) {
        let ware = self.wares.get_mut(&id).unwrap();
        ware.target = FlagId::UNASSIGNED;
        ware.next = None;
        self.unassigned.insert(id);
    }

    /// CancelRequests, Put and Dispatch keep a refused load at a real
    /// flag until a new order exists. A load still in hand must finish
    /// its physical leg first. Retry only loads without a destination.
    pub(super) fn redispatch(&mut self, net: &Network) {
        if self.unassigned.is_empty() {
            return;
        }
        let mut pending = std::mem::take(&mut self.unassigned);
        // A full flag can hold eight identical loads. Only positive
        // matches need a new search as we reserve customer capacity.
        let mut blocked = BTreeSet::new();
        pending.retain(|id| {
            let ware = &self.wares[id];
            let Location::Flag { flag, .. } = ware.location else {
                return true;
            };
            let m = ware.material;
            if blocked.contains(&(flag, m)) {
                return true;
            }
            if self.works.consumers[m as usize].is_empty()
                && !self
                    .depots()
                    .any(|d| self.accepts(d.flag, StockItem::Ware(m)))
            {
                blocked.insert((flag, m));
                return true;
            }
            // A porter can reclaim a load at its own entrance. Ordinary
            // output routing excludes that flag to avoid self-delivery.
            let (to, next) = if (flag == self.depot.flag || self.stores.contains_key(&flag))
                && self.accepts(flag, StockItem::Ware(m))
            {
                (flag, None)
            } else {
                let Some(to) = self.destination(net, flag, m) else {
                    blocked.insert((flag, m));
                    return true;
                };
                let Some(next) = net
                    .freight(flag, to, &self.load)
                    .and_then(|route| route.roads.first().copied())
                else {
                    blocked.insert((flag, m));
                    return true;
                };
                (to, Some(next))
            };
            self.record_inbound(to, m);
            let ware = self.wares.get_mut(id).unwrap();
            ware.target = to;
            ware.next = next;
            ware.last_progress = self.tick;
            false
        });
        self.unassigned = pending;
    }

    /// Reclaim a redirected load already at its destination's entrance.
    /// No outgoing carrier can pick it up because its route is empty.
    pub(super) fn collect_returns(&mut self, net: &Network) {
        let pickup = self.depots().filter(|d| d.gate.is_none()).find_map(|d| {
            self.slots.get(&d.flag)?.iter().flatten().find_map(|&id| {
                let v = &self.wares[&id];
                (v.target == d.flag && v.to_building && v.claimed_by.is_none())
                    .then_some((d.flag, id))
            })
        });
        if let Some((f, id)) = pickup {
            let by = self.send_from(net, f, Duty::Porter, None);
            self.workers.get_mut(&by).unwrap().pickup = Some(id);
            self.wares.get_mut(&id).unwrap().claimed_by = Some(by);
        }
    }

    pub(super) fn retire_carrier(&mut self, net: &Network, id: WorkerId) {
        let w = self.workers.get_mut(&id).unwrap();
        w.retry_revision = None;
        w.walk = None;
        if let Some(load) = w.pickup.take() {
            self.wares.get_mut(&load).unwrap().claimed_by = None;
            self.works.stats.lost_claims += 1;
        }
        w.duty = if matches!(w.duty, Duty::Recruit(_)) && net.road_at(w.node).is_some() {
            w.goal = None;
            Duty::Returning
        } else {
            Duty::Displaced
        };
        w.waiting = Some(Wait::RemovedRoad);
    }

    // RemoveRoad interrupts more than its assigned carrier. Recruits or
    // specialists may be crossing it to reach a different destination.
    pub(super) fn interrupt_journeys(&mut self, net: &Network) {
        let interrupted: Vec<_> = self
            .workers
            .values()
            .filter_map(|w| {
                let target = match w.duty {
                    Duty::Workplace(f, Task::Approach) => f,
                    Duty::Recruit(r) => net.road(r)?.from,
                    _ => return None,
                };
                let can_reach = |f| {
                    net.route(f, target, Mode::Walk)
                        .is_ok_and(|s| s.route.is_some())
                };
                let connected = net.flag_at(w.node).is_some_and(can_reach)
                    || net
                        .road_at(w.node)
                        .and_then(|r| net.road(r))
                        .is_some_and(|s| s.kind == Kind::Land && can_reach(s.from));
                (!connected).then_some(w.id)
            })
            .collect();
        for id in interrupted {
            self.dismiss(net, id);
        }
    }

    pub(super) fn dismiss(&mut self, net: &Network, id: WorkerId) {
        let mut w = self.workers.remove(&id).unwrap();
        self.release(&w);
        match w.duty {
            Duty::Workplace(f, task) => {
                if let Task::Outside { target, .. } = task {
                    self.works.claims.remove(&target);
                    self.works.carcasses.remove(&target);
                    self.wildlife.release(target);
                }
                if let Some(b) = self.works.buildings.get_mut(&f) {
                    b.assigned = None;
                    b.home = false;
                    b.manned = false;
                    b.blocked = Some(Blocker::NoPath);
                    self.works.vacant.insert(f);
                    self.works.index(f);
                }
            }
            Duty::Recruit(r) | Duty::Serve(r) => {
                if w.job == Job::Donkey {
                    self.donkeys.remove(&r);
                } else {
                    self.load.retire(r);
                    self.staff.insert(r, None);
                    self.needed.insert(r);
                }
            }
            _ => {}
        }
        if let Some(load) = w.pickup.take() {
            self.wares.get_mut(&load).unwrap().claimed_by = None;
            self.works.stats.lost_claims += 1;
        }
        w.duty = if w.porter() {
            Duty::EvacuatingPorter
        } else {
            Duty::Returning
        };
        w.entering = None;
        w.waiting = None;
        w.goal = None;
        w.walk = None;
        w.retry_revision = None;
        w.path.clear();
        if let Some(home) = net
            .flag_at(w.node)
            .and_then(|f| self.return_depot(net, f, w.job))
        {
            w.home = home;
        }
        self.workers.insert(id, w);
    }

    pub(crate) fn recover_field(&mut self, net: &Network, at: Node, job: Job, facing: Direction) {
        let home = net
            .flag_at(at)
            .and_then(|f| self.return_depot(net, f, job))
            .unwrap_or(self.depot.flag);
        self.new_worker(home, at, job, facing, Duty::Returning);
    }

    fn admits(&self, f: FlagId, job: Job) -> bool {
        // FindStore checks StopFigure. Export controls future redistribution.
        !self
            .management()
            .policy(f, StockItem::Worker(job), Policy::Stop)
    }

    pub(super) fn return_depot(&self, net: &Network, f: FlagId, job: Job) -> Option<FlagId> {
        self.nearest(net, f, |d| self.admits(d.flag, job))
    }
}

impl Logistics {
    /// Returns false only once this actor has physically passed a door.
    pub(super) fn walk_home(&mut self, net: &mut Network, w: &mut Worker) -> bool {
        if net.flag_at(w.node) == Some(w.home) {
            self.release(w);
        }
        let flag = net.flag_at(w.node);
        if w.node == self.store(w.home).position {
            if let Some(id) = w.cargo {
                // Only a load addressed to this store may enter its stock.
                if !self.wares[&id].to_building || self.wares[&id].target != w.home {
                    self.walk(net, w, Direction::SouthEast, true);
                    return true;
                }
                self.receive(id, w.home);
            }
            let depot = self.store_mut(w.home);
            if depot.gate.is_none() {
                depot.door_open = false;
            }
            if !w.porter() {
                depot.stock.workers[w.job as usize] += 1;
                if w.job == Job::Helper {
                    self.counts.returned += 1;
                }
            }
            self.release(w);
            return false;
        }

        if let Some(f) = flag {
            w.path.clear();
            if let Some(id) = w.cargo {
                let v = &self.wares[&id];
                if v.to_building && v.target == f {
                    w.entering = Some(f);
                    self.walk(net, w, Direction::NorthWest, true);
                    return true;
                }
                if self.put(net, f, id) {
                    w.cargo = None;
                } else if f == w.home {
                    w.waiting = Some(Wait::FullFlag);
                    return true;
                }
            }
            if !self.admits(w.home, w.job) {
                if let Some(home) = self.return_depot(net, f, w.job) {
                    w.home = home;
                    w.walk = None;
                }
            }
            if f == w.home && self.admits(w.home, w.job) {
                // Returning personnel can enter while a worker leaves.
                // Neither the dispatch token nor a ware slot is needed.
                self.store_mut(w.home).door_open = true;
                self.walk(net, w, Direction::NorthWest, true);
                return true;
            }
        }
        if w.path.is_empty()
            && self.admits(w.home, w.job)
            && (flag.is_some() || net.road_at(w.node).is_some())
        {
            self.travel_to(net, w, w.home);
            if w.waiting != Some(Wait::Disconnected) {
                return true;
            }
            if let Some(home) = flag.and_then(|f| self.return_depot(net, f, w.job)) {
                w.waiting = None;
                w.home = home;
                w.walk = None;
                return true;
            }
        }

        // The road underfoot or the remaining approach is gone. Walk to
        // a reachable flag, then use ordinary road routing again. Never
        // discard a worker if the closest warehouse is across open water.
        w.walk = None;
        let world = net.base.world;
        if w.path.front().is_none_or(|&d| {
            let next = world.neighbour(w.node, d);
            net.flag_at(next).is_none() && !net.queries().site(next).can_pass
        }) {
            if !self.depots().any(|d| self.admits(d.flag, w.job)) {
                w.waiting = Some(Wait::Disconnected);
                return true;
            }
            let Some((home, mut path)) = forestry::trail_to(net, w.node, None, |n| {
                net.flag_at(n)
                    .filter(|_| n != w.node)
                    .and_then(|f| self.return_depot(net, f, w.job))
            }) else {
                w.waiting = Some(Wait::Disconnected);
                return true;
            };
            // Return trips can span more than one Gold path leg. Keep
            // only the current leg, then reconsider the available roads.
            path.truncate(forestry::MAX_WALK);
            w.home = home;
            w.path = path;
        }
        w.waiting = None;
        if let Some(d) = w.path.pop_front() {
            self.walk(net, w, d, false);
        }
        true
    }
}
