//! Between completed simulation steps the host may yield to presentation.
//! Return all untouched steps to the pacer, including a partial batch.
use super::Pacer;
use std::time::{Duration, Instant};

pub(super) fn pump_until(clock: &mut Pacer, mut step: impl FnMut() -> bool) {
    let started = Instant::now();
    while clock.due() > 0 {
        let count = clock.advance(Duration::ZERO);
        for i in 0..count {
            if step() || started.elapsed() >= Duration::from_millis(6) {
                clock.accrue(super::TICK * u32::from(count - i - 1));
                return;
            }
        }
    }
}
