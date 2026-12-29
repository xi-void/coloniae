use super::*;
use crate::roads::Segment;

impl Logistics {
    pub(super) fn walk(&mut self, net: &Network, w: &mut Worker, dir: Direction, gate: bool) {
        let world = net.base.world;
        let from = w.node;
        let to = world.neighbour(from, dir);
        let speed = if gate {
            14
        } else {
            let rise =
                i16::from(net.queries().elevation(to)) - i16::from(net.queries().elevation(from));
            slope_speed(&self.speeds, &mut self.phase, rise)
        };
        w.node = to;
        w.motion = Some(Motion {
            from,
            direction: dir,
            speed,
            remaining: 0u8.wrapping_sub(speed),
        });
        w.facing = dir;
        w.last_progress = self.tick;
        if let Some(id) = w.cargo {
            self.wares.get_mut(&id).unwrap().last_progress = self.tick;
        }
    }

    pub(super) fn release(&mut self, w: &Worker) {
        let depot = self.store_mut(w.home);
        if depot.gate == Some(w.id) {
            depot.gate = None;
            depot.door_open = false;
        }
    }

    pub(super) fn advance_worker(
        &mut self,
        net: &mut Network,
        w: &mut Worker,
        rng: &mut crate::sim::GameplayRng,
    ) -> bool {
        if let Some(m) = &mut w.motion {
            // Gold decrements an unsigned remaining fraction each tick.
            // Reaching zero clears MOVING. Idle dispatch runs next tick.
            m.remaining = m.remaining.saturating_sub(m.speed);
            let check = self.tick.is_multiple_of(5);
            let d = self.store_mut(w.home);
            if d.gate == Some(w.id) && check && (15..240).contains(&m.remaining) {
                d.door_open = m.direction == Direction::NorthWest;
                if d.door_open {
                    // Incoming store porters free the shared dispatch gate
                    // during the return animation (FIGURES::Step).
                    d.gate = None;
                }
            }
            if m.remaining == 0 {
                w.motion = None;
            }
            return true;
        }
        w.waiting = None;
        if let Some(flag) = w.entering.take() {
            self.receive(w.cargo.take().unwrap(), flag);
            self.walk(net, w, Direction::SouthEast, true);
            return true;
        }
        match w.duty {
            Duty::Expedition => self.release(w),
            // Production and construction advance these phases separately.
            // Avoid looking up both the building and gate on each idle tick.
            Duty::Workplace(_, Task::Inside | Task::Builder) => {}
            Duty::Workplace(f, task) => self.workplace(net, w, f, task, rng),
            Duty::Transfer(to) => {
                self.release(w);
                w.home = to;
                w.duty = Duty::Returning;
                return self.walk_home(net, w);
            }
            Duty::Porter => {
                if w.node == self.store(w.home).position {
                    let d = self.store_mut(w.home);
                    if d.gate.is_none() {
                        d.door_open = false;
                    }
                    // Restore the original reservation in its own depot.
                    if let Some(id) = w.cargo {
                        if self.wares[&id].target == w.home && self.wares[&id].to_building {
                            self.receive(id, w.home);
                            self.release(w);
                            return false;
                        }
                        let material = self.wares[&id].material;
                        let tree = self.wares.get_mut(&id).unwrap().tree.take();
                        let d = self.store_mut(w.home);
                        d.stock.wares[material as usize] += 1;
                        if material == Material::Log {
                            d.logs.push_front(tree)
                        }
                        // A blocked delivery is back in stock. Recheck
                        // the school order before reserving its coin again.
                        // Garrison coins retain their military order rules.
                        let v = &self.wares[&id];
                        if v.to_building
                            && self.building(v.target).is_some_and(|b| {
                                if b.stage != Stage::Ready {
                                    return false;
                                }
                                if b.kind == BuildingKind::Academy {
                                    return !self.management().producing(b.flag)
                                        || self.academy_target(b.flag) == 0;
                                }
                                material != Material::Coin
                                    && (!self.management().ordering(b.flag) || b.exhausted)
                            })
                        {
                            let target = v.target;
                            self.wares.remove(&id);
                            self.release_inbound(target, material);
                            self.works.wake.material(material);
                        } else {
                            let load = self.wares.get_mut(&id).unwrap();
                            self.requests.push_back(id);
                            load.location = Location::Reserved;
                            load.last_progress = self.tick;
                        }
                        self.counts.deposited += 1;
                    }
                    self.release(w);
                    return false;
                }
                if let Some(id) = w.pickup {
                    self.take(w, id);
                } else if let Some(id) = w.cargo {
                    if self.wares[&id].target != w.home && self.put(net, w.home, id) {
                        w.cargo = None;
                    }
                }
                self.walk(net, w, Direction::NorthWest, true);
            }
            Duty::Recruit(r) => {
                self.release(w);
                let road = net.road(r).unwrap();
                let destination = w.goal.unwrap_or(road.from);
                // CS_H_STOCKMAN checks Dest, the requested end. Only a
                // completed approach on a road can settle at the other end.
                if let Some(f) = net.flag_at(w.node).filter(|&f| {
                    f == destination
                        || (road.other(f).is_some() && w.walk.is_some_and(|(_, end)| end == f))
                }) {
                    w.duty = Duty::Serve(r);
                    w.walk = None;
                    w.goal = None;
                    w.last_progress = self.tick;
                    if w.job == Job::Helper {
                        self.load.busy(r, 0);
                        self.works.wake.cheaper_route();
                    }
                    if road.kind == Kind::Water {
                        net.service_changed();
                    }
                    debug_assert_eq!(net.flag(f).unwrap().position, w.node);
                } else {
                    self.travel_to(net, w, destination);
                }
            }
            Duty::Serve(r) => self.service(net, w, r),
            Duty::Displaced => {
                self.release(w);
                // A split or quick reconstruction may let the original
                // carrier resume the job with its existing load.
                if let Some(f) = net.flag_at(w.node) {
                    if let Some(id) = w.cargo {
                        if self.wares[&id].to_building && self.wares[&id].target == f {
                            w.entering = Some(f);
                            self.walk(net, w, Direction::NorthWest, true);
                            return true;
                        }
                        if self.put(net, f, id) {
                            w.cargo = None;
                        }
                    }
                    w.duty = Duty::Returning;
                    w.walk = None;
                    w.goal = None;
                } else if let Some(r) = net.road_at(w.node).filter(|r| match w.job {
                    Job::Helper => {
                        self.needed.contains(r) && net.road(*r).unwrap().kind == Kind::Land
                    }
                    Job::Donkey => net.upgraded(*r) && !self.donkeys.contains_key(r),
                    _ => false,
                }) {
                    if w.job == Job::Donkey {
                        self.donkeys.insert(r, w.id);
                    } else {
                        self.needed.remove(&r);
                        self.staff.insert(r, Some(w.id));
                        self.load.busy(r, 0);
                        self.works.wake.cheaper_route();
                    }
                    w.duty = Duty::Serve(r);
                    w.walk = None;
                    let road = net.road(r).unwrap();
                    if w.cargo.is_some() && w.goal.and_then(|f| road.other(f)).is_none() {
                        let i = net.offset(r, w.node).unwrap();
                        w.goal = Some(if road.steps[i - 1] == w.facing {
                            road.to
                        } else {
                            road.from
                        });
                    }
                } else if w.cargo.is_some() && !self.tick.is_multiple_of(240) {
                    // Hold an interrupted load through the current orders
                    // period. Never wait indefinitely for a missing road.
                    w.waiting = Some(Wait::RemovedRoad);
                } else {
                    w.duty = Duty::Returning;
                    w.goal = None;
                    return self.walk_home(net, w);
                }
            }
            Duty::Returning | Duty::EvacuatingPorter => return self.walk_home(net, w),
            Duty::RecoverBoat { rowing: true } => {
                if let Some(dir) = w.path.pop_front() {
                    self.walk(net, w, dir, false);
                } else {
                    w.duty = Duty::RecoverBoat { rowing: false };
                    return self.walk_home(net, w);
                }
            }
            Duty::RecoverBoat { rowing: false } => return self.walk_home(net, w),
            Duty::Homeless(timer) => {
                let survives = self.seek_shelter(net, w, timer, rng);
                #[cfg(test)]
                if !survives && Job::RANKS.contains(&w.job) {
                    campaign::evaluation::event(
                        self.depot.owner,
                        self.tick,
                        "soldier_unsheltered",
                        w.node,
                        w.job as usize - Job::Private as usize,
                    );
                }
                return survives;
            }
        }
        true
    }

