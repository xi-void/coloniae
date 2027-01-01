//! Optional, inclusive timing for single-test release measurements.
//! Compiled out of the game. Nested intervals must not be summed.
use std::{
    cell::RefCell,
    collections::BTreeMap,
    time::{Duration, Instant},
};

#[derive(Default)]
struct Samples(BTreeMap<&'static str, (u64, Duration, usize)>);

impl Drop for Samples {
    fn drop(&mut self) {
        for (name, (calls, elapsed, expanded)) in &self.0 {
            eprintln!(
                "PROFILE {name} calls={calls} elapsed_us={} expanded={expanded}",
                elapsed.as_micros()
            );
        }
    }
}

thread_local! {
    static ENABLED: bool = std::env::var_os("S2_PROFILE").is_some();
    static SAMPLES: RefCell<Samples> = RefCell::default();
}

pub(crate) struct Span(&'static str, Instant, usize);

pub(crate) fn time(name: &'static str) -> Option<Span> {
    ENABLED.with(|&enabled| enabled.then(|| Span(name, Instant::now(), 0)))
}

impl Span {
    pub fn expanded(&mut self, n: usize) {
        self.2 = n;
    }
}

impl Drop for Span {
    fn drop(&mut self) {
        let elapsed = self.1.elapsed();
        SAMPLES.with_borrow_mut(|s| {
            let item = s.0.entry(self.0).or_default();
            item.0 += 1;
            item.1 += elapsed;
            item.2 += self.2;
        });
    }
}

// Search attribution is separate from the inclusive phase timers. Keep it
// entirely in test builds, including the potentially large repeat-key set.
use crate::logistics::Job;
use std::cell::Cell;

thread_local! {
    static AUDIT: bool = std::env::var_os("S2_SEARCH_AUDIT").is_some();
    static ROLE: Cell<Option<Job>> = const { Cell::new(None) };
    static SEARCHES: RefCell<Searches> = RefCell::default();
}

pub(crate) struct Role(Option<Job>);

pub(crate) fn role(job: Job) -> Role {
    Role(ROLE.replace(Some(job)))
}
impl Drop for Role {
    fn drop(&mut self) {
        ROLE.set(self.0);
    }
}

#[derive(Default)]
struct Searches(BTreeMap<(&'static str, usize), Totals>);

#[derive(Default)]
struct Totals {
    calls: usize,
    hits: usize,
    rejected: usize,
    nodes: usize,
    largest: usize,
    cpu: u64,
    worst: u64,
    keys: std::collections::BTreeSet<String>,
}

impl Drop for Searches {
    fn drop(&mut self) {
        for (&(kind, index), t) in &self.0 {
            let job = Job::ALL
                .get(index)
                .map_or_else(|| "shared".into(), |j| format!("{j:?}"));
            eprintln!(
                "SEARCH {kind} {job} {} {} {} {} {} {} {} {}",
                t.calls,
                t.hits,
                t.rejected,
                t.calls - t.keys.len(),
                t.nodes,
                t.largest,
                t.cpu,
                t.worst
            );
        }
    }
}

// Thread CPU attribution is a Linux-only development measurement.
#[cfg(windows)]
pub(crate) fn cpu_ns() -> u64 {
    0
}

#[cfg(target_os = "linux")]
pub(crate) fn cpu_ns() -> u64 {
    use rustix::time::{clock_gettime, ClockId};
    let t = clock_gettime(ClockId::ThreadCPUTime);
    t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64
}

pub(crate) struct Search {
    kind: &'static str,
    key: String,
    start: u64,
    job: usize,
    pub nodes: usize,
    pub hit: bool,
}

pub(crate) fn search(kind: &'static str, key: impl std::fmt::Debug) -> Option<Search> {
    AUDIT.with(|&enabled| {
        (enabled || crate::logistics::campaign::evaluation::deciding()).then(|| Search {
            kind,
            key: if enabled {
                format!("{key:?}")
            } else {
                String::new()
            },
            job: ROLE.get().map_or(Job::ALL.len(), |j| j as usize),
            nodes: 0,
            hit: false,
            start: cpu_ns(),
        })
    })
}

impl Drop for Search {
    fn drop(&mut self) {
        crate::logistics::campaign::evaluation::search(self.kind, self.nodes, self.hit);
        if !AUDIT.with(|&enabled| enabled) {
            return;
        }
        let cost = cpu_ns() - self.start;
        SEARCHES.with_borrow_mut(|s| {
            let t = s.0.entry((self.kind, self.job)).or_default();
            t.keys.insert(std::mem::take(&mut self.key));
            t.calls += 1;
            t.hits += usize::from(self.hit);
            t.rejected += usize::from(self.nodes == 0 && !self.hit);
            t.nodes += self.nodes;
            t.largest = t.largest.max(self.nodes);
            t.cpu += cost;
            t.worst = t.worst.max(cost);
        });
    }
}
