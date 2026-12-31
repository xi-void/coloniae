//! Re-evaluate the visible support of a gun. No forecast can account
//! for unseen posts, a blocked spread or a shot already in flight.
use super::*;

#[derive(Default)]
pub(super) struct Counter {
    pub risk: i32,
    pub priority: i32,
    pub relief: bool,
}

impl Front<'_, '_> {
    pub(super) fn counter_siege(&self, at: Node, owner: u8, radius: u8) -> Counter {
        let c = self.campaign;
        let mut result = Counter::default();
        if !c.is_free() {
            return result;
        }
        let side = self.army.depot.owner;
        let enemy = c.settlement(self.home, owner);
        let w = self.net.base.world;
        for gun in fields::nearby(w, at, CATAPULT_RANGE) {
            if !self.seen(gun) {
                continue;
            }
            let Some(b) = enemy
                .building_at(gun)
                .filter(|b| b.kind == BuildingKind::Catapult)
            else {
                continue;
            };
            let risk = if b.stage == Stage::Ready { 80 } else { 40 };
            result.risk = result.risk.max(risk);
            // Fire wraps. Influence spread stops at the edge and an
            // incumbent keeps a tie. Compare only observed origins.
            let claim = i32::from(radius) - territory::direct(at, gun);
            if claim <= 0 {
                continue;
            }
            let strongest = !c.domain.origins.iter().any(|(&n, &(player, reach))| {
                n != at
                    && player == owner
                    && self.seen(n)
                    && i32::from(reach) - territory::direct(n, gun) >= claim
            });
            let covered = |n| distance(w, n, gun) <= CATAPULT_RANGE as i32;
            let urgent = c.armies().iter().any(|a| {
                a.attacker == side && a.defender == owner && a.target != at && covered(a.target)
            }) || c
                .domain
                .captured
                .iter()
                .any(|(&n, &s)| s == side && covered(n));
            // Offset the existing exposure penalty only for a likely
            // removal. Attacking another supporting post may help a pair.
            let priority = match (strongest, urgent) {
                (true, true) => 3 * risk,
                (true, false) => 2 * risk,
                (false, true) => risk / 2,
                (false, false) => 0,
            };
            result.priority = result.priority.max(priority);
            result.relief |= strongest && urgent;
        }
        result
    }
}
