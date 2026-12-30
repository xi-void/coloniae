use super::*;
#[derive(Default, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub(super) struct Domain {
    pub seen: BTreeSet<Node>,
    pub signs: BTreeMap<Node, u8>,
    pub origins: BTreeMap<Node, (u8, u8)>,
    pub captured: BTreeMap<Node, u8>,
    visible_posts: BTreeSet<Node>,
    // Serialized v8 vessel notification bit. Reveals now record contact directly.
    changed: bool,
    revealed: usize,
}
impl Domain {
    /// Record contacts where sight expands. SetOwner handles the converse,
    /// when a new claim reaches land we explored earlier.
    pub(super) fn reveal(&mut self, net: &Network, disk: impl IntoIterator<Item = Node>) -> u8 {
        let mut contacts = 0;
        for n in disk {
            if self.seen.insert(n) {
                if let Some(owner) = net.queries().owner(n) {
                    contacts |= 1 << owner;
                }
            }
        }
        contacts
    }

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
pub(super) fn direct(a: Node, b: Node) -> i32 {
    let r = b.y - a.y;
    let q = b.x - a.x - b.y.div_euclid(2) + a.y.div_euclid(2);
    r.abs().max(q.abs()).max((q + r).abs())
}
pub(super) fn distance(w: &World, a: Node, b: Node) -> i32 {
    let mut best = i32::MAX;
    for dx in [-w.width(), 0, w.width()] {
        for dy in [-w.height(), 0, w.height()] {
            best = best.min(direct(
                a,
                Node {
                    x: b.x + dx,
                    y: b.y + dy,
                },
            ));
        }
    }
    best
}
impl Campaign {
    /// Invalidate outstanding interactions on loss.
    pub(crate) fn lost_post(&self, n: Node) -> bool {
        self.domain
            .captured
            .get(&n)
            .is_some_and(|&owner| owner != 0)
    }

