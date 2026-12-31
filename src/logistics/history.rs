//! Settlement statistics. The display never moves the sampling clock.
use super::*;
use crate::sim::replay::Replay;
use campaign::Campaign;
use serde::{Deserialize, Serialize};

const PERIODS: [u16; 4] = [180, 720, 2880, 11520];
const SAMPLES: usize = 40;
const HQ: usize = 24;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatRow {
    /// Produced since the previous sample at this scale, in carry-group order.
    pub wares: [u32; 14],
    /// Land, finished buildings, people, goods, strength, cumulative coins,
    /// average productivity of represented types and melee victories.
    pub values: [u32; 8],
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct History {
    series: [VecDeque<StatRow>; 4],
    pending: [u32; 14],
    kills: u32,
}

impl History {
    /// Zero-fill the unwritten end of a chart, including after a legacy load.
    pub fn row(&self, scale: usize, ago: usize) -> &StatRow {
        const EMPTY: StatRow = StatRow {
            wares: [0; 14],
            values: [0; 8],
        };
        self.series
            .get(scale)
            .and_then(|rows| rows.get(ago))
            .unwrap_or(&EMPTY)
    }

    /// Compare short-chart samples, never the zero fill beyond the last
    /// actual observation. Average before comparing two players.
    pub(super) fn military_trend(&self) -> Option<(u64, u64)> {
        let rows = &self.series[0];
        let sum = |indices: [usize; 3]| {
            indices.into_iter().try_fold(0, |total, i| {
                Some(total + u64::from(rows.get(i)?.values[4]))
            })
        };
        Some((sum([0, 1, 2])?, sum([10, 20, 30])?))
    }

    pub fn is_empty(&self) -> bool {
        self.kills == 0 && self.pending == [0; 14] && self.series.iter().all(VecDeque::is_empty)
    }

    pub(crate) fn valid(&self, tick: u64) -> bool {
        self.series.iter().zip(PERIODS).all(|(rows, period)| {
            // German Gold starts at frame 1. Old saves may have fewer samples.
            rows.len() <= SAMPLES
                && rows.len() as u64 <= tick.saturating_add(1) / u64::from(period)
                && rows.iter().all(|row| {
                    row.values[6] <= 100
                        && row.values[7] <= self.kills
                        && (period == PERIODS[0]
                            || row.wares.iter().all(|&n| n <= u32::from(u16::MAX)))
                })
        })
    }

    pub(super) fn won_fight(&mut self) {
        self.kills = self.kills.saturating_add(1);
    }

    pub(super) fn output(&mut self, material: Material) {
        let n = &mut self.pending[material.group() as usize];
        *n = n.saturating_add(1);
    }

    fn sample(&mut self, frame: u16, values: [u32; 8]) {
        // PlayerStatsShift advances short spans first. The current short
        // interval is therefore already part of a coarser one on the same tick.
        for (scale, period) in PERIODS.into_iter().enumerate() {
            if !frame.is_multiple_of(period) {
                break;
            }
            let mut wares = [0u32; 14];
            if scale == 0 {
                wares = std::mem::take(&mut self.pending);
            } else {
                for row in self.series[scale - 1].iter().take(4) {
                    for (n, v) in wares.iter_mut().zip(row.wares) {
                        *n = n.saturating_add(v).min(u32::from(u16::MAX));
                    }
                }
            }
            let rows = &mut self.series[scale];
            if rows.len() == SAMPLES {
                rows.pop_back();
            }
            rows.push_front(StatRow { wares, values });
        }
    }
}

/// Read-only totals for the goods, personnel and building overviews.
/// The headquarters has its own ID, separate from BuildingKind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overview {
    pub wares: [u32; 31],
    pub workers: [u32; 30],
    pub buildings: [u32; 33],
    pub sites: [u32; 33],
}

impl Default for Overview {
    fn default() -> Self {
        Self {
            wares: [0; 31],
            workers: [0; 30],
            buildings: [0; 33],
            sites: [0; 33],
        }
    }
}

impl Overview {
    pub(super) fn add_rank(&mut self, rank: u8) {
        self.workers[Job::RANKS[rank as usize] as usize] += 1;
    }

