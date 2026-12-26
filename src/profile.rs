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
