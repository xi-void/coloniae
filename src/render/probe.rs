//! Opt-in inclusive timers for isolated renderer tests. No clock or
//! collection code in native play. Report totals outside the measured draw.
use crate::{logistics::WorkerId, roads::FlagId};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

thread_local! {
    static IDENTITIES: Cell<bool> = const { Cell::new(false) };
    static WORKERS: RefCell<BTreeSet<WorkerId>> = const { RefCell::new(BTreeSet::new()) };
    static SITES: RefCell<BTreeSet<FlagId>> = const { RefCell::new(BTreeSet::new()) };
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static TOTALS: RefCell<BTreeMap<&'static str, (u64, u64)>> = const { RefCell::new(BTreeMap::new()) };
}

pub(super) fn worker(id: WorkerId) {
    if IDENTITIES.get() && WORKERS.with_borrow_mut(|ids| ids.insert(id)) {
        count("worker_ids");
    }
    count("worker_copies");
}

pub(super) fn site(id: FlagId) {
    if IDENTITIES.get() && SITES.with_borrow_mut(|ids| ids.insert(id)) {
        count("site_ids");
    }
    count("site_copies");
}

#[cfg(target_os = "linux")]
pub(crate) fn begin(identities: bool) {
    IDENTITIES.set(identities);
    WORKERS.with_borrow_mut(|ids| ids.clear());
    SITES.with_borrow_mut(|ids| ids.clear());
    TOTALS.with_borrow_mut(|m| m.clear());
    ACTIVE.set(true);
}

#[cfg(target_os = "linux")]
pub(crate) fn finish() -> String {
    ACTIVE.set(false);
    IDENTITIES.set(false);
    TOTALS.with_borrow(|m| {
        m.iter()
            .map(|(key, (calls, ns))| format!("{key}={calls}/{ns}"))
            .collect::<Vec<_>>()
            .join(" ")
    })
}

pub(super) fn count(name: &'static str) {
    if ACTIVE.get() {
        TOTALS.with_borrow_mut(|m| m.entry(name).or_default().0 += 1);
    }
}

pub(super) struct Timer(&'static str, Instant);

pub(super) fn time(key: &'static str) -> Option<Timer> {
    ACTIVE.get().then(|| Timer(key, Instant::now()))
}

impl Drop for Timer {
    fn drop(&mut self) {
        let ns = self.1.elapsed().as_nanos() as u64;
        TOTALS.with_borrow_mut(|m| {
            let item = m.entry(self.0).or_default();
            item.0 += 1;
            item.1 += ns;
        });
    }
}
