//! One active pair per target. Both types of defender use the same timed
//! exchange. Only the simulation advances the phase and rolls the result.
use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Combat {
    pub(in crate::logistics::campaign) builders: BTreeMap<Node, u8>,
    duels: BTreeMap<Node, Duel>,
    // At most one approach per non-door vertex. Count consecutive
    // blocked checks there, never elapsed host frames.
    blocked: BTreeMap<(Node, Node), u8>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Pose {
    Emerge,
    Ready,
    Strike,
    Parry,
    Miss(bool),
    Hit,
    Fall,
    Return,
    Enter,
}
impl Pose {
    fn duration(self) -> u8 {
        match self {
            Self::Emerge | Self::Return | Self::Enter => REINFORCEMENT_TICKS,
            Self::Fall => 12,
            _ => 8,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Duel {
    rank: u8,
    pose: Pose,
    elapsed: u8,
    field: bool,
}
impl Duel {
    fn start(rank: u8, pose: Pose, field: bool) -> Self {
        Self {
            rank,
            pose,
            field,
            elapsed: 0,
        }
    }
    fn begin(&mut self, pose: Pose) {
        self.pose = pose;
        self.elapsed = 0;
    }
}

pub(super) fn roll(rng: &mut GameplayRng, a: u8, b: u8) -> Pose {
    if rng.draw() % 131 >= 70 + 10 * u16::from(a) {
        Pose::Miss(rng.draw() & 1 != 0)
    } else if rng.draw() % 161 < 70 + 10 * u16::from(b) {
        Pose::Parry
    } else {
        Pose::Hit
    }
}

// FIGURES::RunMapAimer retries after twenty blocked movement checks.
const RETRY: u8 = 20;

impl Combat {
    // At a gate the roster holds the defender until death or re-entry.
    // Field interceptors have already been taken out of their home post.
    pub(super) fn defender_outside(&self, at: Node) -> bool {
        self.duels
            .get(&at)
            .is_some_and(|d| !d.field && d.pose != Pose::Enter)
    }

    fn prioritize_arrivals(&self, column: &mut [Battle], called: bool) {
        if called || self.duels.contains_key(&column[0].target) {
            return;
        }
        // A shorter approach can beat an earlier dispatch to the gate.
        // Leave the relative order of all other marching soldiers intact.
        if let Some(i) = column.iter().position(|b| b.march.route.is_empty()) {
            column[..=i].rotate_right(1);
        }
    }

    fn wait_for_step(
        &mut self,
        net: &Network,
        b: &mut Battle,
        occupied: &mut BTreeMap<Node, Node>,
        previous: &BTreeMap<(Node, Node), u8>,
    ) -> bool {
        if b.march.wait != 0 {
            return false;
        }
        let Some(&next) = b.march.route.front() else {
            return false;
        };
        let Some(&other) = occupied.get(&next) else {
            occupied.insert(next, b.target);
            return false;
        };
        let at = b.position();
        // Queue for the same gate. Never leave a house by a side wall.
        if other == b.target || at == b.origin || b.march.route.len() == 1 {
            return true;
        }
        let key = (at, b.target);
        let checks = previous.get(&key).copied().unwrap_or(0) + 1;
        if checks < RETRY {
            self.blocked.insert(key, checks);
        } else {
            let gate = net.base.world.neighbour(b.target, Direction::SouthEast);
            if let Some(route) =
                field::path_avoiding(net, at, gate, 84, false, |p| occupied.contains_key(&p))
            {
                b.march.route = route;
            }
        }
        true
    }
}

impl Campaign {
    pub(super) fn validate_encounters(&self) -> Result<(), &'static str> {
        if self.combat.blocked.iter().any(|(&(at, target), &wait)| {
            !(1..RETRY).contains(&wait)
                || !self
                    .armies()
                    .iter()
                    .any(|b| b.target == target && b.position() == at && b.march.wait == 0)
        }) {
            return Err("invalid blocked approach");
        }
        for (n, d) in &self.combat.duels {
            let b = self
                .armies()
                .iter()
                .find(|b| b.target == *n)
                .ok_or("orphaned duel")?;
            if d.rank >= 5
                || d.elapsed >= d.pose.duration()
                || d.pose == Pose::Strike
                || (d.field
                    && (matches!(d.pose, Pose::Emerge | Pose::Enter | Pose::Return)
                        || !matches!(self.alarms.0.get(n),Some(Some((rank,trip))) if *rank==d.rank && trip.at==b.position())))
                || (d.pose != Pose::Enter && b.defense_hp == 0)
            {
                return Err("invalid combat phase");
            }
        }
        Ok(())
    }

    pub(super) fn interception(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        b: &mut Battle,
        rng: &mut GameplayRng,
    ) -> bool {
        let w = net.base.world;
        if b.defender != 0
            || distance(w, b.position(), w.neighbour(b.target, Direction::SouthEast)) >= 10
        {
            return false;
        }
        if !self.alarms.0.contains_key(&b.target) {
            let response = self.respond(net, l, b, rng);
            self.alarms.0.insert(b.target, response);
        }
        let Some(Some((rank, trip))) = self.alarms.0.get_mut(&b.target) else {
            return false;
        };
        if trip.walk(w, REINFORCEMENT_TICKS) {
            b.defense_hp = *rank + 3;
            b.next_attack = true;
            self.combat
                .duels
                .insert(b.target, Duel::start(*rank, Pose::Ready, true));
        }
        true
    }

    fn finish_loss(&mut self, net: &Network, l: &mut Logistics, b: &Battle, d: Duel) {
        self.military.fallen[b.attacker as usize] += 1;
        self.credit_win(l, b.defender);
        if d.field {
            if let Some(Some((rank, trip))) = self.alarms.0.remove(&b.target) {
                l.recover_field(net, trip.at, Job::RANKS[rank as usize], trip.facing);
            }
        }
    }

    // True keeps this order in the column. A fatal hit is committed once,
    // after its fall sequence, even across a save/load boundary.
    fn exchange(
        &mut self,
        net: &mut Network,
        l: &mut Logistics,
        b: &mut Battle,
        mut d: Duel,
        rng: &mut GameplayRng,
    ) -> bool {
        d.elapsed += 1;
        if d.elapsed == d.pose.duration() {
            match d.pose {
                Pose::Emerge => d.begin(Pose::Ready),
                Pose::Enter => {
                    if self.defender(l, b.defender, b.target).is_some() {
                        return true;
                    }
                    if self.domain.captured.get(&b.target) == Some(&b.attacker) {
                        self.military
                            .posts
                            .ranks
                            .entry(b.target)
                            .or_default()
                            .push(b.rank);
                    } else {
                        self.conquer(net, l, b);
                    }
                    return false;
                }
                Pose::Return => {
                    self.finish_loss(net, l, b, d);
                    return false;
                }
                Pose::Fall => {
                    // Both fighters share the encounter node. A gate flag
                    // occupies the object slot even after a fatal exchange.
                    l.leave_bones(net, b.position());
                    if !b.next_attack {
                        if d.field {
                            self.finish_loss(net, l, b, d);
                            return false;
                        }
                        d.begin(Pose::Return);
                    } else {
                        if d.field {
                            self.military.fallen[b.defender as usize] += 1;
                            self.alarms.0.insert(b.target, None);
                        } else if let Some(rank) = self.defender(l, b.defender, b.target) {
                            self.casualty(l, b.defender, b.target, rank);
                        }
                        self.credit_win(l, b.attacker);
                        b.defense_hp = 0;
                        return true;
                    }
                }
                Pose::Ready | Pose::Hit | Pose::Miss(_) | Pose::Parry => {
                    if d.pose == Pose::Hit {
                        let hp = if b.next_attack {
                            &mut b.defense_hp
                        } else {
                            &mut b.attack_hp
                        };
                        if *hp == 1 {
                            d.begin(Pose::Fall);
                            self.combat.duels.insert(b.target, d);
                            return true;
                        }
                        *hp -= 1;
                    }
                    if d.pose != Pose::Ready {
                        b.next_attack = !b.next_attack;
                    }
                    let (a, r) = if b.next_attack {
                        (b.rank, d.rank)
                    } else {
                        (d.rank, b.rank)
                    };
                    d.begin(roll(rng, a, r));
                }
                Pose::Strike => unreachable!(),
            }
        }
        self.combat.duels.insert(b.target, d);
        true
    }

    pub(super) fn engagements(
        &mut self,
        net: &mut Network,
        l: &mut Logistics,
        rng: &mut GameplayRng,
    ) {
        let w = net.base.world;
        let mut engaged = BTreeSet::new();
        let mut occupied: BTreeMap<_, _> = self
            .armies()
            .iter()
            .map(|b| (b.position(), b.target))
            .collect();
        let previous = std::mem::take(&mut self.combat.blocked);
        let mut orders = std::mem::take(&mut self.military.battles);
        for column in orders.chunk_by_mut(|a, b| a.target == b.target) {
            let called = self
                .alarms
                .0
                .get(&column[0].target)
                .is_some_and(Option::is_some);
            self.combat.prioritize_arrivals(column, called);
        }
        for mut b in orders {
            let first = engaged.insert(b.target);
            let ours = self.domain.captured.get(&b.target) == Some(&b.attacker);
            let owner = if ours { b.attacker } else { b.defender };
            if self.defeated & (1 << owner) != 0 || !self.has_target(l, owner, b.target) {
                self.combat.duels.remove(&b.target);
                self.recall(net, l, &b);
                continue;
            }
            if let Some(d) = first.then(|| self.combat.duels.remove(&b.target)).flatten() {
                if self.exchange(net, l, &mut b, d, rng) {
                    self.military.battles.push(b);
                }
                continue;
            }
            if b.march.wait == 0 && first && !ours && self.interception(net, l, &mut b, rng) {
                self.military.battles.push(b);
                continue;
            }
            if self
                .combat
                .wait_for_step(net, &mut b, &mut occupied, &previous)
            {
                self.military.battles.push(b);
                continue;
            }
            if b.march.walk(w, REINFORCEMENT_TICKS) && first {
                let rank = if ours {
                    None
                } else {
                    self.defender(l, b.defender, b.target)
                };
                if let Some(rank) = rank {
                    if b.defender == 0 {
                        self.post_building(l, b.target, crate::logistics::mail::Notice::Attacked);
                    }
                    b.defense_hp = rank + 3;
                    b.next_attack = true;
                    self.combat
                        .duels
                        .insert(b.target, Duel::start(rank, Pose::Emerge, false));
                } else {
                    if ours {
                        let army = if b.attacker == 0 {
                            &*l
                        } else {
                            &self.rivals[b.attacker as usize - 1].economy
                        };
                        if army.building_at(b.target).is_none_or(|post| {
                            self.reserves(b.target) + 1 >= usize::from(post.kind.garrison())
                        }) {
                            self.recall(net, l, &b);
                            continue;
                        }
                    }
                    self.combat
                        .duels
                        .insert(b.target, Duel::start(0, Pose::Enter, false));
                }
            }
            self.military.battles.push(b);
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Fighter {
    pub owner: u8,
    pub rank: u8,
    pub enemy: u8,
    pub right: bool,
    pub pose: Pose,
    pub frame: u8,
}

impl Campaign {
    /// Deliver separate actors for travel, waiting, and paired script playback.
    pub(crate) fn military_scene(
        &self,
        w: &World,
        mut walk: impl FnMut(Node, u8, Job, Motion),
        mut pose: impl FnMut(Node, Fighter),
    ) {
        let mut engaged = BTreeSet::new();
        for b in self.armies() {
            let at = b.position();
            let first = engaged.insert(b.target);
            let d = first.then(|| self.combat.duels.get(&b.target)).flatten();
            let mut travel = |n, side, rank, dir: Direction, wait: u8| {
                walk(
                    n,
                    side,
                    Job::RANKS[rank as usize],
                    Motion {
                        from: w.neighbour(n, dir.opposite()),
                        direction: dir,
                        remaining: wait.saturating_mul(16),
                        speed: if wait > 0 { 16 } else { 0 },
                    },
                );
            };
            let Some(d) = d else {
                if at != b.origin || self.alarms.0.get(&b.target).is_some_and(Option::is_some) {
                    travel(at, b.attacker, b.rank, b.facing(), b.march.wait);
                }
                if let Some(Some((rank, t))) = first.then(|| self.alarms.0.get(&b.target)).flatten()
                {
                    travel(t.at, b.defender, *rank, t.facing, t.wait);
                }
                continue;
            };
            match d.pose {
                Pose::Emerge => {
                    travel(at, b.attacker, b.rank, b.facing(), 0);
                    travel(at, b.defender, d.rank, Direction::SouthEast, 15 - d.elapsed);
                }
                Pose::Enter => travel(
                    b.target,
                    b.attacker,
                    b.rank,
                    Direction::NorthWest,
                    15 - d.elapsed,
                ),
                Pose::Return => travel(
                    b.target,
                    b.defender,
                    d.rank,
                    Direction::NorthWest,
                    15 - d.elapsed,
                ),
                _ => {
                    for right in [false, true] {
                        let (owner, rank, enemy) = if right {
                            (b.defender, d.rank, b.rank)
                        } else {
                            (b.attacker, b.rank, d.rank)
                        };
                        let striking = right != b.next_attack;
                        let (action, frame) = match d.pose {
                            Pose::Fall if striking => (Pose::Ready, 7),
                            Pose::Ready => (Pose::Ready, d.elapsed),
                            _ if striking => (Pose::Strike, d.elapsed),
                            p => (p, d.elapsed),
                        };
                        pose(
                            at,
                            Fighter {
                                owner,
                                rank,
                                enemy,
                                right,
                                pose: action,
                                frame,
                            },
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn first_gate_arrival_and_crossing_columns_do_not_lock_each_other_out() {
    super::super::tests::synthetic(|net, _, _| {
        let start = Node { x: 18, y: 18 };
        let gate = Node { x: 22, y: 18 };
        let target = net.base.world.neighbour(gate, Direction::NorthWest);
        let route = path(net, start, gate, 84, false).unwrap();
        let blocked = route[0];
        let mut b = Battle {
            target,
            attacker: 0,
            defender: 1,
            rank: 0,
            origin: Node { x: 15, y: 18 },
            march: Journey::new(start, route),
            attack_hp: 3,
            defense_hp: 0,
            next_attack: true,
        };
        let mut arrived = b.clone();
        arrived.march = Journey::new(gate, VecDeque::new());
        let mut column = [b.clone(), arrived];
        let mut combat = Combat::default();
        combat.prioritize_arrivals(&mut column, true);
        assert_eq!(column[0].position(), start);
        combat.prioritize_arrivals(&mut column, false);
        assert_eq!(column[0].position(), gate);
        let mut occupied = BTreeMap::from([(blocked, b.origin)]);
        for _ in 0..RETRY {
            assert_eq!(b.march.route.front(), Some(&blocked));
            let previous = std::mem::take(&mut combat.blocked);
            assert!(combat.wait_for_step(net, &mut b, &mut occupied, &previous));
            assert_eq!(b.position(), start);
        }
        assert!(!b.march.route.contains(&blocked));
        assert_eq!(b.march.route.back(), Some(&gate));
        assert!(b.march.valid(net.base.world));
    });
}

#[test]
fn only_the_gate_defender_is_still_on_the_roster_while_outside() {
    let at = Node::default();
    let mut combat = Combat::default();
    assert!(!combat.defender_outside(at));
    for pose in [
        Pose::Emerge,
        Pose::Ready,
        Pose::Parry,
        Pose::Miss(false),
        Pose::Hit,
        Pose::Fall,
        Pose::Return,
        Pose::Enter,
    ] {
        combat.duels.insert(at, Duel::start(0, pose, false));
        // Enter follows removal of the defeated defender.
        assert_eq!(combat.defender_outside(at), pose != Pose::Enter);
    }
    combat.duels.insert(at, Duel::start(4, Pose::Ready, true));
    assert!(!combat.defender_outside(at));
}

#[test]
fn falls_share_the_terrain_object_slot_and_never_replace_a_flag() {
    super::super::tests::synthetic(|net, l, c| {
        let target = l.depot.position;
        let gate = net.base.world.neighbour(target, Direction::SouthEast);
        let east = net.base.world.neighbour(gate, Direction::East);
        let west = net.base.world.neighbour(gate, Direction::West);
        let mut rng = GameplayRng::new(43);
        for at in [gate, east, west] {
            let mut b = Battle {
                target,
                attacker: 1,
                defender: 0,
                rank: 0,
                origin: c.rivals[0].economy.depot.position,
                march: Journey::new(at, VecDeque::new()),
                attack_hp: 3,
                defense_hp: 0,
                next_attack: true,
            };
            for elapsed in 0..Pose::Fall.duration() {
                assert!(!crate::world::bones(net.queries().object(at)));
                c.exchange(
                    net,
                    l,
                    &mut b,
                    Duel {
                        rank: 0,
                        pose: Pose::Fall,
                        elapsed,
                        field: true,
                    },
                    &mut rng,
                );
            }
            assert_eq!(crate::world::bones(net.queries().object(at)), at != gate);
        }
        assert_eq!(c.military.fallen[0], 3);
        assert_eq!(net.flag_at(gate), Some(l.depot.flag));
        let building = net.queries().object(target);
        l.leave_bones(net, target);
        assert_eq!(net.queries().object(target), building);
        for visit in 1..=16 {
            l.tick = Logistics::next_visit(east, l.tick);
            l.decay(net);
            let word = net.queries().object(east);
            assert_eq!(
                word & 127,
                match visit {
                    1..=7 => 47,
                    8..=15 => 48,
                    _ => 0,
                }
            );
            if visit < 16 {
                l.leave_bones(net, east);
                assert_eq!(net.queries().object(east), word);
            }
        }
        assert_eq!(net.queries().object(east), 0);
    });
}

#[cfg(test)]
mod frames;
