//! Evacuation is a change of destination, never a change of position.
//! Doors, carried wares and unfinished steps survive topology edits.
use super::*;
use crate::world::Size;

#[derive(Default, Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Evacuation {
    pub hq_lost: bool,
    pub searched: bool,
}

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
        let b = self.detach_workplace(net, position);
        let f = b.flag;
        self.destroy_workplace(net, b, f, position);
        true
    }

    fn detach_workplace(&mut self, net: &mut Network, position: Node) -> Building {
        let f = self.works.at.remove(&position).unwrap();
        let b = self.works.buildings.remove(&f).unwrap();
        self.works.wake.material(Material::Board);
        self.works.wake.material(Material::Stone);
        self.works.vacant.remove(&f);
        self.works.garrisons.remove(&f);
        self.works.academy_targets.remove(&f);
        if let Some(class) = self.works.academies.remove(&f) {
            for id in class {
                self.dismiss(net, id);
            }
        }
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
        b
    }

    /// The building stock stays inside. Gate cargo belongs to the lost
    /// flag, while deliveries still in transit stay with the old player.
    pub(super) fn yield_post(&mut self, net: &mut Network, position: Node) -> Building {
        let b = self.detach_workplace(net, position);
        if let Some(id) = b.assigned {
            self.dismiss(net, id);
        }
        self.cancel_deliveries(net, b.flag);
        self.lose_junction(net, b.flag);
        b
    }

    pub(super) fn lose_junction(&mut self, net: &mut Network, f: FlagId) {
        // The entire queue leaves the graph here, without the individual
        // pickups that normally update the waiting cost in take().
        let slots = self.slots.remove(&f).unwrap_or_default();
        self.load.waiting(f, 0).expect("empty junction");
        for id in slots.into_iter().flatten() {
            let v = self.wares.remove(&id).unwrap();
            self.unassigned.remove(&id);
            if let Some(by) = v.claimed_by {
                self.workers.get_mut(&by).unwrap().pickup = None;
            }
            if v.to_building {
                self.release_inbound(v.target, v.material);
            }
            self.lost[v.material as usize] += 1;
        }
        // Explicit flag deliveries may also target a captured gate.
        self.requests.retain(|id| {
            if self.wares[id].target == f {
                self.wares.remove(id);
                false
            } else {
                true
            }
        });
        let interrupted: Vec<_> = self
            .wares
            .iter()
            .filter_map(|(&id, v)| (v.target == f).then_some(id))
            .collect();
        for id in interrupted {
            self.wares.get_mut(&id).unwrap().to_building = true;
            self.mark_unassigned(id);
        }
        let owner = self.depot.owner;
        if net.draft().is_some() {
            let _ = net.apply(owner, Edit::Cancel);
        }
        self.edit(net, owner, Edit::RemoveFlag(f))
            .expect("detached entrance");
    }

    fn destroy_workplace(&mut self, net: &mut Network, b: Building, f: FlagId, position: Node) {
        #[cfg(test)]
        campaign::evaluation::loss(self.depot.owner, self.tick, position, b.stage);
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
            self.empty_store(f, position, store.stock, [0; 5]);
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
                    let delta =
                        depot::extend(net, other.position, self.depot.owner, other.kind.radius());
                    self.depot.land = self.depot.land.saturating_add(delta);
                }
            }
        }
    }

    pub(super) fn destroy_headquarters(&mut self, net: &mut Network) {
        if !self.has_headquarters() {
            return;
        }
        let (f, at) = (self.depot.flag, self.depot.position);
        self.evacuation.hq_lost = true;
        self.depot.logs.clear();
        self.depot.gate = None;
        self.depot.door_open = false;
        self.clear_controls(f);
        let stock = std::mem::take(&mut self.depot.stock);
        let reserves = self.release_reserve();
        net.remove_headquarters(at);
        self.place_fire(net, at, crate::world::Remains::ignite(Size::Large));
        self.empty_store(f, at, stock, reserves);
        self.cancel_deliveries(net, f);
        // Conquest removes the HQ junction even under overlapping claims.
        // Ordinary store demolition still leaves a usable flag.
        self.lose_junction(net, f);
    }

    fn empty_store(&mut self, f: FlagId, at: Node, stock: Inventory, reserves: [u8; 5]) {
        // Reserved units still belong to inventory. A physical load has
        // already been debited, even if its porter is just leaving the door.
        for (total, &count) in self.lost.iter_mut().zip(stock.wares()) {
            *total += u64::from(count);
        }
        let fallback = self.depots().next().map_or(self.depot.flag, |d| d.flag);
        for w in self.workers.values_mut() {
            if w.home == f {
                w.home = fallback;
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
            let held = Job::RANKS
                .iter()
                .position(|&rank| rank == job)
                .map_or(0, |i| reserves[i]);
            for _ in 0..usize::from(stock.workers[job as usize]) + usize::from(held) {
                self.new_worker(fallback, at, job, Direction::SouthEast, Duty::Homeless(0));
            }
        }
    }

    // An open store has no inbound counter. A demolished recipient
    // has already left the demand index.
    pub(super) fn release_inbound(&mut self, target: FlagId, m: Material) {
        if self.controls_store(target) {
            return;
        }
        if let Some(b) = self.works.buildings.get_mut(&target) {
            b.inbound[m as usize] -= 1;
            self.works.index(target);
        }
    }

    // Reserved units still belong to inventory. Only retire the order,
    // preserving the FIFO of unrelated shipments.
    pub(super) fn cancel_requests(&mut self, cancel: impl Fn(&Ware, &Load) -> bool) {
        let mut requests = std::mem::take(&mut self.requests);
        requests.retain(|id| {
            if !cancel(&self.wares[id], &self.load) {
                return true;
            }
            let ware = self.wares.remove(id).unwrap();
            if self.controls_store(ware.source) {
                self.wake_store(ware.source);
            }
            if ware.to_building {
                self.release_inbound(ware.target, ware.material);
            }
            false
        });
        self.requests = requests;
    }

    fn cancel_deliveries(&mut self, net: &mut Network, removed: FlagId) {
        self.cancel_requests(|v, _| v.source == removed || (v.to_building && v.target == removed));
        let interrupted: Vec<_> = self
            .wares()
            .filter_map(|(id, v)| (v.to_building && v.target == removed).then_some(id))
            .collect();
        for id in interrupted {
            self.recall(id);
        }
        // A carrier can be halfway through the door. Complete the physical
        // step, turn around and put the same load back into circulation.
        let inside: Vec<_> = self
            .workers
            .values()
            .filter_map(|w| (w.entering == Some(removed)).then_some(w.id))
            .collect();
        let close_water = inside.iter().any(|id| {
            matches!(self.workers[id].duty, Duty::Serve(_)) && self.workers[id].boatman(net)
        });
        for id in inside {
            self.dismiss(net, id);
        }
        // A demolished recipient can dismiss a boatman on the door step
        // without removing the flag or changing any road IDs.
        if close_water {
            net.service_changed();
            self.works.wake.network_changed();
            self.reroute(net, true);
        }
    }

    fn clear_pickup(&mut self, id: WareId) {
        if let Some(by) = self.wares.get_mut(&id).unwrap().claimed_by.take() {
            let w = self.workers.get_mut(&by).unwrap();
            w.pickup = None;
            w.goal = None;
            self.works.stats.lost_claims += 1;
        }
    }

    // TRANSPORTS::Cancel releases an order, never the physical load.
    // A blocked porter must not recreate that order on returning inside.
    fn recall(&mut self, id: WareId) {
        self.clear_pickup(id);
        let v = &self.wares[&id];
        if let Location::Carried(by) = v.location {
            let w = self.workers.get_mut(&by).unwrap();
            if w.duty == Duty::Porter {
                w.duty = Duty::EvacuatingPorter;
            }
        }
        self.release_inbound(v.target, v.material);
        self.mark_unassigned(id);
    }

    pub(super) fn mark_unassigned(&mut self, id: WareId) {
        let ware = self.wares.get_mut(&id).unwrap();
        ware.target = FlagId::UNASSIGNED;
        ware.next = None;
        self.unassigned.insert(id);
    }

    // Both an edit and a successful handoff can expose a broken route.
    // The local store's porter needs no road. Explicit DispatchBoard
    // commands keep their requested flag through a disconnection.
    pub(super) fn route_at_flag(&mut self, net: &Network, flag: FlagId, id: WareId) {
        let v = &self.wares[&id];
        if v.target == FlagId::UNASSIGNED || v.target == flag || v.delivered.is_some() {
            return;
        }
        let next = net
            .freight(flag, v.target, &self.load)
            .and_then(|route| route.road);
        if next.is_none() && v.to_building {
            self.recall(id);
        } else if next != v.next {
            self.clear_pickup(id);
            self.wares.get_mut(&id).unwrap().next = next;
        }
    }

    pub(super) fn reroute(&mut self, net: &Network, removed: bool) {
        #[cfg(test)]
        let _timing = crate::profile::time("reroute");
        if removed {
            self.cancel_disconnected(net);
        }
        let waiting: Vec<_> = self
            .wares()
            .filter_map(|(id, v)| match v.location {
                Location::Flag { flag, .. } => Some((id, flag)),
                _ => None,
            })
            .collect();
        for (id, flag) in waiting {
            // TRANS::Unlink recalls the old next leg even when a detour
            // exists. A split retires road IDs but preserves the order.
            let v = &self.wares[&id];
            if removed && v.to_building && v.next.is_some_and(|r| net.road(r).is_none()) {
                self.recall(id);
            } else {
                self.route_at_flag(net, flag, id);
            }
        }
    }

    fn cancel_disconnected(&mut self, net: &Network) {
        // Ignore load here. A busy road can temporarily push a valid
        // order beyond the weighted freight search budget.
        let disconnected = |v: &Ware, load: &Load| {
            v.to_building && !net.freight_connected(v.source, v.target, load)
        };
        self.cancel_requests(disconnected);
        // Outbound porters still have a known origin. Release the order
        // now so a full entrance cannot put it back in the depot FIFO.
        // Road carriers instead check from the *actual* next deposit,
        // which may change underneath them on a split or a rebuild.
        let outbound: Vec<_> = self
            .wares()
            .filter_map(|(id, v)| {
                let Location::Carried(by) = v.location else {
                    return None;
                };
                let w = &self.workers[&by];
                (w.duty == Duty::Porter && v.target != w.home && disconnected(v, &self.load))
                    .then_some(id)
            })
            .collect();
        for id in outbound {
            self.recall(id);
        }
    }

    // Older writers could persist a valid recipient and inbound count
    // with no way to pick up the ware. Run only after structural validation.
    // Do not re-optimize live hops from the load at the save boundary.
    pub(crate) fn restore_freight(&mut self, net: &Network) {
        self.cancel_disconnected(net);
        let stranded: Vec<_> = self
            .wares()
            .filter_map(|(id, v)| {
                let Location::Flag { flag, .. } = v.location else {
                    return None;
                };
                (v.to_building
                    && v.next.is_none()
                    && v.target != flag
                    && v.target != FlagId::UNASSIGNED)
                    .then_some((id, flag))
            })
            .collect();
        for (id, flag) in stranded {
            self.route_at_flag(net, flag, id);
        }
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
            let Some(to) = self.destination(net, flag, m) else {
                blocked.insert((flag, m));
                return true;
            };
            let next = if to == flag {
                None
            } else if let Some(road) = net
                .freight(flag, to, &self.load)
                .and_then(|route| route.road)
            {
                Some(road)
            } else {
                blocked.insert((flag, m));
                return true;
            };
            self.record_inbound(to, m);
            let ware = self.wares.get_mut(id).unwrap();
            ware.target = to;
            ware.next = next;
            ware.last_progress = self.tick;
            // Dispatch delivers directly into a local consumer. Stores
            // still collect through their shared porter gate.
            if to == flag && !self.controls_store(to) {
                self.remove_slot(*id);
                self.receive(*id, to);
            }
            false
        });
        self.unassigned = pending;
    }

    /// Reclaim a redirected load already at its destination's entrance.
    /// No outgoing carrier can pick it up because its route is empty.
    pub(super) fn collect_returns(&mut self, net: &Network) {
        let pickup = self
            .depots()
            .filter(|d| !self.exit_busy(d.flag))
            .find_map(|d| {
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

    pub(super) fn retire_carrier(
        &mut self,
        net: &Network,
        id: WorkerId,
        water: Option<&crate::roads::Segment>,
    ) {
        // A removed water edge cannot be retraced by a walking search.
        // Finish the current step, then row along its former geometry to
        // a shore with a return route, preferring the shorter crossing.
        let beach = water.and_then(|s| {
            let w = &self.workers[&id];
            if !matches!(w.duty, Duty::Serve(_)) {
                return None;
            }
            let pos = s.nodes.iter().position(|&n| n == w.node)?;
            let end = [s.from, s.to].into_iter().min_by_key(|&f| {
                let distance = if f == s.from {
                    pos
                } else {
                    s.steps.len() - pos
                };
                (
                    net.flag(f).is_none() || self.return_depot(net, f, Job::Helper).is_none(),
                    net.flag(f).is_none(),
                    distance,
                )
            })?;
            let path: VecDeque<_> = if end == s.from {
                s.steps[..pos].iter().rev().map(|d| d.opposite()).collect()
            } else {
                s.steps[pos..].iter().copied().collect()
            };
            Some(path)
        });
        let w = self.workers.get_mut(&id).unwrap();
        w.retry_revision = None;
        w.walk = None;
        if let Some(load) = w.pickup.take() {
            self.wares.get_mut(&load).unwrap().claimed_by = None;
            self.works.stats.lost_claims += 1;
        }
        w.duty = if water.is_some() {
            w.goal = None;
            let rowing = beach.is_some();
            w.path = beach.unwrap_or_default();
            Duty::RecoverBoat { rowing }
        } else if matches!(w.duty, Duty::Recruit(_)) && net.road_at(w.node).is_some() {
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
                    Duty::Recruit(r) => w.goal.unwrap_or(net.road(r)?.from),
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
                if let Task::Shipwright { target, .. } = task {
                    self.works.claims.remove(&target);
                }
                if let Task::Outside { target, .. } = task {
                    self.works.claims.remove(&target);
                    self.works.carcasses.remove(&target);
                    self.wildlife.release(target);
                }
                if let Some(class) = self.works.academies.get_mut(&f) {
                    class.remove(&id);
                    self.update_class(f);
                } else if let Some(b) = self.works.buildings.get_mut(&f) {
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
        w.duty = if w.boatman(net) {
            Duty::RecoverBoat { rowing: false }
        } else if w.porter() {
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

    pub(crate) fn recover_field(
        &mut self,
        net: &Network,
        at: Node,
        job: Job,
        facing: Direction,
    ) -> &mut Worker {
        let home = net
            .flag_at(at)
            .and_then(|f| self.return_depot(net, f, job))
            .unwrap_or(self.depot.flag);
        self.new_worker(home, at, job, facing, Duty::Returning)
    }

    fn admits(&self, f: FlagId, job: Job) -> bool {
        // FindStore checks StopFigure. Export controls future redistribution.
        self.controls_store(f)
            && !self
                .management()
                .policy(f, StockItem::Worker(job), Policy::Stop)
    }

    pub(super) fn return_depot(&self, net: &Network, f: FlagId, job: Job) -> Option<FlagId> {
        #[cfg(test)]
        let _role = crate::profile::role(job);
        self.nearest(net, f, |d| self.admits(d.flag, job))
    }
}

impl Logistics {
    // FIGURES::RunChaot decrements at a movement decision, never during
    // interpolation. All settlements share one search opportunity.
    pub(super) fn seek_shelter(
        &mut self,
        net: &mut Network,
        w: &mut Worker,
        timer: u8,
        rng: &mut crate::sim::GameplayRng,
    ) -> bool {
        #[cfg(test)]
        let _role = crate::profile::role(w.job);
        let remaining = match timer {
            0 if Job::RANKS.contains(&w.job) => 254,
            0 => 30 + (rng.draw() % 101) as u8,
            1 => return false,
            n => n,
        };
        if !std::mem::replace(&mut self.evacuation.searched, true)
            && self.depots().any(|d| self.admits(d.flag, w.job))
        {
            if let Some((home, path)) =
                forestry::trail_to(net, w.node, Some(forestry::MAX_WALK), |n| {
                    let f = net.flag_at(n)?;
                    self.admits(f, w.job).then_some(f)
                })
            {
                w.home = home;
                w.duty = Duty::Returning;
                w.path = path;
                return true;
            }
        }
        // North-east first, then clockwise. The two shallow turns get
        // six extra tickets each. Keep the draw in the gameplay stream.
        let mut choices = [Direction::East; 18];
        let mut len = 0;
        for i in [5, 0, 1, 2, 3, 4] {
            let d = Direction::ALL[i];
            let to = net.base.world.neighbour(w.node, d);
            if !net.queries().can_pass(to) {
                continue;
            }
            let weight = if matches!(i.abs_diff(w.facing as usize), 1 | 5) {
                7
            } else {
                1
            };
            choices[len..len + weight].fill(d);
            len += weight;
        }
        if len == 0 {
            // Gold deletes a completely trapped figure without LeaveBones.
            return false;
        }
        w.duty = Duty::Homeless(remaining - 1);
        w.waiting = Some(Wait::Disconnected);
        self.walk(net, w, choices[usize::from(rng.draw()) % len], false);
        true
    }

    // A displaced load cannot be put down at a permanently saturated
    // home entrance. Look for an actual free slot on the same return
    // network. Do not send indoor porter tokens out as road carriers.
    fn overflow_path(&self, net: &Network, w: &Worker, id: WareId) -> Option<VecDeque<Direction>> {
        let target = self.wares[&id].target;
        #[cfg(test)]
        let _role = crate::profile::role(w.job);
        let route = net.walk_from(w.home, |f| {
            !self.full(f)
                && (target == FlagId::UNASSIGNED
                    || f == target
                    || net.freight(f, target, &self.load).is_some())
        })?;
        let mut path = VecDeque::new();
        // Search started at home. Its predecessor chain points back there.
        for (&end, &id) in route.flags.iter().zip(&route.roads).rev() {
            let road = net.road(id)?;
            if road.to == end {
                path.extend(road.steps.iter().copied());
            } else {
                path.extend(road.steps.iter().rev().map(|d| d.opposite()));
            }
        }
        Some(path)
    }

    /// Returns false only once this actor has physically passed a door.
    pub(super) fn walk_home(&mut self, net: &mut Network, w: &mut Worker) -> bool {
        #[cfg(test)]
        let _role = crate::profile::role(w.job);
        if net.flag_at(w.node) == Some(w.home) {
            self.release(w);
        }
        let flag = net.flag_at(w.node);
        if self.controls_store(w.home) && w.node == self.store(w.home).position {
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
                if matches!(w.duty, Duty::RecoverBoat { .. }) {
                    depot.stock.wares[Material::Boat as usize] += 1;
                    self.works.production.equipped[Material::Boat as usize] -= 1;
                    self.works.wake.material(Material::Boat);
                }
                self.note_receipt(w.home, Receipt::Person(w.id));
                if w.job == Job::Helper {
                    self.counts.returned += 1;
                }
            }
            self.release(w);
            return false;
        }

        if let Some(f) = flag {
            if w.cargo.is_none() || f == w.home || !self.full(f) {
                w.path.clear();
            }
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
                    if !w.porter() && self.admits(f, w.job) {
                        if let Some(path) = self.overflow_path(net, w, id) {
                            w.walk = None;
                            w.path = path;
                        } else {
                            // A free home slot wakes this worker immediately.
                            // Other options use the existing overland retry.
                            w.retry_revision = Some(net.revision());
                        }
                    }
                    if w.path.is_empty() {
                        w.waiting = Some(Wait::FullFlag);
                        return true;
                    }
                }
            }
            if w.porter() && w.cargo.is_none() && self.depots().next().is_none() {
                // Indoor porter tokens have no separate profession to recover.
                self.release(w);
                return false;
            }
            if !self.admits(w.home, w.job) {
                if let Some(home) = self.return_depot(net, f, w.job) {
                    w.home = home;
                    w.walk = None;
                }
            }
            if w.cargo.is_none() && f == w.home && self.admits(w.home, w.job) {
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
            net.flag_at(next).is_none() && !net.queries().can_pass(next)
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
