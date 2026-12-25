//! Clock boundaries from game/main.cpp, game/gamefile.cpp and game/trans.cpp.
//! The application supplies elapsed durations. No host clock is read here.

use std::time::Duration;
pub mod replay;

pub const TICK: Duration = Duration::from_millis(125);
const MAX_BATCH: u8 = 8;
const FRAME_PERIOD: u16 = 11_520;

/// Pure comparison model for an ordinary DOS poll with a nonzero baseline.
/// Startup (one unit), pause and the speed multiplier are separate branches.
pub fn dos_batch(elapsed_irq: u32, speed: u16) -> u8 {
    let count = (u64::from(elapsed_irq) * 8 / 60).min(MAX_BATCH.into()) as u8;
    if speed > 5 {
        count.min(1)
    } else {
        count
    }
}

/// Fixed nominal pacing. Retain all debt, including sub-tick remainders.
#[derive(Default)]
pub struct Pacer {
    pending: Duration,
}

impl Pacer {
    /// Completed fraction of one logical interval for host interpolation.
    pub fn substep(&self) -> u8 {
        (self.pending.as_nanos().saturating_mul(16) / TICK.as_nanos()).min(15) as u8
    }
    pub fn accrue(&mut self, elapsed: Duration) {
        self.pending = self.pending.saturating_add(elapsed);
    }
    pub fn due(&self) -> u128 {
        self.pending.as_nanos() / TICK.as_nanos()
    }
    pub fn advance(&mut self, elapsed: Duration) -> u8 {
        self.accrue(elapsed);
        let mut steps = 0;
        while steps < MAX_BATCH && self.pending >= TICK {
            self.pending -= TICK;
            steps += 1;
        }
        steps
    }
}

/// Game stream from game/random.cpp:22–58. Only the top carry bit
/// survives into a later output. Tree selection uses this stream.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Eq, PartialEq)]
pub struct GameplayRng {
    current: u16,
    previous: u16,
    feedback: bool,
}

impl GameplayRng {
    pub fn new(seed: u32) -> Self {
        Self {
            current: (seed >> 16) as u16,
            previous: seed as u16,
            feedback: true,
        }
    }

    pub fn draw(&mut self) -> u16 {
        let combined = self.current ^ self.previous;
        self.previous = self.current;
        self.current = (combined >> 1) | (u16::from(self.feedback) << 15);
        self.feedback = combined & 1 != 0;
        self.previous
    }
}

/// Normal speed, fresh game. The frame counter has its own wrap boundary.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Eq, PartialEq)]
pub struct Simulation {
    ticks: u64,
    frame: u16,
    gameplay: GameplayRng,
}

impl Default for Simulation {
    fn default() -> Self {
        Self::with_seed(1234)
    }
}

impl Simulation {
    pub fn with_seed(seed: u32) -> Self {
        Self {
            ticks: 0,
            frame: 1,
            gameplay: GameplayRng::new(seed),
        }
    }

    pub fn ticks(&self) -> u64 {
        self.ticks
    }
    pub fn frame(&self) -> u16 {
        self.frame
    }
    pub fn animation(&self) -> u8 {
        (self.ticks & 7) as u8
    }

    pub fn step(&mut self) {
        self.ticks = self.ticks.wrapping_add(1);
        self.frame = (self.frame + 1) % FRAME_PERIOD;
        // Replay drains commands and advances actors after this increment.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_draws_match_recovered_recurrence() {
        let mut sim = Simulation::default();
        for word in [0, 0x8269, 0x4134, 0xe1ae, 0xd04d, 0x18f1, 0xe45e, 0x7e57] {
            assert_eq!(sim.gameplay.draw(), word);
        }
    }

    #[test]
    fn presentation_sampling_does_not_consume_draws() {
        let mut visible = Simulation::with_seed(0xcafe2040);
        let mut headless = visible;
        for i in 0..50_000 {
            visible.step();
            headless.step();
            for _ in 0..(i % 7) {
                std::hint::black_box(visible.animation());
            }
            if i % 31 == 0 {
                assert_eq!(visible.gameplay.draw(), headless.gameplay.draw());
            }
        }
        assert_eq!(visible, headless);
    }

    #[test]
    fn original_poll_thresholds_are_distinct_from_host_pacing() {
        for (irq, count) in [
            (0, 0),
            (7, 0),
            (8, 1),
            (14, 1),
            (15, 2),
            (59, 7),
            (60, 8),
            (75, 8),
        ] {
            assert_eq!(dos_batch(irq, 5), count);
            assert_eq!(dos_batch(irq, 10), count.min(1));
        }
    }

    #[test]
    fn exact_boundary_and_stall_debt() {
        let mut clock = Pacer::default();
        assert_eq!(clock.advance(TICK - Duration::from_nanos(1)), 0);
        assert_eq!(clock.advance(Duration::from_nanos(1)), 1);
        assert_eq!(clock.advance(TICK * 19), 8);
        assert_eq!(clock.advance(Duration::ZERO), 8);
        assert_eq!(clock.advance(Duration::ZERO), 3);
        assert_eq!(clock.advance(Duration::ZERO), 0);
    }

    #[test]
    fn identical_state_at_different_redraw_rates() {
        let run = |dt, n| {
            let mut clock = Pacer::default();
            let mut sim = Simulation::default();
            for _ in 0..n {
                for _ in 0..clock.advance(Duration::from_millis(dt)) {
                    sim.step();
                }
            }
            sim
        };
        let state = run(10, 300);
        assert_eq!(state, run(75, 40));
        assert_eq!(state, run(500, 6));
        assert_eq!(
            (state.ticks(), state.frame(), state.animation()),
            (24, 25, 0)
        );
    }

    #[test]
    fn frame_increments_before_scheduling_and_wraps_independently() {
        let mut sim = Simulation::default();
        sim.step();
        assert_eq!((sim.ticks(), sim.frame(), sim.animation()), (1, 2, 1));
        for _ in 1..45 {
            sim.step();
        }
        assert_eq!(sim.frame(), 46);
        for _ in 45..11_519 {
            sim.step();
        }
        assert_eq!(sim.frame(), 0);
        sim.ticks = u64::from(u32::MAX);
        sim.step();
        assert_eq!((sim.ticks(), sim.frame(), sim.animation()), (1 << 32, 1, 0));
    }
}
