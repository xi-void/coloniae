//! A field defender leaves the roster, but keeps a place at the source.
//! A gate fighter stays on the roster and cannot answer another alarm.
use super::*;

const FIELD_RANGE: usize = 42;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FieldDefense {
    // Target -> original post. Losing that post severs the link permanently,
    // even if the soldier's side later retakes the same site.
    pub(super) sources: BTreeMap<Node, Node>,
    pub(super) returning: Vec<Reinforcement>,
    // At most one lead can be overtaken. The new lead is already at
    // the flag and cannot be displaced in turn. Optional v19 tail.
    #[serde(skip)]
    pub(crate) displaced: BTreeSet<Node>,
}

impl Journey {
    // The final step of a return is always from the southeast flag.
    // The route may already have consumed that step while interpolating.
    fn returning_to(&self, w: &World, destination: Node) -> bool {
        if self.route.is_empty() {
            return self.at == destination && self.facing == Direction::NorthWest;
        }
        let mut steps = self.route.iter().rev();
        self.route.len() <= FIELD_RANGE + 1
            && steps.next() == Some(&destination)
            && steps.next().copied().unwrap_or(self.at)
                == w.neighbour(destination, Direction::SouthEast)
    }

    pub(super) fn recover_soldier(&self, net: &Network, army: &mut Logistics, rank: u8) {
        let w = army.recover_field(net, self.at, Job::RANKS[rank as usize], self.facing);
        if self.wait > 0 {
            w.motion = Some(self.military_motion(net.base.world));
        }
    }
}

impl FieldDefense {
    pub(super) fn detach(&mut self, net: &Network, army: &mut Logistics, at: Node) {
        self.sources.retain(|_, source| *source != at);
        self.returning.retain(|r| {
            if r.destination != at || r.side != army.depot.owner {
                return true;
            }
            r.trip.recover_soldier(net, army, r.rank);
            false
        });
    }
}

impl Posts {
    pub(super) fn march_defenders(&mut self, net: &Network, army: &mut Logistics) {
        self.field.returning.retain_mut(|r| {
            if r.side != army.depot.owner || !r.trip.walk(net.base.world, REINFORCEMENT_TICKS) {
                return true;
            }
            let at = r.destination;
            let job = Job::RANKS[usize::from(r.rank)];
            if army.has_headquarters() && army.depot.position == at {
                army.depot.stock.workers[job as usize] += 1;
            } else if let Some(post) = army
                .building_at(at)
                .filter(|b| b.stage == Stage::Ready && b.kind.garrison() > 0)
            {
                if post.assigned.is_none() {
                    // The last resident may have fallen during our return.
                    let f = post.flag;
                    let id = army
                        .new_worker(
                            army.depot.flag,
                            at,
                            job,
                            Direction::NorthWest,
                            Duty::Workplace(f, Task::Inside),
                        )
                        .id;
                    let b = army.works.buildings.get_mut(&f).unwrap();
                    b.assigned = Some(id);
                    b.manned = true;
                    b.home = true;
                    b.blocked = None;
                    b.fully_trained = job == Job::General
                        && self
                            .ranks
                            .get(&at)
                            .is_none_or(|v| v.iter().all(|&rank| rank == 4));
                    army.works.vacant.remove(&f);
                    army.works.index(f);
                } else {
                    self.ranks.entry(at).or_default().push(r.rank);
                }
            } else {
                army.recover_field(net, at, job, r.trip.facing);
            }
            false
        });
    }
}

impl Campaign {
    pub(crate) fn field_defense_record(&self) -> Option<&FieldDefense> {
        let field = &self.posts().field;
        // A pre-v19 reader also rejects a declined or detached rival alarm.
        // Never label a snapshot it cannot resume as an older version.
        (!field.sources.is_empty()
            || !field.returning.is_empty()
            || !field.displaced.is_empty()
            || self
                .armies()
                .iter()
                .any(|b| b.defender != 0 && self.alarms.0.contains_key(&b.target)))
        .then_some(field)
    }

    pub(crate) fn restore_field_defense(&mut self, field: FieldDefense) {
        self.military.posts.field = field;
    }

