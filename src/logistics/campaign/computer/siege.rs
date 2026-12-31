//! Free Play investment decisions only. The weapon still acquires its
//! own target at the normal work pulse, including any newly arrived post.
use super::*;
use army::CATAPULT_RANGE;
use territory::distance;
use BuildingKind::{Catapult, Fortress};
use Material::Stone;

#[derive(Default)]
pub(in crate::logistics::campaign) struct Opposition {
    pub free: bool,
    pub competitive: bool,
    // Observed hostile posts. A zero value still justifies keeping a
    // gun working, but not a new investment for an easy assault.
    pub posts: Vec<(Node, i32)>,
    pub avoid: Vec<Node>,
    pub relief: Option<Node>,
}

fn covers(w: &World, from: Node, at: Node) -> bool {
    (1..=CATAPULT_RANGE as i32).contains(&distance(w, from, at))
}

impl Opposition {
    pub(super) fn manage(&self, net: &Network, l: &mut Logistics) {
        if !self.free {
            return;
        }
        #[cfg(test)]
        let _cost = evaluation::siege_clock("operate");
        let w = net.base.world;
        let mut orders = Vec::new();
        // An older position may regain a target after its replacement
        // opens. Finance running guns first, then restarts in flag order.
        let mut available = BTreeMap::new();
        let mut guns: Vec<_> = l
            .buildings()
            .filter(|b| b.kind == Catapult && b.stage == Stage::Ready)
            .collect();
        guns.sort_by_key(|b| !l.management().producing(b.flag));
        for gun in guns {
            let at = gun.position;
            let on = l.management().producing(gun.flag);
            let safe = self.posts.iter().any(|&(n, _)| covers(w, at, n))
                && !self.avoid.iter().any(|&n| covers(w, at, n));
            let operate = safe && {
                let district = net.walk_component(gun.flag);
                let free = available.entry(district).or_insert_with(|| {
                    let local = |f| net.walk_component(f) == district;
                    let stone = l
                        .depots()
                        .filter(|d| local(d.flag))
                        .map(|d| l.stock_left(d, Stone))
                        .sum::<usize>();
                    let bills = l
                        .buildings()
                        .filter(|b| b.stage != Stage::Ready && local(b.flag))
                        .map(|b| production::unpaid(b, Stone))
                        .sum::<usize>();
                    stone.saturating_sub(bills)
                });
                fund_rack(free, gun.deficit(Stone), on)
            };
            if operate != on {
                orders.push((gun.flag, operate));
            }
        }
        for (f, on) in orders {
            l.manage(l.depot.owner, Manage::Production(f, on));
        }
    }

    pub(super) fn can_build(
        &self,
        net: &Network,
        l: &Logistics,
        review: &production::Review,
        origin: FlagId,
        service: &transport::Service,
    ) -> bool {
        self.competitive
            && self.posts.iter().any(|&(_, v)| v > 0)
            && review.siege_budget(l)
            && service.spare(net, origin) >= 3
    }

    pub(in crate::logistics::campaign) fn needs_position(&self, w: &World, l: &Logistics) -> bool {
        if self.posts.is_empty() || !l.building_permitted(Catapult) {
            return false;
        }
        // Finance one active front. Allow a second site only to replace
        // a silent position after the fighting moves beyond its reach.
        let mut existing = l.buildings().filter(|b| b.kind == Catapult);
        if let Some(old) = existing.next() {
            if old.stage != Stage::Ready
                || self
                    .posts
                    .iter()
                    .any(|&(at, _)| covers(w, old.position, at))
                || existing.next().is_some()
            {
                return false;
            }
        }
        true
    }
}

// The fortress reserve and restart margin remain in the district.
// Only charge still-empty slots. A load in transit is already paid for.
fn fund_rack(free: &mut usize, deficit: u8, running: bool) -> bool {
    let margin = if running { 0 } else { Catapult.capacity(Stone) };
    if *free < usize::from(Fortress.cost(Stone) + margin + deficit) {
        return false;
    }
    *free -= usize::from(deficit);
    true
}
