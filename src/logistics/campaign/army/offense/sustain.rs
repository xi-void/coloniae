//! Evidence remembered by the commander. No enemy losses outside our
//! engagements, depot observations or orders survive in this record.
use super::*;

const REMEMBER: usize = 8;
const SHORT_CHART: u64 = 40 * 180;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Offensives(Vec<Attack>);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Attack {
    side: u8,
    owner: u8,
    at: Node,
    start: u64,
    won: Option<u64>,
    flags: u8,
    balance: u8,
    trained: u64,
    promotions: u64,
    fallen: u32,
    sent: u8,
    lost: u8,
    kills: u8,
    supported: bool,
}

impl Offensives {
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(in crate::logistics::campaign) fn valid(
        &self,
        w: &World,
        players: usize,
        tick: u64,
    ) -> bool {
        self.0.len() <= players * REMEMBER
            && self.0.windows(2).all(|p| p[0].start <= p[1].start)
            && (0..players).all(|side| self.by(side as u8).count() <= REMEMBER)
            && self.0.iter().all(|a| {
                usize::from(a.side.max(a.owner)) < players
                    && a.owner != a.side
                    && w.wrap(a.at) == a.at
                    && a.start <= tick
                    && a.won.is_none_or(|t| (a.start..=tick).contains(&t))
                    && (1..=4).contains(&a.flags)
                    && a.balance <= 200
                    && (1..=if a.supported { 200 } else { 100 }).contains(&a.sent)
                    && a.lost <= a.sent
            })
    }

    fn by(&self, side: u8) -> impl DoubleEndedIterator<Item = &Attack> {
        self.0.iter().filter(move |a| a.side == side)
    }

    fn current(&mut self, b: &Battle) -> Option<&mut Attack> {
        self.0.iter_mut().rev().find(|a| {
            a.side == b.attacker && a.at == b.target && a.owner == b.defender && a.won.is_none()
        })
    }

    pub(in crate::logistics::campaign::army) fn exchange(&mut self, b: &Battle, won: bool) {
        if let Some(a) = self.current(b) {
            if won {
                a.kills = a.kills.saturating_add(1);
            } else {
                a.lost = a.lost.saturating_add(1);
            }
        }
    }

    pub(in crate::logistics::campaign::army) fn won(&mut self, b: &Battle, tick: u64) {
        if let Some(a) = self.current(b) {
            a.won = Some(tick);
        }
    }

    pub(super) fn commit(&mut self, mut a: Attack, count: u8) {
        if a.supported {
            let prior = self
                .0
                .iter_mut()
                .rev()
                .find(|p| p.side == a.side && p.at == a.at && p.owner == a.owner)
                .unwrap();
            prior.sent += count;
            prior.supported = true;
        } else {
            if self.by(a.side).count() == REMEMBER {
                self.0
                    .remove(self.0.iter().position(|p| p.side == a.side).unwrap());
            }
            a.sent = count;
            self.0.push(a);
        }
    }
}

// Use the same comparison graph as the player. A change of ten percentage
// points over the older samples can move the margin by half a band.
fn balance(ours: Option<(u64, u64)>, theirs: Option<(u64, u64)>) -> u8 {
    let (Some((now, old)), Some((enemy, before))) = (ours, theirs) else {
        return 100;
    };
    let ratio = |a: u64, b: u64| (100 * a / b.max(1)).min(200) as i32;
    let recent = ratio(now, enemy);
    let trend = (recent - ratio(old, before)).clamp(-10, 10);
    (recent + trend / 2).clamp(0, 200) as u8
}

impl Front<'_, '_> {
    pub(super) fn assessment(&self, at: Node, owner: u8, flags: usize, supported: bool) -> Attack {
        let side = self.army.depot.owner;
        Attack {
            side,
            owner,
            at,
            start: self.home.tick,
            won: None,
            flags: flags as u8,
            balance: balance(
                self.army.history().military_trend(),
                self.campaign
                    .settlement(self.home, owner)
                    .history()
                    .military_trend(),
            ),
            trained: self.army.counts.trained,
            promotions: self.army.production_stats().promotions,
            fallen: self.campaign.military.fallen[usize::from(side)],
            sent: 0,
            lost: 0,
            kills: 0,
            supported,
        }
    }

    pub(super) fn consolidating(&self) -> bool {
        let side = self.army.depot.owner;
        let roads = self.roads();
        self.campaign.offensives.by(side).any(|a| {
            // Give the road and occupation reviews a chance. A permanently
            // blocked entrance must not immobilize every other front.
            if a.won
                .is_none_or(|t| self.home.tick.saturating_sub(t) >= SHORT_CHART / 2)
            {
                return false;
            }
            self.army.building_at(a.at).is_some_and(|b| {
                b.kind.garrison() > 0
                    && (self.army.garrison_inside(b, Some(self.campaign))
                        < usize::from(b.kind.garrison()).div_ceil(3)
                        || !self
                            .army
                            .depots()
                            .any(|d| roads.walk_component(d.flag) == roads.walk_component(b.flag)))
            })
        })
    }
}

