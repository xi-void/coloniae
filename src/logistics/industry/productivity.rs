//! Gold's work counters are independent of whether any window is open.
use super::*;
use BuildingKind::*;

impl BuildingKind {
    /// MAPVIEW tests the first product slot. Even variable-output shops
    /// and the donkey breeder have an entry there in the Gold catalogue.
    pub fn shows_productivity(self) -> bool {
        !self.store() && self.garrison() == 0 && !matches!(self, Forester | Lookout | Catapult)
    }

    pub(in crate::logistics) fn in_statistics(self) -> bool {
        // Shipyards show a percentage but lack the inStats flag. An
        // ordered worker there leaves the site's current rate alone.
        self.shows_productivity() && !matches!(self, Shipyard | Academy)
    }

    /// The chart includes the shipyard and omits two flagged kinds.
    pub fn in_productivity_chart(self) -> bool {
        self.shows_productivity() && !matches!(self, DonkeyBreeder | Smelter | Academy)
    }

    fn sampled_productivity(self) -> bool {
        self.in_statistics() && self.in_productivity_chart()
    }
}

// Twenty six-second work passes. An active pass earns two points, sending
// output earns one. Gold scales 40 points to 120 before blending with history.
fn productivity(previous: u8, work: u8) -> u8 {
    let v = (u16::from(work) * 3 + 2 * u16::from(previous)) / 3;
    if v >= 97 {
        100
    } else {
        v as u8
    }
}

impl Building {
    pub(super) fn finish_interval(&mut self) {
        self.productivity = productivity(self.productivity, std::mem::take(&mut self.work_done));
    }

    pub(in crate::logistics) fn mark_exhausted(&mut self) {
        self.blocked = Some(Blocker::Exhausted);
        self.exhausted = true;
        self.productivity = 0;
        self.work_done = 0;
    }

    pub(in crate::logistics) fn shipwright_work(&mut self) {
        debug_assert_eq!(self.kind, Shipyard);
        self.work_done += 2;
    }
}

impl Works {
    /// BUILDINGS::UpdateProductivity folds completed shops in sequence,
    /// including idle ones. Use stable flag order for the native records.
    pub(in crate::logistics) fn sample_productivity(&mut self) {
        let mut rates = [None; 32];
        for b in self.buildings.values() {
            if b.stage == Stage::Ready && b.kind.sampled_productivity() {
                let slot = &mut rates[b.kind as usize];
                *slot = Some(slot.map_or(b.productivity, |old| (old + b.productivity) / 2));
            }
        }
        self.starting_rates = rates.map(Option::unwrap_or_default);
    }

    pub(crate) fn valid_rates(&self) -> bool {
        // The HQ has an ID in Gold but no native BuildingKind variant.
        self.starting_rates[24] == 0
            && BuildingKind::ALL.into_iter().all(|kind| {
                let Some(&rate) = self.starting_rates.get(kind as usize) else {
                    return kind == Academy;
                };
                rate == 0 || (rate <= 100 && kind.sampled_productivity())
            })
    }
}

#[cfg(test)]
mod tests;
