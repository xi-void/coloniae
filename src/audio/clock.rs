//! Only the output device's frame count drives time. XMIDI tempo meta
//! events change the beat grid, never the 120 Hz interval duration.
use super::{
    xmi::{Event, Message, Song},
    RATE,
};
pub(super) const FRAMES: u64 = RATE as u64 / 120;
#[derive(Clone, Copy)]
struct Loop {
    index: usize,
    left: u8,
}
struct Release {
    at: u64,
    ch: u8,
    key: u8,
}

pub(super) struct Clock {
    now: u64,
    origin: u64,
    next: usize,
    loops: Vec<Loop>,
    releases: Vec<Release>,
    pub tempo: u32,
    pub cycles: u64,
}
impl Default for Clock {
    fn default() -> Self {
        Self {
            now: 0,
            origin: 0,
            next: 0,
            loops: Vec::with_capacity(4),
            releases: Vec::with_capacity(256),
            tempo: 500000,
            cycles: 0,
        }
    }
}
impl Clock {
    pub fn reset(&mut self) {
        self.now = 0;
        self.origin = 0;
        self.next = 0;
        self.loops.clear();
        self.releases.clear();
        self.tempo = 500000;
        self.cycles = 0;
    }
    fn release(&mut self, send: &mut impl FnMut(Message)) {
        let mut i = 0;
        while i < self.releases.len() {
            if self.releases[i].at > self.now {
                i += 1;
                continue;
            }
            let r = self.releases.remove(i);
            // A previous duration must not cut off a later overlapping key.
            if !self.releases.iter().any(|a| a.ch == r.ch && a.key == r.key) {
                send(Message::Off(r.ch, r.key))
            }
        }
    }
    // Return the positive frame span before another event needs service.
    pub fn advance(&mut self, song: &Song, limit: usize, mut send: impl FnMut(Message)) -> usize {
        loop {
            self.release(&mut send);
            let (time, event) = song.events[self.next];
            let due = self.origin + u64::from(time) * FRAMES;
            if due > self.now {
                let until = self.releases.iter().map(|r| r.at).fold(due, u64::min);
                let n = limit.min((until - self.now) as usize);
                self.now += n as u64;
                return n;
            }
            self.next += 1;
            match event {
                Event::Send(m) => send(m),
                Event::Tempo(t) => self.tempo = t,
                Event::Note(ch, key, v, duration) => {
                    if self.releases.len() < 256 {
                        send(Message::Note(ch, key, v));
                        self.releases.push(Release {
                            at: self.now + u64::from(duration) * FRAMES,
                            ch,
                            key,
                        });
                    }
                }
                Event::Begin(left) => self.loops.push(Loop {
                    index: self.next - 1,
                    left,
                }),
                Event::Next(again) => {
                    // Parser pairs and bounds loops, rejecting zero-time jumps.
                    let l = self.loops.last_mut().unwrap();
                    if !again || l.left == 1 {
                        self.loops.pop();
                    } else {
                        if l.left > 1 {
                            l.left -= 1;
                        }
                        self.next = l.index + 1;
                        self.origin = self.now - u64::from(song.events[l.index].0) * FRAMES;
                        self.cycles += 1;
                    }
                }
                Event::End => {
                    // Gold asks Miles for an indefinite whole-sequence repeat.
                    self.releases.clear();
                    self.loops.clear();
                    self.tempo = 500000;
                    self.origin = self.now;
                    self.next = 0;
                    self.cycles += 1;
                    send(Message::Reset);
                }
            }
        }
    }
}

#[test]
fn overlapping_releases_cannot_cut_off_a_held_key() {
    let mut clock = Clock::default();
    for (at, ch) in [(0, 1), (3 * FRAMES, 1), (FRAMES, 2)] {
        clock.releases.push(Release { at, ch, key: 0 });
    }
    let silence = Song {
        events: vec![(4, Event::End)],
    };
    let mut ended = Vec::new();
    for expect in [1, 2, 1] {
        let frames = clock.advance(&silence, usize::MAX, |m| match m {
            Message::Off(c, 0) => ended.push(c),
            _ => panic!("unexpected event"),
        });
        assert_eq!(frames as u64, expect * FRAMES);
    }
    assert_eq!(ended, [2, 1]);
    clock.reset();
    assert!(clock.releases.is_empty());
}