impl Attack {
    pub(super) fn dominant(&self) -> bool {
        self.balance >= 150
    }
    pub(super) fn advantage(&self) -> i32 {
        i32::from(self.balance) - 100
    }
    pub(super) fn follow_up(&self) -> bool {
        self.supported
    }

    // Tactical requirements are rechecked against the routed force. Keep
    // leader minima and reward an opportunity to regain our own post.
    pub(super) fn requirement(
        &self,
        history: &Offensives,
        floor: usize,
        resistance: usize,
        recapture: bool,
        live: usize,
        free_post: bool,
    ) -> Option<usize> {
        let mut attempts = history
            .by(self.side)
            .rev()
            .filter(|a| a.at == self.at && a.owner == self.owner);
        let last = attempts.next();
        let recent = history
            .by(self.side)
            .find(|a| self.start.saturating_sub(a.start) <= SHORT_CHART);
        if let Some(a) = recent {
            let losses = u64::from(self.fallen.saturating_sub(a.fallen));
            let replacements = self.trained.saturating_sub(a.trained);
            let training = self.promotions.saturating_sub(a.promotions);
            if losses >= replacements.saturating_add(3)
                && training < 4 * losses
                && self.balance < 150
            {
                return None;
            }
        }
        if self.supported {
            let old = last.filter(|a| a.won.is_none())?;
            // Only one real wave. Require evidence from this battle, a
            // surviving column and room to make a material difference.
            if old.supported
                || old.kills == 0
                || old.kills < old.lost
                || live == 0
                || live > resistance + 1
                || self.balance < 90
            {
                return None;
            }
            return Some(floor.max((resistance + 2).saturating_sub(live)));
        }

        let margin = match self.balance {
            0..70 if !recapture || self.flags > 1 => return None,
            0..70 => 3,
            70..90 if self.flags > 1 && !recapture => return None,
            70..90 => 2,
            90..110 => usize::from(!recapture) + 1,
            110..150 => 1,
            _ => 0,
        };
        let mut need = floor.max(resistance + margin);
        if let Some(old) = last {
            if old.won.is_some() {
                // A first counterattack can recover a lost post quickly.
                // After two gains have slipped away, require more troops
                // to hold it or both better odds and a visibly weaker gate.
                if attempts.any(|a| a.won.is_some())
                    && (self.flags >= old.flags || self.balance < old.balance.saturating_add(10))
                {
                    need = need.max(usize::from(old.sent) + 1);
                }
                return Some(need);
            }
            let improving = self.balance >= old.balance.saturating_add(10)
                || self.flags < old.flags
                || self.promotions.saturating_sub(old.promotions) >= 4 * u64::from(old.lost.max(1));
            // Promotions elsewhere do not change the local odds after
            // two costly routs. Wait for a stronger column or a weaker
            // gate. A favorable exchange or a conquest breaks the run.
            let routed = |a: &Attack| a.won.is_none() && a.lost == a.sent && a.lost > a.kills;
            let regroup = free_post
                && self.flags >= old.flags
                && routed(old)
                && attempts.next().is_some_and(routed);
            if !improving || regroup {
                need = need.max(usize::from(old.sent) + 1);
            }
            if old.lost > old.kills && self.flags >= old.flags {
                need = need.max(usize::from(old.sent));
            }
        }
        Some(need)
    }
}

impl Front<'_, '_> {
    // When a conquest has slipped away under a still-visible gun, try
    // concentrating the remaining generals through the normal sortie
    // setting. The one-third guard, distance and combat checks still apply.
    pub(super) fn regroup(&self, round: u64) -> bool {
        let c = self.campaign;
        let side = self.army.depot.owner;
        c.is_free()
            && self.army.management().military(3) < 100
            && self
                .policy
                .is_some_and(|p| round.is_multiple_of(u64::from(p.attack_tick)))
            && c.offensives.by(side).rev().any(|a| {
                a.won.is_some()
                    && self.army.building_at(a.at).is_none()
                    && c.can_plan_against(side, a.owner)
                    && self.counter_siege(a.at, a.owner, 0).risk > 0
            })
    }

    pub(super) fn breach(&self, at: Node, owner: u8) -> bool {
        let side = self.army.depot.owner;
        self.campaign.offensives.by(side).any(|a| {
            a.owner == owner
                && a.won
                    .is_some_and(|t| self.home.tick.saturating_sub(t) < SHORT_CHART / 2)
                && self.campaign.domain.captured.get(&a.at) == Some(&side)
                && distance(self.net.base.world, a.at, at) < 18
        })
    }

