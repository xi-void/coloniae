//! Gold counts successful enlistments and ordinary pickups, independently of
//! the short-lived load used for freight searches. Missing entries mean zero.
use super::*;

pub const UPGRADE_USES: u8 = 100;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct RoadUse {
    ages: BTreeMap<RoadId, u8>,
    pub(crate) improved: BTreeSet<RoadId>,
    flags: BTreeSet<FlagId>,
}

impl RoadUse {
    pub(super) fn remove(&mut self, road: RoadId) -> u8 {
        if self.improved.remove(&road) {
            UPGRADE_USES
        } else {
            self.ages.remove(&road).unwrap_or_default()
        }
    }

    pub(super) fn remove_flag(&mut self, flag: FlagId) {
        self.flags.remove(&flag);
    }

    pub(crate) fn decay(&mut self, frame: u16) {
        if (frame + 1).is_multiple_of(500) {
            self.ages.retain(|_, age| {
                *age -= 1;
                *age != 0
            });
        }
    }
}

impl Topology {
    pub(crate) fn improved_flag(&self, n: Node) -> bool {
        self.positions
            .get(&n)
            .is_some_and(|id| self.usage.flags.contains(id))
    }

    pub(super) fn set_age(&mut self, id: RoadId, age: u8) {
        if age == UPGRADE_USES {
            self.usage.ages.remove(&id);
            self.usage.improved.insert(id);
            let road = &self.roads[&id];
            for endpoint in [road.from, road.to] {
                if !self.flags[&endpoint].flag.landing {
                    self.usage.flags.insert(endpoint);
                }
            }
        } else if age != 0 {
            self.usage.ages.insert(id, age);
        }
    }

    pub(crate) fn valid_usage(&self) -> bool {
        let u = &self.usage;
        let land = |id| self.roads.get(id).is_some_and(|s| s.kind == Kind::Land);
        u.ages.iter().all(|(id, age)| {
            land(id) && (1..UPGRADE_USES).contains(age) && !u.improved.contains(id)
        }) && u
            .flags
            .iter()
            .all(|f| self.flags.get(f).is_some_and(|j| !j.flag.landing))
            && u.improved.iter().all(|id| {
                land(id)
                    && self.roads[id]
                        .ends()
                        .iter()
                        .all(|(f, _)| self.flags[f].flag.landing || u.flags.contains(f))
            })
    }
}

impl Network<'_> {
    pub fn road_age(&self, road: RoadId) -> Option<u8> {
        self.road(road).filter(|s| s.kind == Kind::Land)?;
        Some(if self.upgraded(road) {
            UPGRADE_USES
        } else {
            self.state
                .usage
                .ages
                .get(&road)
                .copied()
                .unwrap_or_default()
        })
    }

    pub fn upgraded(&self, road: RoadId) -> bool {
        self.state.usage.improved.contains(&road)
    }

    /// The road's original staffing order remains outstanding until arrival.
    pub(crate) fn count_use(&mut self, road: RoadId, load: &Load) {
        if load.staffed(road) {
            if let Some(age) = self.road_age(road).filter(|&age| age < UPGRADE_USES) {
                self.state.set_age(road, age + 1);
            }
        }
    }
}
