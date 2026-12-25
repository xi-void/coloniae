use super::*;
#[derive(Default, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub(super) struct Domain {
    pub seen: BTreeSet<Node>,
    pub signs: BTreeMap<Node, u8>,
    pub origins: BTreeMap<Node, (u8, u8)>,
    pub captured: BTreeMap<Node, u8>,
    visible_posts: BTreeSet<Node>,
    pub changed: bool,
    revealed: usize,
    // These are derived on load. Memory of an explored cell outlives the
    // observer who revealed it, but live units should not remain visible.
    #[serde(skip)]
    observers: BTreeSet<(Node, usize)>,
    #[serde(skip)]
    live: BTreeMap<Node, usize>,
}
impl Domain {
    pub fn valid(&self, w: &World, count: usize) -> bool {
        let inside = |&n: &Node| n == w.wrap(n);
        self.seen.iter().chain(&self.visible_posts).all(inside)
            && self
                .origins
                .iter()
                .all(|(n, &(s, r))| inside(n) && (s as usize) < count && (1..=12).contains(&r))
            && self
                .captured
                .iter()
                .all(|(n, &s)| inside(n) && (s as usize) < count)
            && self.signs.iter().all(|(n, &k)| inside(n) && k <= 5)
    }
}
pub(super) fn distance(w: &World, a: Node, b: Node) -> i32 {
    let mut best = i32::MAX;
    for dx in [-w.width(), 0, w.width()] {
        for dy in [-w.height(), 0, w.height()] {
            let r = b.y + dy - a.y;
            let q = b.x + dx - a.x - (b.y + dy).div_euclid(2) + a.y.div_euclid(2);
            best = best.min(r.abs().max(q.abs()).max((q + r).abs()));
        }
    }
    best
}
impl Campaign {
    /// A captured post can still have a record in its former economy.
    pub(crate) fn lost_post(&self, n: Node) -> bool {
        self.domain
            .captured
            .get(&n)
            .is_some_and(|&owner| owner != 0)
    }

    pub fn visible(&self, n: Node) -> bool {
        self.open_world() || (self.seen(n) && self.domain.live.contains_key(&n))
    }

    pub(super) fn refresh_visibility(&mut self, w: &World, home: &Logistics) {
        let posts = self
            .domain
            .origins
            .iter()
            .filter_map(|(&n, &(owner, radius))| {
                (owner == 0).then_some((n, usize::from(radius) + 2))
            });
        let lookouts = home
            .buildings()
            .filter(|b| b.kind == BuildingKind::Lookout && b.stage == Stage::Ready && b.staffed())
            .map(|b| (b.position, usize::from(b.kind.sight())));
        let scouts = home
            .expeditions()
            .filter(|e| e.job == Job::Scout)
            .map(|e| (e.at, 4));
        let ships = self.ships().iter().map(|s| (s.position(), 3));
        let observers: BTreeSet<_> = posts.chain(lookouts).chain(scouts).chain(ships).collect();
        if self.domain.observers == observers {
            return;
        }
        // Update only changed disks. Two scouts can observe the same cell,
        // and a tower may stay in place after both have moved away.
        let disk = |at, radius| std::iter::once(at).chain(fields::nearby(w, at, radius));
        for &(at, radius) in self.domain.observers.difference(&observers) {
            for n in disk(at, radius) {
                let count = self.domain.live.get_mut(&n).expect("registered observer");
                *count -= 1;
                if *count == 0 {
                    self.domain.live.remove(&n);
                }
            }
        }
        for &(at, radius) in observers.difference(&self.domain.observers) {
            for n in disk(at, radius) {
                *self.domain.live.entry(n).or_default() += 1;
            }
        }
        self.domain.observers = observers;
    }

    // Buildings and roads have separate settlement indexes, but a burn
    // site still occupies the ground for the player who won the land.
    pub(super) fn share_fire(
        &mut self,
        net: &mut Network,
        home: &mut Logistics,
        at: Node,
        source: u8,
    ) {
        use crate::world::Remains;
        let top = if source == 0 {
            &net.state
        } else {
            &self
                .rivals
                .iter()
                .find(|r| r.economy.depot.owner == source)
                .unwrap()
                .topology
        };
        let Some(fire @ Remains::Fire { .. }) =
            top.objects.get(&at).copied().and_then(Remains::read)
        else {
            return;
        };
        let mirror = |view: &mut Network, l: &mut Logistics| {
            // Never replace a live object in a legacy overlapping economy.
            if l.depot.owner != source && !view.state.has_road(at) && view.flag_at(at).is_none() {
                l.place_fire(view, at, fire);
            }
        };
        mirror(net, home);
        for r in &mut self.rivals {
            r.on_map(net, |view, l, _| mirror(view, l));
        }
    }

