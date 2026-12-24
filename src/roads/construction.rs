//! Gold's construction flood operates on terrain, independent of freight costs.
use super::{Direction, Error, Ground, Kind, Network, Node, Road, Step};
use crate::sim::GameplayRng;
use std::collections::{BTreeMap, VecDeque};

// CURSORPANEL passes 20 to FindPath. Level zero is never expanded or accepted.
const CLICK_REACH: usize = 19;

// MakeRoute circles the node clockwise, entering its NE neighbor first.
const CLOCKWISE: [Direction; 6] = {
    use Direction::*;
    [NorthEast, East, SouthEast, SouthWest, West, NorthWest]
};

impl Network<'_> {
    /// Resolve a distant click against live terrain at the command's tick.
    /// Only the requested destination may end the road. An ordinary free
    /// destination is a waypoint and leaves the preview open.
    pub(crate) fn construction_path(
        &self,
        player: u8,
        target: Node,
        rng: &mut GameplayRng,
    ) -> Result<Vec<Direction>, Error> {
        let draft = self.draft().ok_or(Error::NoDraft)?;
        self.owned(player, draft.from)?;
        let w = self.base.world;
        let q = self.queries();
        let start = draft.tip();
        let target = w.wrap(target);
        if draft.seen.contains_key(&target) {
            return Err(Error::Loop);
        }
        if let Some(id) = self.flag_at(target) {
            self.owned(player, id)?;
        } else if q.owner(target) != Some(player) {
            return Err(Error::WrongOwner);
        }
        let limit = match draft.kind {
            Kind::Land => CLICK_REACH,
            Kind::Water => Road::WATER_LIMIT.saturating_sub(draft.steps.len()),
        };

        // Search backwards, testing each edge in its actual construction
        // direction. Record *all* shortest successors, including ties discovered
        // after the first visit. Only visited cells need scratch space.
        let mut reached = BTreeMap::from([(target, (0, 0u8))]);
        let mut queue = VecDeque::from([target]);
        while let Some(to) = queue.pop_front() {
            if to == start {
                break;
            }
            let distance = reached[&to].0 + 1;
            if distance > limit {
                continue;
            }
            for d in Direction::ALL {
                let from = w.neighbour(to, d.opposite());
                if reached.get(&from).is_some_and(|&(n, _)| n < distance) {
                    continue;
                }
                if from != start
                    && (draft.seen.contains_key(&from)
                        || q.owner(from) != Some(player)
                        || q.flag(from).is_some()
                        || q.has_road(from)
                        || (draft.kind == Kind::Water && q.terrain(from).0 != [Ground::Water; 6]))
                {
                    continue;
                }
                let Ok(step) = self.forward_step(player, draft, from, d) else {
                    continue;
                };
                if to != target && step != Step::Extend {
                    continue;
                }
                let (_, choices) = reached.entry(from).or_insert_with(|| {
                    queue.push_back(from);
                    (distance, 0)
                });
                *choices |= 1 << d as u8;
            }
        }

        let &(length, _) = reached.get(&start).ok_or(Error::Blocked)?;
        let mut path = Vec::with_capacity(length);
        let mut at = start;
        while at != target {
            let choices = reached[&at].1;
            // RANDOM::Chance(k - 1) advances even when k == 1.
            let index = usize::from(rng.draw()) % choices.count_ones() as usize;
            let d = CLOCKWISE
                .into_iter()
                .filter(|&d| choices & (1 << d as u8) != 0)
                .nth(index)
                .expect("each non-target cell has a shorter successor");
            path.push(d);
            at = w.neighbour(at, d);
        }
        Ok(path)
    }
}
