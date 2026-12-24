//! Read a single German Gold XMIDI sequence. Positions are Miles intervals
//! (1/120 s), including the explicit duration following each note-on.
use std::io::{self, ErrorKind};

#[derive(Clone, Copy, Debug)]
pub(super) enum Message {
    Pitch(u8, u16),
    Reset,
    Note(u8, u8, u8),
    Off(u8, u8),
    Program(u8, u8),
    Controller(u8, u8, u8),
}
#[derive(Clone, Copy, Debug)]
pub(super) enum Event {
    Send(Message),
    Note(u8, u8, u8, u32),
    Tempo(u32),
    Begin(u8),
    Next(bool),
    End,
}
pub(super) struct Song {
    pub events: Vec<(u32, Event)>,
}
fn bad() -> io::Error {
    io::Error::new(
        ErrorKind::InvalidData,
        "invalid or unsupported Gold XMIDI sequence",
    )
}
struct Cursor<'a>(&'a [u8]);
impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> io::Result<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n).ok_or_else(bad)?;
        self.0 = b;
        Ok(a)
    }
    fn byte(&mut self) -> io::Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn data(&mut self) -> io::Result<u8> {
        let v = self.byte()?;
        if v > 127 {
            return Err(bad());
        }
        Ok(v)
    }
    fn vlq(&mut self) -> io::Result<u32> {
        let mut v = 0;
        for _ in 0..4 {
            let b = self.byte()?;
            v = (v << 7) | u32::from(b & 127);
            if b < 128 {
                return Ok(v);
            }
        }
        Err(bad())
    }
    fn tag(&mut self, name: &[u8]) -> io::Result<()> {
        if self.take(name.len())? != name {
            return Err(bad());
        }
        Ok(())
    }
    fn chunk(&mut self, name: &[u8]) -> io::Result<Cursor<'a>> {
        self.tag(name)?;
        let size = u32::from_be_bytes(self.take(4)?.try_into().unwrap()) as usize;
        let bytes = self.take(size)?;
        self.take(size % 2)?;
        Ok(Cursor(bytes))
    }
}
impl Song {
    pub fn parse(bytes: &[u8], sequence: u16) -> io::Result<Self> {
        let mut file = Cursor(bytes);
        let mut dir = file.chunk(b"FORM")?;
        let mut seq = if dir.0.starts_with(b"XMID") && sequence == 0 {
            dir
        } else {
            dir.tag(b"XDIR")?;
            let count = u16::from_le_bytes(dir.chunk(b"INFO")?.take(2)?.try_into().unwrap());
            if sequence >= count {
                return Err(bad());
            }
            let mut cat = file.chunk(b"CAT ")?;
            cat.tag(b"XMID")?;
            for _ in 0..sequence {
                cat.chunk(b"FORM")?;
            }
            cat.chunk(b"FORM")?
        };
        seq.tag(b"XMID")?;
        while !seq.0.starts_with(b"EVNT") {
            let tag = seq.0.get(..4).ok_or_else(bad)?;
            seq.chunk(tag)?;
        }
        Self::events(seq.chunk(b"EVNT")?)
    }
    fn events(mut src: Cursor<'_>) -> io::Result<Self> {
        use Event::*;
        let mut events = Vec::new();
        let mut time = 0u32;
        let mut loops = Vec::new();
        loop {
            let status = loop {
                let b = src.byte()?;
                if b >= 128 {
                    break b;
                }
                time = time.checked_add(u32::from(b)).ok_or_else(bad)?;
            };
            if time > 120 * 60 * 60 || events.len() > 65536 {
                return Err(bad());
            }
            let ch = status & 15;
            let event = match status >> 4 {
                8 => {
                    let key = src.data()?;
                    src.data()?;
                    Send(Message::Off(ch, key))
                }
                9 => Note(ch, src.data()?, src.data()?, src.vlq()?),
                11 => {
                    let (cc, v) = (src.data()?, src.data()?);
                    match cc {
                        116 if loops.len() < 4 => {
                            loops.push(time);
                            Begin(v)
                        }
                        117 if loops.pop().is_some_and(|start| start < time || v < 64) => {
                            Next(v >= 64)
                        }
                        116 | 117 => return Err(bad()),
                        114 => Send(Message::Controller(ch, 0, v)),
                        119 | 120 => continue, // Application triggers/branch indices have no game callbacks.
                        _ => Send(Message::Controller(ch, cc, v)),
                    }
                }
                12 => Send(Message::Program(ch, src.data()?)),
                14 => Send(Message::Pitch(
                    ch,
                    u16::from(src.data()?) | (u16::from(src.data()?) << 7),
                )),
                15 if status == 0xf0 || status == 0xff || status == 0xf7 => {
                    let meta = if status == 0xff {
                        Some(src.byte()?)
                    } else {
                        None
                    };
                    let size = src.vlq()? as usize;
                    let data = src.take(size)?;
                    match meta {
                        Some(0x2f) if size == 0 && time > 0 && matches!(src.0, [] | [0]) => End,
                        Some(0x51) if size == 3 => {
                            Tempo(u32::from_be_bytes([0, data[0], data[1], data[2]]))
                        }
                        Some(0x2f | 0x51) => return Err(bad()),
                        _ => continue,
                    }
                }
                _ => return Err(bad()),
            };
            events.push((time, event));
            if matches!(event, End) {
                break;
            }
        }
        Ok(Self { events })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::clock::{Clock, FRAMES};
    fn chunk(tag: &[u8], body: &[u8]) -> Vec<u8> {
        let mut b = tag.to_vec();
        b.extend((body.len() as u32).to_be_bytes());
        b.extend(body);
        if !body.len().is_multiple_of(2) {
            b.push(0);
        }
        b
    }
    fn form(body: &[u8]) -> Vec<u8> {
        chunk(
            b"FORM",
            &[b"XMID".as_slice(), &chunk(b"EVNT", body)].concat(),
        )
    }
    #[test]
    fn sequence_directory_selects_and_bounds_chunks() {
        // Silent, metadata-only tracks. No song data lives in the test.
        let a = form(&[1, 255, 47, 0]);
        let b = form(&[127, 3, 255, 47, 0]);
        let dir = chunk(
            b"FORM",
            &[b"XDIR".as_slice(), &chunk(b"INFO", &[2, 0])].concat(),
        );
        let cat = chunk(b"CAT ", &[b"XMID".as_slice(), &a, &b].concat());
        let file = [dir, cat].concat();
        assert_eq!(Song::parse(&file, 0).unwrap().events[0].0, 1);
        assert_eq!(Song::parse(&file, 1).unwrap().events[0].0, 130);
        assert!(Song::parse(&file, 2).is_err());
        for len in 0..file.len() {
            assert!(Song::parse(&file[..len], 1).is_err());
        }
        for data in [
            &[255, 47, 0][..],
            &[176, 116, 0, 176, 117, 127, 1, 255, 47, 0],
            &[1, 176, 117, 127, 255, 47, 0],
            &[255, 81, 128, 128, 128, 128],
        ] {
            assert!(Song::parse(&form(data), 0).is_err());
        }
    }

    #[test]
    fn nested_for_next_break_and_tempo_do_not_rescale_intervals() {
        let bytes = form(&[
            176, 116, 2, 176, 116, 3, 1, 176, 117, 127, 1, 176, 117, 127, 176, 116, 0, 1, 176, 117,
            0, 255, 81, 3, 7, 0, 0, 1, 255, 47, 0,
        ]);
        let song = Song::parse(&bytes, 0).unwrap();
        let mut clock = Clock::default();
        for _ in 0..10 {
            assert_eq!(clock.advance(&song, 10000, |_| panic!()), FRAMES as usize);
        }
        assert_eq!(clock.cycles, 5);
        assert_eq!(clock.tempo, 7 << 16);
        let mut resets = 0;
        clock.advance(&song, 1, |m| {
            if matches!(m, Message::Reset) {
                resets += 1
            }
        });
        assert_eq!(resets, 1);
        assert_eq!(clock.tempo, 500000);
    }
    #[test]
    #[ignore = "requires German Gold game files"]
    fn installed_all_sequences_have_bounded_repeats() {
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        for n in 1..=14 {
            let bytes =
                std::fs::read(root.join(format!("DATA/SOUNDDAT/SNG/SNG_{n:04}.DAT"))).unwrap();
            let song = Song::parse(&bytes, 0).unwrap_or_else(|e| panic!("track {n}: {e}"));
            let mut clock = Clock::default();
            let mut position = 0;
            let mut notes = 0;
            let mut ends = 0;
            let mut loops = Vec::new();
            while loops.len() < 2 {
                let before = clock.cycles;
                let span = clock.advance(&song, 4096, |m| match m {
                    Message::Note(..) => notes += 1,
                    Message::Off(..) => ends += 1,
                    _ => {}
                });
                if before != clock.cycles {
                    loops.push(position);
                }
                position += span;
                assert!(span > 0 && position < 600 * RATE_FOR_TEST);
            }
            assert!(notes > 0 && ends > 0);
            let end = u64::from(song.events.last().unwrap().0) * FRAMES;
            assert_eq!(loops[0] as u64, end);
            if n == 1 {
                assert_eq!(loops[1] - loops[0], 6912 * FRAMES as usize);
            }
            if n == 7 || n == 14 {
                assert_eq!(loops[1], loops[0] * 2);
            }
        }
    }
    const RATE_FOR_TEST: usize = crate::audio::RATE as usize;
}
