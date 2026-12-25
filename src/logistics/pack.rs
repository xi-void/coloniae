//! One physical pack animal can assist the human on an improved road.
use super::*;

impl Logistics {
    pub fn road_donkey(&self, road: RoadId) -> Option<WorkerId> {
        self.donkeys.get(&road).copied()
    }

    pub(super) fn staff_upgrades(&mut self, net: &Network) {
        let improved = &net.state.usage.improved;
        if improved.len() == self.donkeys.len()
            || !self
                .depots()
                .any(|d| !self.exit_busy(d.flag) && d.stock.workers[Job::Donkey as usize] != 0)
        {
            return;
        }
        for &road in improved {
            if self.donkeys.contains_key(&road) || !self.load.staffed(road) {
                continue;
            }
            let target = net.road(road).unwrap().from;
            let source = match self.hiring(net, target, Job::Donkey) {
                Ok(f) => f,
                Err(HireError::Unavailable) => break,
                Err(_) => continue,
            };
            self.store_mut(source).stock.workers[Job::Donkey as usize] -= 1;
            let id = self.send_from(net, source, Duty::Recruit(road), None);
            self.workers.get_mut(&id).unwrap().job = Job::Donkey;
            self.donkeys.insert(road, id);
        }
    }
}