    pub(super) fn travel_to(&mut self, net: &mut Network, w: &mut Worker, destination: FlagId) {
        #[cfg(test)]
        let _role = crate::profile::role(w.job);
        if let Some(f) = net.flag_at(w.node) {
            // Enlist and the first physical step occur on separate idle passes.
            if w.walk
                .is_none_or(|(id, end)| end == f || net.road(id).is_none())
            {
                w.walk = net
                    .route(f, destination, Mode::Walk)
                    .ok()
                    .and_then(|s| s.route)
                    .and_then(|p| Some((*p.roads.first()?, *p.flags.get(1)?)));
                if let Some((id, _)) = w.walk {
                    net.count_use(id, &self.load);
                } else {
                    w.waiting = Some(Wait::Disconnected);
                }
                return;
            }
        } else if w.walk.is_none_or(|(r, _)| net.offset(r, w.node).is_none()) {
            // A split may retire the road underneath a walking recruit.
            // Choose the reachable end of the new physical segment.
            w.walk = net.road_at(w.node).and_then(|r| {
                let road = net.road(r)?;
                if road.kind != Kind::Land {
                    return None;
                }
                let i = net.offset(r, w.node)?;
                [(road.from, i), (road.to, road.steps.len() - i)]
                    .into_iter()
                    .filter_map(|(f, n)| {
                        Some((
                            n + net.route(f, destination, Mode::Walk).ok()?.route?.cost as usize,
                            f,
                        ))
                    })
                    .min()
                    .map(|(_, f)| (r, f))
            });
        }
        if let Some((id, end)) = w.walk {
            let road = net.road(id).unwrap();
            let pos = net.offset(id, w.node).unwrap();
            let dir = if end == road.to {
                road.steps[pos]
            } else {
                road.steps[pos - 1].opposite()
            };
            self.walk(net, w, dir, false);
        } else {
            w.waiting = Some(Wait::Disconnected);
        }
    }

