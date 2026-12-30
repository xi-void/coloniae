//! An extension of the frontier is an opportunity to inspect its blind side.
//! No periodic resend. A failed walk needs a new occupation to trigger another.
use super::*;

impl Campaign {
    pub(in crate::logistics::campaign) fn can_plan_against(&self, side: u8, other: u8) -> bool {
        other != side
            && (self.is_free() || other == 0)
            && !self.allied(side, other)
            && self.defeated & ((1 << other) | (1 << side)) == 0
    }

    pub(in crate::logistics::campaign) fn scout_frontier(
        &mut self,
        net: &mut Network,
        home: &mut Logistics,
        at: Node,
        side: u8,
    ) {
        if !(0..self.spec.players() as u8).any(|p| self.can_plan_against(side, p)) {
            return;
        }
        let free = self.is_free();
        let propose = |view: &Network, army: &mut Logistics| {
            if !army.computer_scouts {
                return;
            }
            #[cfg(test)]
            let _decision = evaluation::decision(side, evaluation::Category::Attack);
            let world = view.base.world;
            let flag = world.neighbour(at, Direction::SouthEast);
            if army.can_expedition(view, flag, Job::Scout).is_err()
                || army.field_orders.iter().any(|&(_, j)| j == Job::Scout)
                || army.workers().any(|w| {
                    w.job == Job::Scout && matches!(w.duty, Duty::Expedition | Duty::Returning)
                })
            {
                return;
            }
            // Only inspect known approaches. The field worker discovers
            // whether the far side is passable when the expedition runs.
            let known = |n| army.scout_seen(world, n);
            // Campaign starts are scripted. Do not divert a professional
            // or consume exploration draws on a distant, quiet frontier.
            if !free
                && !fields::nearby(world, flag, 15)
                    .any(|n| known(n) && view.queries().owner(n) == Some(0))
            {
                return;
            }
            let frontier = fields::nearby(world, flag, 15)
                .filter(|&n| !known(n))
                .filter(|&n| {
                    Direction::ALL.into_iter().any(|d| {
                        let p = world.neighbour(n, d);
                        known(p)
                            && view.queries().can_pass(p)
                            && world.get(Layer::Continent, p) == world.get(Layer::Continent, at)
                    })
                })
                .take(3)
                .count();
            if frontier == 3 {
                let _ = army.expedition(view, flag, Job::Scout);
            }
        };
        if side == 0 {
            propose(net, home);
        } else {
            self.rivals[usize::from(side) - 1].on_map(net, |v, l, _| propose(v, l));
        }
    }
}

impl Logistics {
    pub(in crate::logistics::campaign) fn scout_seen(&self, w: &World, n: Node) -> bool {
        self.sight_at(n) || territory::distance(w, self.depot.position, n) <= 12
    }

    // Resolve against current inventory in the ordinary figure-order pass.
    // A busy gate must neither duplicate an order nor force a conversion.
    pub(in crate::logistics::campaign) fn scout_source(
        &self,
        net: &Network,
        flag: FlagId,
    ) -> Result<FlagId, HireError> {
        use BuildingKind::{Hunter, Lookout, Metalworks};
        use Material::{Board, Bow, Iron};
        #[cfg(test)]
        let _decision = evaluation::decision(self.depot.owner, evaluation::Category::Attack);
        let district = net.walk_component(flag);
        let local = |f| net.walk_component(f) == district;
        let mut scouts = 0;
        let mut hunters = 0;
        let mut food = 0;
        for depot in self.depots().filter(|d| local(d.flag)) {
            scouts += usize::from(depot.stock.workers[Job::Scout as usize]);
            hunters += usize::from(depot.stock.workers[Job::Hunter as usize]);
            food += economy::FOOD
                .iter()
                .map(|&m| self.stock_left(depot, m))
                .sum::<usize>();
        }
        let mut lookout = 0;
        let mut hunting = 0;
        let mut tools = false;
        for b in self.buildings().filter(|b| local(b.flag)) {
            let needs_worker = b.stage != Stage::Ready || b.assigned.is_none();
            match b.kind {
                Lookout if needs_worker => lookout += 1,
                Hunter if needs_worker => hunting += 1,
                Metalworks if b.staffed() && self.management().producing(b.flag) => {
                    tools |= b.pending_output() == Some(Bow)
                        || (self.works.priorities.get(Priority::Tool(Bow)).unwrap_or(0) > 0
                            && [Board, Iron]
                                .iter()
                                .all(|&m| b.stock[m as usize] + b.inbound[m as usize] > 0));
                }
                _ => {}
            }
        }
        let source = if scouts > lookout {
            self.nearest(net, flag, |d| d.stock.workers[Job::Scout as usize] > 0)
        } else if lookout == 0 {
            // Reserve bows for unfilled hunting orders. With less than the
            // production planner's meal buffer, protect a future hunter too.
            let required = (hunting + usize::from(food < 6)).saturating_sub(hunters);
            let reserve = required.max(usize::from(!tools));
            let spare = transport::Service::new(net, self).spare(net, flag);
            if spare <= required + 1 {
                return Err(HireError::Unavailable);
            }
            self.nearest(net, flag, |d| {
                d.stock.helpers() > 1 && self.stock_left(d, Bow) > reserve
            })
        } else {
            None
        }
        .ok_or(HireError::Unavailable)?;
        if self.exit_busy(source) {
            Err(HireError::DoorBusy)
        } else {
            Ok(source)
        }
    }
}
