//! Slot 7, side 1. Count living soldiers independently of the casualty log.
//! Distinguish the lost resident worker from rank-only reinforcements.
use super::*;

fn ranks(run: &Replay) -> [u32; 5] {
    let c = run.campaign().unwrap();
    let army = &c.rivals[0].economy;
    let overview = Overview::count(run.logistics().unwrap(), army, Some(c));
    Job::RANKS.map(|job| overview.workers[job as usize])
}

fn trained(run: &Replay) -> u64 {
    run.campaign().unwrap().rivals[0].economy.counts().trained
}

pub(super) struct Ledger {
    opening: [u32; 5],
    trained: u64,
    lost: [u32; 5],
    retired: BTreeSet<WorkerId>,
    debris: BTreeSet<Node>,
    misses: usize,
    flag_hits: usize,
}

impl Ledger {
    pub(super) fn open(run: &Replay) -> Self {
        Self {
            opening: ranks(run),
            trained: trained(run),
            lost: [0; 5],
            retired: BTreeSet::new(),
            debris: BTreeSet::new(),
            misses: 0,
            flag_hits: 0,
        }
    }

    pub(super) fn check(&self, run: &Replay) {
        let c = run.campaign().unwrap();
        let army = &c.rivals[0].economy;
        let losses = self.lost.iter().sum::<u32>();
        assert_eq!(c.casualties(1), Some(losses));
        assert_eq!(
            u64::from(ranks(run).iter().sum::<u32>() + losses),
            u64::from(self.opening.iter().sum::<u32>()) + trained(run) - self.trained,
            "population at {}",
            run.simulation().ticks()
        );
        for id in &self.retired {
            assert!(!army.workers.contains_key(id));
            assert!(army.buildings().all(|b| b.assigned != Some(*id)));
        }
        for &at in &self.debris {
            assert_eq!(
                run.network().queries().object(at),
                crate::world::SMALL_STONES
            );
        }
    }

    pub(super) fn impact(&mut self, before: &Replay, after: &Replay, s: Shot) {
        let c = before.campaign().unwrap();
        let army = &c.rivals[0].economy;
        let b = army.building_at(s.target).unwrap();
        let mut inside = army.stationed(b, c.ranks(s.target));
        let resident = b.assigned.unwrap();
        let mut expected = ranks(before);
        let tick = after.simulation().ticks();
        let next = after.campaign().unwrap();
        let survivors = &next.rivals[0].economy;
        let post = survivors.building_at(s.target);
        if s.target == s.landing {
            let rank = inside.iter().position(|&n| n > 0).unwrap();
            let numbered = !c.ranks(s.target).contains(&(rank as u8));
            self.lost[rank] += 1;
            expected[rank] -= 1;
            inside[rank] -= 1;
            if tick == 112962 {
                assert_eq!(s.target, Node { x: 90, y: 43 });
                assert_eq!(resident, WorkerId(282));
                assert_eq!(inside, [0; 5]);
                assert!(numbered);
            }
            if numbered {
                assert_eq!(army.workers[&resident].job, Job::RANKS[rank]);
                assert!(self.retired.insert(resident));
            } else {
                assert_eq!(post.unwrap().assigned, Some(resident));
            }
            assert_eq!(post.is_none(), inside == [0; 5]);
            eprintln!("{tick} hit {:?} rank={rank} numbered={numbered} resident={resident:?} remaining={inside:?} living={expected:?}", s.target);
        } else {
            self.misses += 1;
            // This flag already overlays a stone decoration in the home
            // view. The miss must leave both the flag and object unchanged.
            if tick == 116994 {
                self.flag_hits += 1;
                assert_eq!(s.landing, Node { x: 89, y: 43 });
                for run in [before, after] {
                    let q = run.network().queries();
                    assert_eq!(q.flag(s.landing).unwrap().owner, 1);
                    assert_eq!(q.object(s.landing), crate::world::SMALL_STONES);
                }
            } else {
                let new = self.debris.insert(s.landing);
                assert_eq!(
                    before.network().queries().object(s.landing),
                    if new { 0 } else { crate::world::SMALL_STONES }
                );
                eprintln!("{tick} drift {:?} new={new}", s.landing);
            }
        }
        assert_eq!(ranks(after), expected, "rank counts at {tick}");
        if let Some(b) = post {
            assert_eq!(
                survivors.stationed(b, next.ranks(s.target)),
                inside,
                "garrison at {tick}"
            );
        }
    }

    pub(super) fn finish(self, run: &Replay) {
        eprintln!(
            "opening={:?} trained={} lost={:?} survivors={:?} retired={:?} drifts={} debris={:?}",
            self.opening,
            trained(run) - self.trained,
            self.lost,
            ranks(run),
            self.retired,
            self.misses,
            self.debris
        );
        assert_eq!(self.opening, [37, 17, 4, 0, 3]);
        assert_eq!(trained(run), self.trained);
        assert_eq!(self.lost, [23, 1, 0, 0, 0]);
        assert_eq!(ranks(run), [14, 16, 4, 0, 3]);
        assert_eq!(self.retired, BTreeSet::from([WorkerId(282)]));
        assert_eq!((self.misses, self.flag_hits, self.debris.len()), (7, 1, 3));
    }
}