    pub(super) fn count(home: &Logistics, l: &Logistics, session: Option<&Campaign>) -> Self {
        let mut totals = Self::default();
        totals.buildings[HQ] = u32::from(l.has_headquarters());
        for d in l.depots() {
            for (n, &amount) in totals.wares.iter_mut().zip(d.stock.wares()) {
                *n += u32::from(amount);
            }
            for (n, &amount) in totals.workers.iter_mut().zip(d.stock.workers()) {
                *n += u32::from(amount);
            }
        }
        for b in l.buildings() {
            if b.stage == Stage::Ready {
                totals.buildings[b.kind as usize] += 1;
            } else {
                totals.sites[b.kind as usize] += 1;
            }
            for (n, amount) in totals.wares.iter_mut().zip(b.stock) {
                *n += u32::from(amount);
            }
            if let Some(output) = b.pending_output() {
                totals.wares[output as usize] += 1;
            }
        }
        // A reservation still belongs to the source stock. A porter is the
        // store's transient doorway actor. Neither creates a second item.
        for ware in l.wares.values() {
            if ware.location != Location::Reserved {
                totals.wares[ware.material as usize] += 1;
            }
        }
        for worker in l.workers().filter(|w| !w.porter()) {
            totals.workers[worker.job as usize] += 1;
        }
        for (i, j) in Job::RANKS.into_iter().enumerate() {
            totals.workers[j as usize] += u32::from(l.management().reserve(i as u8).0);
        }
        let owner = l.depot.owner;
        let posts = if let Some(c) = session {
            c.count_campaign_units(home, owner, &mut totals);
            c.posts()
        } else {
            for &rank in l.local_posts.ranks.values().flatten() {
                totals.add_rank(rank);
            }
            &l.local_posts
        };
        for rank in posts.travelling(owner) {
            totals.add_rank(rank);
        }
        totals
    }

    pub(super) fn comparison(&self, l: &Logistics) -> [u32; 8] {
        let mut total = 0;
        let mut kinds = 0;
        for kind in BuildingKind::ALL {
            if kind.in_productivity_chart() && self.buildings[kind as usize] != 0 {
                total += u32::from(l.productivity_rates()[kind as usize]);
                kinds += 1;
            }
        }
        let strength = Job::RANKS
            .into_iter()
            .enumerate()
            .map(|(i, job)| (i as u32 + 1) * self.workers[job as usize])
            .sum();
        // PlayerWaresGot increments gold on coins, never on gold ore.
        // Include coins since spent training troops or lost in demolitions.
        let coin = Material::Coin as usize;
        let gold = u64::from(self.wares[coin])
            .saturating_add(l.production_stats().used[coin])
            .saturating_add(l.lost[coin]);
        [
            u32::from(l.depot.land),
            self.buildings.iter().sum(),
            self.workers.iter().sum(),
            self.wares.iter().sum(),
            strength,
            gold.min(u64::from(u32::MAX)) as u32,
            total.checked_div(kinds).unwrap_or_default(),
            l.history.kills,
        ]
    }
}

impl Replay<'_> {
    pub fn overview(&self) -> Overview {
        self.logistics()
            .map(|l| Overview::count(l, l, self.campaign()))
            .unwrap_or_default()
    }
}

impl Logistics {
    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn productivity_rates(&self) -> &[u8; 32] {
        &self.works.starting_rates
    }

    pub(crate) fn sample_history(&mut self, session: Option<&mut Campaign>, frame: u16) {
        if !frame.is_multiple_of(PERIODS[0]) {
            return;
        }
        let values = Overview::count(self, self, session.as_deref()).comparison(self);
        self.history.sample(frame, values);
        if let Some(c) = session {
            // Complete each immutable census before updating the rival records.
            let values: Vec<_> = c
                .opponents()
                .map(|l| Overview::count(self, l, Some(c)).comparison(l))
                .collect();
            for ((_, l), row) in c.rival_states_mut().zip(values) {
                l.history.sample(frame, row);
            }
        }
    }
}

#[cfg(test)]
mod tests;