    pub fn visible(&self, n: Node) -> bool {
        self.seen(n)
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

    /// Rebuild sparse cross-player facts after physical edits, never on a
    /// territory-only change. Local flag and road IDs are player-scoped.
    pub(super) fn sync_occupancy(&mut self, net: &mut Network, home: &Logistics) {
        if self.rivals.is_empty() {
            return;
        }
        let mut displaced = std::mem::take(&mut net.state.foreign.displaced_stones);
        for r in &mut self.rivals {
            displaced.append(&mut r.topology.foreign.displaced_stones);
        }
        for at in displaced {
            net.state.clear_stones(at);
            for r in &mut self.rivals {
                r.topology.clear_stones(at);
            }
        }
        let mut changed: BTreeSet<Node> = BTreeSet::new();
        for t in std::iter::once(&net.state).chain(self.rivals.iter().map(|r| &r.topology)) {
            changed.extend(&t.foreign.changed_objects);
        }
        let sides = std::iter::once((&net.state, home))
            .chain(self.rivals.iter().map(|r| (&r.topology, &r.economy)));
        let rebuild = !sides.clone().map(|(t, _)| t.generation()).eq(net
            .state
            .foreign
            .revisions
            .iter()
            .copied());
        if !rebuild && changed.is_empty() {
            return;
        }
        // Growth, felling and quarrying do not advance the road revision.
        // On a change of writer, retire the old resource so that clearing
        // the new one cannot resurrect the old one after restore.
        if !changed.is_empty() {
            for t in std::iter::once(&mut net.state)
                .chain(self.rivals.iter_mut().map(|r| &mut r.topology))
            {
                for &at in &changed {
                    if !t.foreign.changed_objects.remove(&at) {
                        t.retire_scenery(at);
                    }
                }
            }
        }
        if rebuild {
            self.rebuild_infrastructure(net, home);
        }
        let mut sides: Vec<_> = std::iter::once(&mut net.state)
            .chain(self.rivals.iter_mut().map(|r| &mut r.topology))
            .collect();
        if rebuild {
            for t in &sides {
                changed.extend(t.objects.keys().copied().chain(t.cleared_nodes()));
            }
        }
        for at in changed {
            // Old saves can contain both a clearance and new growth. A
            // live object wins over a fading one, both beat a clearance.
            let word =
                sides
                    .iter()
                    .filter_map(|t| t.local_object(at))
                    .max_by_key(|&word| match word {
                        0 => 0,
                        v if v & 0xfc00 == 0xd400 => 1,
                        0x4000 => 3,
                        _ => 2,
                    });
            for t in &mut sides {
                if let Some(v) = word.filter(|&v| t.local_object(at) != Some(v)) {
                    t.foreign.scenery.insert(at, v);
                } else {
                    t.foreign.scenery.remove(&at);
                }
            }
        }
    }

    fn rebuild_infrastructure(&mut self, net: &mut Network, home: &Logistics) {
        let sides = std::iter::once((&net.state, home))
            .chain(self.rivals.iter().map(|r| (&r.topology, &r.economy)));
        let revisions: Vec<_> = sides.clone().map(|(t, _)| t.generation()).collect();
        let mut views = vec![Topology::default(); revisions.len()];
        for (i, (t, l)) in sides.enumerate() {
            for (j, other) in views.iter_mut().enumerate() {
                if i == j {
                    continue;
                }
                t.project_into(other);
                if l.has_headquarters() {
                    other.foreign.military.insert(l.depot.position);
                }
                other.foreign.military.extend(
                    l.buildings()
                        .filter(|b| b.kind.garrison() != 0)
                        .map(|b| b.position),
                );
            }
        }
        for (t, view) in std::iter::once(&mut net.state)
            .chain(self.rivals.iter_mut().map(|r| &mut r.topology))
            .zip(views)
        {
            for n in view.foreign.flags.keys().chain(&view.foreign.buildings) {
                t.clear_replaced(*n);
            }
            t.foreign = view.foreign;
            t.foreign.revisions.clone_from(&revisions);
        }
    }

    pub(super) fn borders(&mut self, net: &mut Network, home: &mut Logistics) {
        let w = net.base.world;
        let mut origins = BTreeMap::new();
        self.domain.changed = false;
        for l in std::iter::once(&*home).chain(self.rivals.iter().map(|r| &r.economy)) {
            let p = l.depot.owner;
            if self.defeated & (1 << p) != 0 {
                continue;
            }
            if l.has_headquarters() {
                origins.insert(l.depot.position, (p, 10));
            }
            for b in l.buildings().filter(|b| {
                b.stage == Stage::Ready
                    && b.kind.radius() != 0
                    && (b.staffed()
                        || b.kind == BuildingKind::Harbor
                        || (self.domain.origins.contains_key(&b.position)
                            && self.armies().iter().any(|a| a.target == b.position)))
            }) {
                origins.insert(b.position, (p, b.kind.radius()));
            }
        }
        for &n in &self.maritime.colonies {
            origins.insert(n, (0, 5));
        }
        let hq = home.depot.position;
        if home.has_headquarters() && self.domain.visible_posts.insert(hq) {
            self.contacts |= self
                .domain
                .reveal(net, std::iter::once(hq).chain(fields::nearby(w, hq, 12)));
        }
        if self.domain.revealed != home.works.revealed.len() {
            self.domain.revealed = home.works.revealed.len();
            self.contacts |= self.domain.reveal(net, home.works.revealed.iter().copied());
        }
        for (&n, &(p, r)) in &origins {
            if p == 0 && self.domain.visible_posts.insert(n) {
                self.contacts |= self.domain.reveal(
                    net,
                    std::iter::once(n).chain(fields::nearby(w, n, r as usize + 2)),
                );
            }
        }
        if origins != self.domain.origins {
            // Temporary, map-indexed scratch only on occupation changes. Keep
            // the published overlays sparse and ordered, including removals.
            #[derive(Clone, Copy, Default)]
            struct Cell {
                claim: Option<(u8, u8)>,
                previous_owner: Option<u8>,
                previous_border: Option<bool>,
                visited: usize,
                border: bool,
                edges: u8,
            }
            let index = |n: Node| (n.y * w.width() + n.x) as usize;
            let mut field = vec![Cell::default(); (w.width() * w.height()) as usize];
            // Node sorts by x, then y. A bit per cell coalesces overlapping
            // disks and lets us emit the same ordered union without sorting.
            let height = w.height() as usize;
            let mut touched = vec![0u64; field.len().div_ceil(64)];
            let mut touch = |n: Node| {
                let bit = n.x as usize * height + n.y as usize;
                touched[bit / 64] |= 1 << (bit % 64);
            };
            // Overlay values include explicit unowned (7) and false. Missing
            // keys still fall back to the original map planes.
            for (&n, &owner) in &net.state.claims {
                touch(n);
                field[index(n)].previous_owner = Some(owner);
            }
            for (&n, &border) in &net.state.borders {
                field[index(n)].previous_border = Some(border);
            }
            let incumbent = |n, cell: &Cell| {
                cell.previous_owner
                    .or_else(|| w.owner(n))
                    .filter(|&p| p != 7)
            };
            for (&n, &(p, radius)) in &origins {
                let gate = w.neighbour(n, Direction::SouthEast);
                for center in [n, gate] {
                    touch(center);
                    field[index(center)].claim = Some((p, 255));
                    for d in Direction::ALL {
                        let t = w.neighbour(center, d);
                        touch(t);
                        field[index(t)].claim = Some((p, 255));
                    }
                }
                field[index(n)].claim = Some((p, radius));
            }
            let mut round: Vec<_> = origins
                .iter()
                .map(|(&at, &(owner, strength))| (at, owner, strength))
                .collect();
            // Stronger radii win. An incumbent keeps equal strength. The
            // building and gate footprint is exempt from a foreign spread.
            round.sort_by_key(|&(_, _, r)| std::cmp::Reverse(r));
            let mut queue = VecDeque::new();
            for (i, (at, p, radius)) in round.into_iter().enumerate() {
                let visit = i + 1;
                field[index(at)].visited = visit;
                queue.push_back((at, radius));
                while let Some((n, r)) = queue.pop_front() {
                    if r < 2 {
                        continue;
                    }
                    for d in Direction::ALL {
                        let t = n.adjacent(d);
                        if t != w.wrap(t) {
                            continue;
                        }
                        let cell = &mut field[index(t)];
                        if cell.visited == visit {
                            continue;
                        }
                        cell.visited = visit;
                        let next = r - 1;
                        if let Some((o, old)) = cell.claim {
                            if o != p
                                && (old > next || (old == next && incumbent(t, cell) != Some(p)))
                            {
                                continue;
                            }
                            if o == p && old >= next {
                                queue.push_back((t, next));
                                continue;
                            }
                        } else {
                            touch(t);
                        }
                        cell.claim = Some((p, next));
                        queue.push_back((t, next));
                    }
                }
            }
            for (&n, &(_, r)) in &self.domain.origins {
                touch(n);
                fields::nearby(w, n, r as usize).for_each(&mut touch);
            }
            let mut dirty = Vec::with_capacity(net.state.borders.len());
            for (i, mut bits) in touched.into_iter().enumerate() {
                while bits != 0 {
                    let bit = 64 * i + bits.trailing_zeros() as usize;
                    dirty.push(Node {
                        x: (bit / height) as i32,
                        y: (bit % height) as i32,
                    });
                    bits &= bits - 1;
                }
            }
            let mut land = [0u16; 7];
            for &n in &dirty {
                if let Some((owner, _)) = field[index(n)].claim {
                    land[owner as usize] = land[owner as usize].saturating_add(1)
                }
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
                        field[index(p)].claim.is_some_and(|v| v.0 == owner)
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
            // Compare against the previous frontier. A pre-existing
            // contested edge outside the lost area is not part of this event.
            for &n in &dirty {
                if let Some((p, _)) = field[index(n)].claim {
                    if self.domain.seen.contains(&n) {
                        self.contacts |= 1 << p;
                    }
                    for d in [Direction::East, Direction::SouthEast, Direction::SouthWest] {
                        let end = w.neighbour(n, d);
                        let ours = |at| field[index(at)].claim.is_some_and(|v| v.0 == p);
                        if ours(end)
                            && [1, 5].iter().any(|offset| {
                                !ours(w.neighbour(n, Direction::ALL[(d as usize + offset) % 6]))
                            })
                        {
                            field[index(n)].edges |= 16 << d as u8;
                            field[index(n)].border = true;
                            field[index(end)].border = true;
                        }
                    }
                }
            }
            // Both ends of every edge are now marked. Compare the completed
            // field directly before publishing it. Demolition and pruning
            // consume those overlays in their original order below.
            let mut lost = BTreeMap::<u8, BTreeSet<Node>>::new();
            for &n in &dirty {
                let cell = &field[index(n)];
                let old = incumbent(n, cell);
                debug_assert_eq!(old, net.queries().owner(n));
                if let Some(p) = old {
                    let was_border = cell.previous_border.unwrap_or_else(|| w.border(n));
                    debug_assert_eq!(was_border, net.queries().border(n));
                    if !was_border && (cell.border || cell.claim.map(|v| v.0) != old) {
                        lost.entry(p).or_default().insert(n);
                    }
                }
            }
            net.state.claims = dirty
                .iter()
                .filter_map(|&n| {
                    let owner = field[index(n)].claim.map(|v| v.0);
                    (owner != w.owner(n)).then_some((n, owner.unwrap_or(7)))
                })
                .collect();
            net.state.borders = dirty.iter().map(|&n| (n, field[index(n)].border)).collect();
            net.state.edges = dirty.iter().map(|&n| (n, field[index(n)].edges)).collect();
            for r in &mut self.rivals {
                r.topology.edges.clone_from(&net.state.edges);
                r.topology.borders.clone_from(&net.state.borders);
                r.topology.claims.clone_from(&net.state.claims);
            }
            if !self.open_world() {
                for (&at, &(side, _)) in &origins {
                    if !self.domain.origins.contains_key(&at) {
                        self.scout_frontier(net, home, at, side);
                    }
                }
            }
            self.domain.origins = origins;
            self.lost_buildings(net, home, exposed);
            for (p, cells) in lost {
                let prune = |view: &mut Network, l: &mut Logistics| {
                    let flags: Vec<_> = view
                        .junctions()
                        .filter_map(|(id, n)| {
                            (cells.contains(&n) && id != l.depot.flag && l.building(id).is_none())
                                .then_some(id)
                        })
                        .collect();
                    for f in flags {
                        l.lose_junction(view, f);
                    }
                    let roads: Vec<_> = view
                        .segments()
                        .filter_map(|(id, road)| {
                            road.nodes.iter().any(|n| cells.contains(n)).then_some(id)
                        })
                        .collect();
                    if !roads.is_empty() && view.draft().is_some() {
                        let _ = view.apply(p, Edit::Cancel);
                    }
                    for id in roads {
                        let _ = l.edit(view, p, Edit::RemoveRoad(id));
                    }
                };
                if p == 0 {
                    prune(net, home);
                    self.maritime.prune_inland(home);
                } else if let Some(r) = self.rivals.get_mut(p as usize - 1) {
                    r.on_map(net, |v, l, _| prune(v, l));
                }
            }
        }
        self.sync_occupancy(net, home);
    }
}
