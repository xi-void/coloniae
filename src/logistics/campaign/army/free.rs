//! Free-game combat uses the installed leader profile and the existing
//! garrison routes and rank pool. The order of candidate posts is native.
use super::*;

impl Campaign {
    fn attack_force(&self, net: &Network, l: &Logistics, side: u8, at: Node) -> usize {
        self.marches(net, l, Issuer::Computer(side), at)
            .map_or(0, |(_, routes)| routes.iter().map(|r| r.1).sum())
    }

    fn strategic_value(
        &self,
        net: &Network,
        l: &Logistics,
        side: u8,
        at: Node,
        policy: &ComputerPolicy,
    ) -> u32 {
        use BuildingKind::*;
        let mut score = 0;
        for n in fields::nearby(net.base.world, at, 6) {
            if n == at || net.queries().owner(n) == Some(side) {
                continue;
            }
            for other in std::iter::once(l).chain(self.opponents()) {
                if n == other.depot.position {
                    score += u32::from(policy.values[9]);
                    break;
                }
                if let Some(b) = other.building_at(n) {
                    let index = match b.kind {
                        Catapult => 0,
                        GoldMine => 1,
                        Mint => 2,
                        IronMine => 3,
                        CoalMine => 4,
                        Armory => 5,
                        Metalworks => 6,
                        Smelter => 7,
                        Storehouse | Harbor => 8,
                        _ => 10,
                    };
                    score += u32::from(policy.values[index] >> u32::from(b.stage != Stage::Ready));
                    break;
                }
            }
        }
        score
    }

    fn choose_post(
        &self,
        net: &Network,
        l: &Logistics,
        side: u8,
        round: u64,
        rng: &mut GameplayRng,
    ) -> Option<(Node, u8)> {
        let policy = self.spec.actors[side as usize].computer.as_ref()?;
        let posts: Vec<_> = self
            .domain
            .origins
            .iter()
            .filter_map(|(&at, &(owner, _))| {
                if owner == side {
                    return None;
                }
                let (builder, b) = std::iter::once(l)
                    .chain(self.opponents())
                    .find_map(|other| other.building_at(at).map(|b| (other.depot.owner, b)))?;
                (b.kind.garrison() != 0).then_some((at, owner, builder, b.kind))
            })
            .collect();
        if posts.is_empty() {
            return None;
        }
        let tries = usize::from(policy.attack_tries).min(posts.len());
        let first = ((round - 1) as usize).wrapping_mul(tries) % posts.len();
        let mut best = None;
        for &(at, owner, builder, kind) in posts.iter().cycle().skip(first).take(tries) {
            if self.allied(side, owner)
                || self.defeated & (1 << owner) != 0
                || threat(net.base.world, at, &self.enemy_garrisons(l, owner)) < policy.min_threat
                || rng.draw() % 101 > u16::from(policy.attack_chance)
            {
                continue;
            }
            let available = self.attack_force(net, l, side, at);
            let bonus = policy.bonus[kind as usize - BuildingKind::Barracks as usize];
            let strength = (self.reserves(at) + usize::from(owner == builder))
                .saturating_add_signed(isize::from(bonus))
                .max(1);
            if available < strength.max(usize::from(policy.min_attackers)) {
                continue;
            }
            let value = self.strategic_value(net, l, side, at, policy)
                + if builder == side {
                    u32::from(policy.own_bonus)
                } else {
                    0
                };
            if best.is_none_or(|(v, _, _, _)| value > v) {
                best = Some((value, at, strength, available));
            }
        }
        let (_, at, strength, available) = best?;
        let max = available.min(policy.max_soldiers.into());
        let count = if max > strength {
            strength + usize::from(rng.draw() % 101) * (max - strength) / 100
        } else {
            max
        };
        Some((at, count as u8))
    }

    pub(in crate::logistics::campaign) fn free_attacks(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        side: u8,
        rng: &mut GameplayRng,
    ) {
        let Some(policy) = self.spec.actors[side as usize].computer.as_ref() else {
            return;
        };
        #[cfg(test)]
        let _evaluation = evaluation::decision(side, evaluation::Category::Attack);
        let round = l.tick / 40 + 1;
        let attack = u64::from(policy.attack_tick);
        let hq = u64::from(policy.hq_tick);
        let chance = u16::from(policy.strong_chance);
        let (min, max) = (usize::from(policy.hq_min), usize::from(policy.max_soldiers));
        if round.is_multiple_of(attack) {
            if let Some((at, count)) = self.choose_post(net, l, side, round / attack, rng) {
                let _ = self.send(
                    net,
                    l,
                    Issuer::Computer(side),
                    at,
                    count,
                    rng.draw() % 101 < chance,
                );
            }
        }
        if round.is_multiple_of(hq) {
            let color = (round / hq % 7) as u8;
            if let Some(actor) = self
                .spec
                .actors
                .iter()
                .enumerate()
                .find(|(i, _)| {
                    self.color_slot(*i as u8) == color
                        && *i != side as usize
                        && !self.allied(side, *i as u8)
                })
                .and_then(|(_, a)| a.hq)
            {
                let available = self.attack_force(net, l, side, actor);
                if available >= min {
                    let _ = self.send(
                        net,
                        l,
                        Issuer::Computer(side),
                        actor,
                        available.min(max) as u8,
                        rng.draw() % 101 < chance,
                    );
                }
            }
        }
    }
}
