//! Check both directions of the redundant spatial and adjacency indexes.
use super::*;

impl Network<'_> {
    pub(crate) fn validate_for(&self, owner: u8, players: u8) -> Result<(), &'static str> {
        let t = &self.state;
        let w = self.base.world;
        let inside = |&n: &Node| w.wrap(n) == n;
        if !t
            .objects
            .keys()
            .chain(t.footprints.iter())
            .chain(t.resources.keys())
            .chain(t.claims.keys())
            .chain(t.edges.keys())
            .chain(t.borders.keys())
            .chain(t.grades.keys())
            .chain(t.cleared.iter())
            .all(inside)
            || t.claims
                .values()
                .any(|&v| v >= players && !(players > 1 && v == 7))
            || t.edges.values().any(|v| v & !0x70 != 0)
            || t.revision > i64::MAX as u64
        {
            return Err("invalid world overlay");
        }
        let mut exits = 0;
        if t.positions.len() != t.flags.len() {
            return Err("invalid flag index");
        }
        for (&f, j) in &t.flags {
            if f.0 >= t.next_flag
                || j.flag.owner != owner
                || !inside(&j.position)
                || t.positions.get(&j.position) != Some(&f)
            {
                return Err("invalid flag identity or location");
            }
            exits += j.exits.iter().flatten().count();
        }
        let chain = |nodes: &[Node], steps: &[Direction]| {
            nodes.len() == steps.len() + 1
                && nodes.iter().all(inside)
                && nodes
                    .windows(2)
                    .zip(steps)
                    .all(|(p, &d)| w.neighbour(p[0], d) == p[1])
        };
        let mut interiors = 0;
        for (&id, r) in &t.roads {
            if id.0 >= t.next_road
                || r.steps.is_empty()
                || r.from == r.to
                || !chain(&r.nodes, &r.steps)
                || self.flag_at(r.nodes[0]) != Some(r.from)
                || self.flag_at(r.nodes[r.steps.len()]) != Some(r.to)
            {
                return Err("invalid road endpoints or geometry");
            }
            for (f, d) in r.ends() {
                if t.flags[&f].exits[d as usize] != Some(id) {
                    return Err("missing reciprocal road exit");
                }
            }
            for (i, n) in r.nodes.iter().enumerate().take(r.steps.len()).skip(1) {
                if t.positions.contains_key(n) || t.interiors.get(n) != Some(&(id, i)) {
                    return Err("invalid road interior");
                }
                interiors += 1;
            }
        }
        if exits != 2 * t.roads.len() || t.interiors.len() != interiors {
            return Err("unreferenced road record");
        }
        if let Some(d) = &t.draft {
            if !chain(&d.nodes, &d.steps)
                || self.flag_at(d.nodes[0]) != Some(d.from)
                || d.seen.len() != d.nodes.len()
                || d.nodes
                    .iter()
                    .enumerate()
                    .any(|(i, n)| d.seen.get(n) != Some(&i))
            {
                return Err("invalid construction draft");
            }
        }
        Ok(())
    }

    pub(crate) fn matches_settlement(
        &self,
        home: Option<FlagId>,
        gates: impl Iterator<Item = FlagId>,
        roads: &BTreeSet<RoadId>,
    ) -> bool {
        self.state.home == home
            && self.state.entrances.iter().copied().eq(gates)
            && self
                .state
                .roads
                .iter()
                .filter(|(_, r)| r.kind == Kind::Land)
                .map(|(&id, _)| id)
                .eq(roads.iter().copied())
    }

    // Retired walk hints survive until the next movement decision after an edit.
    pub(crate) fn allocated(&self, road: RoadId, flag: FlagId) -> bool {
        road.0 < self.state.next_road && flag.0 < self.state.next_flag
    }
}