    // Capture keeps the post. Only exposed buildings on lost land or
    // the new border use the removal path. Preserve protected cargo.
    fn lost_buildings(
        &mut self,
        net: &mut Network,
        home: &mut Logistics,
        exposed: Vec<(u8, Node, FlagId)>,
    ) {
        for (player, at, gate) in exposed {
            let foreign = |view: &Network, n| {
                view.queries().owner(n) != Some(player) || view.queries().border(n)
            };
            if !foreign(net, at) {
                continue;
            }
            let remove = |view: &mut Network, l: &mut Logistics| {
                if !l.demolish(view, player, at) {
                    return false;
                }
                if let Some(j) = view.flag(gate) {
                    if foreign(view, j.position) && !l.protects(gate) {
                        let _ = l.edit(view, player, Edit::RemoveFlag(gate));
                    }
                }
                true
            };
            if player == 0 {
                if !remove(net, home) {
                    continue;
                }
                self.release_site(net, home, at, gate);
            } else {
                let rival = self
                    .rivals
                    .iter_mut()
                    .find(|r| r.economy.depot.owner == player)
                    .unwrap();
                rival.on_map(net, |view, l, _| {
                    if remove(view, l) {
                        self.military.posts.withdraw_post(view, l, at);
                    }
                });
            }
            self.share_fire(net, home, at, player);
        }
    }