    // Gold Best uses ware class first, then the oldest equal-priority
    // entry. Slot reuse cannot change a queue tie.
    fn eligible(&self, f: FlagId, r: RoadId) -> Option<WareId> {
        self.slots
            .get(&f)?
            .iter()
            .flatten()
            .copied()
            .filter(|id| {
                let b = &self.wares[id];
                b.next == Some(r) && b.claimed_by.is_none()
            })
            .min_by_key(|id| {
                let b = &self.wares[id];
                (self.transport_rank(b.material), b.queued)
            })
    }

    fn select(&self, road: &Segment, r: RoadId, pos: usize) -> Option<(FlagId, WareId)> {
        let mut ends = [road.from, road.to];
        if pos * 100 / road.steps.len() >= 30 {
            ends.reverse();
        }
        for f in ends {
            if let Some(id) = self.eligible(f, r) {
                return Some((f, id));
            }
        }
        None
    }

    fn service(&mut self, net: &mut Network, w: &mut Worker, r: RoadId) {
        // An empty carrier without a claim only examines its road on
        // its original service phase. Preserve every loaded/claimed pass.
        if w.cargo.is_none() && w.pickup.is_none() && !(self.tick + w.id.0).is_multiple_of(3) {
            return;
        }
        let road = net.road(r).unwrap();
        let len = road.steps.len();
        // Empty carriers rest in the middle. Confirm the actual node on
        // the current segment, including after any split or reconstruction.
        let pos = if road.nodes[len / 2] == w.node {
            len / 2
        } else {
            net.offset(r, w.node).unwrap()
        };
        let target;
        if let Some(id) = w.cargo {
            let f = w.goal.unwrap();
            target = if f == road.from { 0 } else { len };
            let inside = self.wares[&id].to_building && self.wares[&id].target == f;
            if inside && pos == target {
                w.entering = Some(f);
                w.goal = None;
                self.walk(net, w, Direction::NorthWest, true);
                return;
            }
            if !inside && self.full(f) && target.abs_diff(pos) <= 1 {
                // RunCarrier probes one step out, then rechecks at the
                // flag. Only the return load on this road can free a slot.
                let Some(back) = self.eligible(f, r) else {
                    self.counts.blocked += 1;
                    w.waiting = Some(Wait::FullFlag);
                    return;
                };
                if pos == target {
                    self.wares.get_mut(&back).unwrap().claimed_by = Some(w.id);
                    self.take(w, back);
                    assert!(self.put(net, f, id));
                    w.goal = road.other(f);
                    w.last_progress = self.tick;
                    self.counts.exchanges += 1;
                    return;
                }
            }
            if pos == target {
                if self.put(net, f, id) {
                    w.cargo = None;
                    w.goal = None;
                    w.last_progress = self.tick;
                }
                return;
            }
        } else if let Some(id) = w.pickup {
            let flag = w.goal.unwrap();
            target = if flag == road.from { 0 } else { len };
            if pos == target {
                self.take(w, id);
                w.goal = road.other(flag);
                net.count_use(r, &self.load);
                w.last_progress = self.tick;
                return;
            }
        } else {
            let usage = self.load.usage(r);
            if let Some((f, id)) = self.select(road, r, pos) {
                self.load.busy(r, usage.saturating_add(1));
                self.wares.get_mut(&id).unwrap().claimed_by = Some(w.id);
                w.pickup = Some(id);
                w.goal = Some(f);
                // RunCarrier claims now and starts approaching on next idle.
                return;
            } else {
                if usage > 0 {
                    self.load.busy(r, usage.saturating_sub(10));
                    self.works.wake.cheaper_route();
                }
                target = len / 2;
            }
        }
        if pos != target {
            let dir = if pos < target {
                road.steps[pos]
            } else {
                road.steps[pos - 1].opposite()
            };
            self.walk(net, w, dir, false);
        }
    }
}