    pub(super) fn validate_defense(&self, w: &World, home: &Logistics) -> Result<(), &'static str> {
        let field = &self.posts().field;
        for &target in &field.displaced {
            let mut column = self.armies().iter().filter(|b| b.target == target);
            let (Some(first), Some(second)) = (column.next(), column.next()) else {
                return Err("missing displaced attacker");
            };
            if !first.march.route.is_empty()
                || first.position() != w.neighbour(target, Direction::SouthEast)
                || first.attacker != second.attacker
                || first.defender != second.defender
                || !self.has_target(home, first.defender, target)
            {
                return Err("invalid displaced attacker");
            }
        }
        for (&target, response) in &self.alarms.0 {
            if response.is_some() {
                let mut column = self.armies().iter().filter(|b| b.target == target);
                let lead = column.next().ok_or("orphaned field defender")?;
                if !self.has_target(home, lead.defender, target)
                    || column.any(|b| b.defender != lead.defender || b.attacker != lead.attacker)
                {
                    return Err("invalid field defender owner");
                }
            }
        }
        let mut sources = BTreeSet::new();
        for (&target, &source) in &field.sources {
            let Some(b) = self.armies().iter().find(|b| b.target == target) else {
                return Err("orphaned field defender");
            };
            if !matches!(self.alarms.0.get(&target), Some(Some(_)))
                || !self.has_target(home, b.defender, source)
                || !matches!(distance(w, source, target), 0 | 2..=11)
            {
                return Err("invalid field defender source");
            }
            sources.insert((b.defender, source));
        }
        for r in &field.returning {
            if usize::from(r.side) >= self.spec.players()
                || !self.has_target(home, r.side, r.destination)
                || r.rank >= 5
                || r.trip.wait >= REINFORCEMENT_TICKS
                || !r.trip.valid(w)
                || !r.trip.returning_to(w, r.destination)
            {
                return Err("invalid returning field defender");
            }
            sources.insert((r.side, r.destination));
        }
        for (side, at) in sources {
            let army = if side == 0 {
                home
            } else {
                &self.rivals[usize::from(side) - 1].economy
            };
            if let Some(post) = army.building_at(at) {
                if self.posts().committed(side, at) > usize::from(post.kind.garrison()) {
                    return Err("overbooked field defender source");
                }
            }
        }
        Ok(())
    }

    pub(super) fn respond(
        &mut self,
        net: &mut Network,
        home: &mut Logistics,
        b: &Battle,
        rng: &mut GameplayRng,
    ) -> Option<(u8, Journey)> {
        let posts = &mut self.military.posts;
        let mut dispatch = |view: &Network, army: &mut Logistics| {
            let w = view.base.world;
            let strong = army.management().prefer_strong();
            let pct = army.management().military(2);
            // ARMY::Advance asks the target first, then walks rings 2..=11
            // from the northwest corner in map direction order.
            let nearby = fields::nearby(w, b.target, 11)
                .skip(6)
                .filter(|&n| view.queries().owner(n) == Some(b.defender));
            for n in std::iter::once(b.target).chain(nearby) {
                let gate_rank = self.combat.gate_defender(n);
                let hq = army.has_headquarters() && n == army.depot.position;
                let inside = if hq {
                    // Only free HQ stock, never the held doorway reserve.
                    std::array::from_fn(|i| {
                        usize::from(army.depot.stock.workers[Job::RANKS[i] as usize])
                            .saturating_sub(usize::from(gate_rank == Some(i as u8)))
                    })
                } else {
                    let Some(post) = army.building_at(n).filter(|p| {
                        p.kind.garrison() > 0 && p.stage == Stage::Ready && p.staffed()
                    }) else {
                        continue;
                    };
                    let ranks = posts.inside(army, post, gate_rank);
                    if ranks.iter().sum::<usize>() < 2 {
                        continue;
                    }
                    ranks
                };
                // RANDOM::Chance(100) is inclusive. Even the minimum setting
                // accepts an exact zero. The mandatory door fight never rolls.
                if rng.draw() % 101 > u16::from(pct) {
                    continue;
                }
                let Some(rank) = Posts::preferred(&inside, strong) else {
                    continue;
                };
                let gate = w.neighbour(n, Direction::SouthEast);
                let Some(mut route) = path(view, gate, b.position(), FIELD_RANGE, false) else {
                    continue;
                };
                if hq {
                    army.depot.stock.workers[Job::RANKS[rank as usize] as usize] -= 1;
                } else {
                    posts.take(army, n, rank);
                }
                posts.field.sources.insert(b.target, n);
                route.push_front(gate);
                return Some((rank, Journey::new(n, route)));
            }
            None
        };
        if b.defender == 0 {
            dispatch(net, home)
        } else {
            self.rivals[usize::from(b.defender) - 1].on_map(net, |v, l, _| dispatch(v, l))
        }
    }

    pub(super) fn return_interceptor(
        &mut self,
        net: &mut Network,
        home: &mut Logistics,
        b: &Battle,
    ) {
        let Some(Some((rank, trip))) = self.alarms.0.remove(&b.target) else {
            return;
        };
        let field = &mut self.military.posts.field;
        let source = field.sources.remove(&b.target);
        let mut recall = |view: &Network, army: &mut Logistics| {
            if let Some(destination) = source {
                let gate = view.base.world.neighbour(destination, Direction::SouthEast);
                if let Some(mut route) = path(view, trip.at, gate, FIELD_RANGE, false) {
                    route.push_back(destination);
                    field.returning.push(Reinforcement {
                        side: b.defender,
                        destination,
                        rank,
                        trip: Journey { route, ..trip },
                    });
                    return;
                }
            }
            // Lost post, blocked return, or a pre-v19 alarm without a source.
            trip.recover_soldier(view, army, rank);
        };
        if b.defender == 0 {
            recall(net, home)
        } else {
            self.rivals[usize::from(b.defender) - 1].on_map(net, |v, l, _| recall(v, l))
        }
    }
}