    pub(super) fn retry_force(&self, at: Node, owner: u8, flags: usize) -> usize {
        self.campaign
            .offensives
            .by(self.army.depot.owner)
            .rev()
            .find(|a| a.at == at && a.owner == owner && a.won.is_some())
            .filter(|a| flags >= usize::from(a.flags))
            .map_or(0, |a| usize::from(a.sent) + 1)
    }

    // Give the first scheduled road repair after capture a branch trial
    // if the new garrison is already within observed artillery range.
    pub(super) fn relief_road(&self) -> Option<Node> {
        let side = self.army.depot.owner;
        self.campaign
            .offensives
            .by(side)
            .rev()
            .find(|a| {
                a.won
                    .is_some_and(|t| self.home.tick.saturating_sub(t) < 240)
                    && self.campaign.domain.captured.get(&a.at) == Some(&side)
                    && self.campaign.can_plan_against(side, a.owner)
                    && self.counter_siege(a.at, a.owner, 0).risk > 0
            })
            .map(|a| a.at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opening() -> Attack {
        Attack {
            side: 1,
            owner: 0,
            at: Node { x: 2, y: 3 },
            start: 0,
            won: None,
            flags: 2,
            balance: 100,
            trained: 0,
            promotions: 0,
            fallen: 0,
            sent: 0,
            lost: 0,
            kills: 0,
            supported: false,
        }
    }

    #[test]
    fn trend_softens_crossings_and_incomplete_charts_are_neutral() {
        assert_eq!(balance(Some((30, 60)), None), 100);
        assert_eq!(balance(Some((30, 30)), Some((30, 30))), 100);
        assert_eq!(balance(Some((30, 60)), Some((30, 30))), 95);
        assert_eq!(balance(Some((30, 15)), Some((30, 30))), 105);
        let mut a = opening();
        let log = Offensives::default();
        for (score, need) in [
            (65, None),
            (85, None),
            (100, Some(4)),
            (120, Some(3)),
            (165, Some(2)),
        ] {
            a.balance = score;
            assert_eq!(a.requirement(&log, 2, 2, false, 0, true), need);
        }
        a.balance = 80;
        assert_eq!(a.requirement(&log, 2, 2, true, 0, true), Some(4));
    }

    #[test]
    fn two_costly_routs_require_local_improvement_even_after_promotions() {
        let mut a = opening();
        a.balance = 180;
        a.promotions = 100;
        let mut old = opening();
        old.sent = 3;
        old.lost = 3;
        old.kills = 1;
        let mut log = Offensives(vec![old.clone()]);
        assert_eq!(a.requirement(&log, 2, 1, false, 0, true), Some(3));
        log.0.push(old);
        assert_eq!(a.requirement(&log, 2, 1, false, 0, true), Some(4));
        assert_eq!(a.requirement(&log, 2, 1, false, 0, false), Some(3));
        a.flags = 1;
        assert_eq!(a.requirement(&log, 2, 1, false, 0, true), Some(2));
        a.flags = 2;
        log.0[0].kills = 3;
        assert_eq!(a.requirement(&log, 2, 1, false, 0, true), Some(3));
        log.0[0].kills = 1;
        log.0[0].owner = 2;
        assert_eq!(a.requirement(&log, 2, 1, false, 0, true), Some(3));
    }

    #[test]
    fn twice_lost_gains_need_a_better_holding_force() {
        let mut a = opening();
        let mut taken = a.clone();
        taken.won = Some(1);
        taken.sent = 5;
        let mut log = Offensives(vec![taken.clone()]);
        assert_eq!(a.requirement(&log, 2, 2, true, 0, true), Some(3));
        log.0.push(taken);
        a.promotions = 40;
        assert_eq!(a.requirement(&log, 2, 2, true, 0, true), Some(6));
        a.balance = 125;
        a.flags = 1;
        assert_eq!(a.requirement(&log, 2, 1, true, 0, true), Some(2));
    }

    #[test]
    fn repulse_requires_recovery_and_new_evidence_and_support_requires_progress() {
        let mut a = opening();
        let mut previous = a.clone();
        previous.sent = 4;
        previous.lost = 4;
        previous.kills = 1;
        let mut log = Offensives(vec![previous]);
        a.fallen = 4;
        assert_eq!(a.requirement(&log, 2, 2, false, 0, true), None);
        a.trained = 4;
        assert_eq!(a.requirement(&log, 2, 2, false, 0, true), Some(5));
        a.flags = 1;
        assert_eq!(a.requirement(&log, 2, 1, false, 0, true), Some(3));
        a.supported = true;
        assert_eq!(a.requirement(&log, 2, 1, false, 1, true), None);
        log.0[0].lost = 1;
        assert_eq!(a.requirement(&log, 2, 1, false, 2, true), Some(2));
        log.commit(a.clone(), 2);
        assert_eq!(a.requirement(&log, 2, 1, false, 2, true), None);
    }
}