    pub(super) fn borders(&mut self, net: &mut Network, home: &mut Logistics) {
        let w = net.base.world;
        let mut origins = BTreeMap::new();
        let mut change = std::mem::take(&mut self.domain.changed);
        for l in std::iter::once(&*home).chain(self.rivals.iter().map(|r| &r.economy)) {
            let p = l.depot.owner;
            if self.defeated & (1 << p) != 0 {
                continue;
            }
            origins.insert(l.depot.position, (p, 10));
            for b in l.buildings().filter(|b| {
                b.stage == Stage::Ready
                    && b.kind.radius() != 0
                    && (b.staffed() || b.kind == BuildingKind::Harbor)
            }) {
                origins.insert(
                    b.position,
                    (
                        *self.domain.captured.get(&b.position).unwrap_or(&p),
                        b.kind.radius(),
                    ),
                );
            }
        }
        for &n in &self.maritime.colonies {
            origins.insert(n, (0, 5));
        }
        for (&n, &p) in &self.domain.captured {
            if let Some(&(_, r)) = self.domain.origins.get(&n) {
                origins.insert(n, (p, r));
            }
        }
        let hq = home.depot.position;
        if self.domain.visible_posts.insert(hq) {
            self.domain.seen.insert(hq);
            self.domain.seen.extend(fields::nearby(w, hq, 12));
            change = true;
        }
        if self.domain.revealed != home.works.revealed.len() {
            self.domain.revealed = home.works.revealed.len();
            let old = self.domain.seen.len();
            self.domain.seen.extend(&home.works.revealed);
            change |= old != self.domain.seen.len();
        }
        for (&n, &(p, r)) in &origins {
            if p == 0 && self.domain.visible_posts.insert(n) {
                self.domain.seen.insert(n);
                self.domain
                    .seen
                    .extend(fields::nearby(w, n, r as usize + 2));
                change = true;
            }
        }
        if origins != self.domain.origins {
            // Recompute only the finite influence disks on occupation changes.
            let mut field = BTreeMap::<Node, (u8, u8)>::new();
            for (&n, &(p, radius)) in &origins {
                let gate = w.neighbour(n, Direction::SouthEast);
                for center in [n, gate] {
                    field.insert(center, (p, 255));
                    for d in Direction::ALL {
                        field.insert(w.neighbour(center, d), (p, 255));
                    }
                }
                field.insert(n, (p, radius));
            }
            let mut round: Vec<_> = origins
                .iter()
                .map(|(&at, &(owner, strength))| (at, owner, strength))
                .collect();
            // Stronger radii win. An incumbent keeps equal strength. The
            // building and gate footprint is exempt from a foreign spread.
            round.sort_by_key(|&(_, _, r)| std::cmp::Reverse(r));
            for (at, p, radius) in round {
                let mut queue = VecDeque::from([(at, radius)]);
                let mut seen = BTreeSet::from([at]);
                while let Some((n, r)) = queue.pop_front() {
                    if r < 2 {
                        continue;
                    }
                    for d in Direction::ALL {
                        let t = n.adjacent(d);
                        if t != w.wrap(t) || !seen.insert(t) {
                            continue;
                        }
                        let next = r - 1;
                        if let Some(&(o, old)) = field.get(&t) {
                            if o != p
                                && (old > next
                                    || (old == next && net.queries().owner(t) != Some(p)))
                            {
                                continue;
                            }
                            if o == p && old >= next {
                                queue.push_back((t, next));
                                continue;
                            }
                        }
                        field.insert(t, (p, next));
                        queue.push_back((t, next));
                    }
                }
            }
            let mut dirty: BTreeSet<_> = net
                .state
                .claims
                .keys()
                .copied()
                .chain(field.keys().copied())
                .collect();
            for (&n, &(_, r)) in &self.domain.origins {
                dirty.insert(n);
                dirty.extend(fields::nearby(w, n, r as usize));
            }
            let mut land = [0u16; 7];
            for &(owner, _) in field.values() {
                land[owner as usize] = land[owner as usize].saturating_add(1)
            }
            // Attribute newly lost cells only to an actual spread by
            // that foreign post. Removing one's own outpost is silent.
            if land[0] < home.depot.land && !self.domain.origins.is_empty() {
                for (&at, &(owner, radius)) in &origins {
                    if owner == 0
                        || self
                            .domain
                            .origins
                            .get(&at)
                            .is_some_and(|old| old.0 == 0 || old.0 == owner)
                    {
                        continue;
                    }
                    if fields::nearby(w, at, usize::from(radius)).any(|p| {
                        field.get(&p).is_some_and(|v| v.0 == owner)
                            && net.queries().owner(p) == Some(0)
                    }) {
                        self.post_building(home, at, crate::logistics::mail::Notice::LostLand);
                    }
                }
            }
            home.depot.land = land[0];
            for rival in &mut self.rivals {
                rival.economy.depot.land = land[rival.economy.depot.owner as usize]
            }
            // Collect only on a lost or captured origin, before replacing
            // the old claims. Do not condemn an already contested post.
            let mut exposed = Vec::new();
            for l in std::iter::once(&*home).chain(self.rivals.iter().map(|r| &r.economy)) {
                let p = l.depot.owner;
                if !self
                    .domain
                    .origins
                    .iter()
                    .any(|(n, old)| old.0 == p && origins.get(n) != Some(old))
                {
                    continue;
                }
                for b in l.buildings() {
                    let n = b.position;
                    if !origins.contains_key(&n)
                        && !self.domain.captured.contains_key(&n)
                        && net.queries().owner(n) == Some(p)
                        && !net.queries().border(n)
                        && self.can_demolish(n)
                    {
                        exposed.push((p, n, b.flag));
                    }
                }
            }
            let claims = &mut net.state.claims;
            claims.clear();
            net.state.borders.clear();
            net.state.edges.clear();
            let owner = |n: &Node| field.get(n).map(|v| v.0);
            for &n in &dirty {
                if owner(&n) != w.owner(n) {
                    claims.insert(n, owner(&n).unwrap_or(7));
                }
                net.state.borders.insert(n, false);
            }
            for n in dirty {
                let mut edges = 0;
                if let Some(p) = owner(&n) {
                    for d in [Direction::East, Direction::SouthEast, Direction::SouthWest] {
                        let end = w.neighbour(n, d);
                        if owner(&end) == Some(p)
                            && [1, 5].iter().any(|offset| {
                                owner(&w.neighbour(n, Direction::ALL[(d as usize + offset) % 6]))
                                    != Some(p)
                            })
                        {
                            edges |= 16 << d as u8;
                            net.state.borders.insert(n, true);
                            net.state.borders.insert(end, true);
                        }
                    }
                }
                net.state.edges.insert(n, edges);
            }
            for r in &mut self.rivals {
                r.topology.edges.clone_from(&net.state.edges);
                r.topology.borders.clone_from(&net.state.borders);
                r.topology.claims.clone_from(claims);
            }
            self.domain.origins = origins;
            self.lost_buildings(net, home, exposed);
            change = true;
        }
        self.refresh_visibility(w, home);
        if change {
            for &n in self.domain.live.keys() {
                if !self.seen(n) {
                    continue;
                }
                if let Some(p) = net.queries().owner(n) {
                    self.contacts |= 1 << p
                }
            }
        }
    }
}
