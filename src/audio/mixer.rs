use super::{
    backend::Backend,
    clock::Clock,
    config::Preferences,
    output::Stats,
    read,
    xmi::{Message, Song},
    AudioSettings, RATE,
};
use std::{io, path::Path};

struct Sample {
    data: Vec<u8>,
    level: i32,
    variation: i32,
    rate: i32,
}
struct Voice {
    id: usize,
    pos: u64,
    rate: u64,
    level: i32,
}

#[derive(Default)]
struct Effects {
    samples: Vec<Option<Sample>>,
    voices: [Option<Voice>; 8],
    random: u32,
}
impl Effects {
    fn load(root: &Path) -> io::Result<Self> {
        let exe = read(&root.join("S2.EXE"), 4 << 20)?;
        let b = read(&root.join("DATA/SOUNDDAT/SOUND.LST"), 4 << 20)?;
        let bad = || io::Error::other("invalid Gold sound archive or effect metadata");
        let mut tail = b
            .strip_prefix(&[0x20, 0x4e, 200, 0, 0, 0])
            .ok_or_else(bad)?;
        let mut samples = Vec::new();
        for slot in 0..200 {
            let (flag, rest) = tail.split_at_checked(2).ok_or_else(bad)?;
            tail = rest;
            let sample = match flag {
                [0, 0] => None,
                [1, 0] => {
                    let (head, rest) = tail.split_at_checked(6).ok_or_else(bad)?;
                    if head[..2] != [1, 0] {
                        return Err(bad());
                    }
                    let n = u32::from_le_bytes(head[2..].try_into().unwrap()) as usize;
                    let (data, rest) = rest.split_at_checked(n).ok_or_else(bad)?;
                    tail = rest;
                    if (51..=114).contains(&slot) && !data.is_empty() {
                        // Read the installed V1.51 SOUND record, never copy a table.
                        let offset = 0x1ca0d0 + 4 * (slot - 51);
                        let row = exe.get(offset..offset + 4).ok_or_else(bad)?;
                        let rate = u16::from_le_bytes([row[2], row[3]]);
                        if row[0] > 127 || row[1] > 127 || !(4000..=48000).contains(&rate) {
                            return Err(bad());
                        }
                        Some(Sample {
                            data: data.to_vec(),
                            level: row[0].into(),
                            variation: row[1].into(),
                            rate: rate.into(),
                        })
                    } else {
                        None
                    }
                }
                _ => return Err(bad()),
            };
            if (50..=114).contains(&slot) {
                samples.push(sample)
            }
        }
        if !tail.is_empty() || samples[61].is_none() || samples[64].is_none() {
            return Err(bad());
        }
        Ok(Self {
            samples,
            random: 1,
            ..Default::default()
        })
    }
    fn start(&mut self, id: u8) -> bool {
        let id = usize::from(id);
        let Some(Some(s)) = self.samples.get(id) else {
            return false;
        };
        // Coalesce bursts of the same cue in the first 50 ms, even at 16x.
        if self
            .voices
            .iter()
            .flatten()
            .any(|v| v.id == id && v.pos < v.rate * u64::from(RATE / 20))
        {
            return false;
        }
        // Mail and direct UI feedback may preempt the oldest work sound.
        let priority = |id: usize| match id {
            60 | 64 => 2,
            59 | 61 | 63 => 1,
            _ => 0,
        };
        let free = self.voices.iter().position(Option::is_none);
        let Some(index) = free.or_else(|| {
            self.voices
                .iter()
                .enumerate()
                .filter_map(|(i, slot)| {
                    let v = slot.as_ref()?;
                    (priority(v.id) < priority(id)).then_some((
                        i,
                        priority(v.id),
                        std::cmp::Reverse(v.pos / v.rate),
                    ))
                })
                .min_by_key(|&(_, p, age)| (p, age))
                .map(|(i, _, _)| i)
        }) else {
            return false;
        };
        let mut jitter = || {
            if s.variation == 0 {
                return 0;
            }
            self.random = self.random.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.random as i32 & 0x7fffffff) % (100 * s.variation) - 50 * s.variation
        };
        let level = (s.level + jitter() / 100).clamp(0, 127);
        let rate = (s.rate + jitter() / 100) as u64;
        self.voices[index] = Some(Voice {
            id,
            pos: 0,
            rate,
            level,
        });
        true
    }
    fn mix(&mut self, out: &mut [i16], volume: u8) {
        for slot in &mut self.voices {
            let Some(v) = slot else { continue };
            let Some(sample) = &self.samples[v.id] else {
                continue;
            };
            for stereo in out.as_chunks_mut::<2>().0 {
                let Some(&raw) = sample.data.get((v.pos / u64::from(RATE)) as usize) else {
                    *slot = None;
                    break;
                };
                let value =
                    (i32::from(raw) - 128) * 256 * v.level * i32::from(volume) / (127 * 127);
                for side in stereo {
                    *side = side.saturating_add(value as i16);
                }
                v.pos += v.rate;
            }
        }
    }
}

fn sequence(root: &Path, num: u8, p: &Preferences) -> io::Result<Song> {
    let (path, index) = if num == 1 && !p.music_file.as_os_str().is_empty() {
        if !p.music_file.is_absolute() {
            return Err(io::Error::other(
                "music_file requires an absolute XMIDI file path",
            ));
        }
        (p.music_file.clone(), p.sequence)
    } else {
        (root.join(format!("DATA/SOUNDDAT/SNG/SNG_{num:04}.DAT")), 0)
    };
    Song::parse(&read(&path, 1024 * 1024)?, index)
}
pub(super) struct Mixer {
    songs: Vec<Option<Song>>,
    synth: Option<Backend>,
    effects: Effects,
    settings: AudioSettings,
    pub clock: Clock,
    pub stats: Stats,
    pub played: u64,
    pub suppressed: u64,
}

impl Mixer {
    pub fn load(root: &Path, p: &Preferences) -> Self {
        let effects = Effects::load(root).unwrap_or_else(|e| {
            eprintln!("Effects unavailable: {e}");
            Effects::default()
        });
        let synth = Backend::load(root, p);
        let songs = (1..=14)
            .map(|n| {
                sequence(root, n, p)
                    .map_err(|e| eprintln!("XMIDI track {n} unavailable: {e}"))
                    .ok()
            })
            .collect();
        Self {
            effects,
            synth,
            songs,
            settings: p.controls(),
            clock: Clock::default(),
            stats: Stats::default(),
            played: 0,
            suppressed: 0,
        }
    }
    pub fn configure(&mut self, next: AudioSettings, restart: bool) {
        if restart || next.track != self.settings.track {
            self.clock.reset();
            if let Some(s) = &mut self.synth {
                s.send(Message::Reset);
            }
        }
        if !next.effects || restart {
            self.effects.voices = Default::default();
        }
        self.settings = next;
    }
    pub fn cue(&mut self, id: u8) {
        if self.settings.effects && self.settings.fx_volume > 0 {
            if self.effects.start(id) {
                self.played += 1
            } else {
                self.suppressed += 1
            }
        }
    }
    pub fn fill(&mut self, out: &mut [i16]) {
        out.fill(0);
        let a = self.settings;
        if let (Some(s), Some(Some(song))) = (
            &mut self.synth,
            self.songs.get(usize::from(a.track.wrapping_sub(1))),
        ) {
            let mut cursor = 0;
            while cursor + 1 < out.len() {
                let n = self
                    .clock
                    .advance(song, (out.len() - cursor) / 2, |msg| s.send(msg));
                s.fill(&mut out[cursor..cursor + n * 2]);
                cursor += n * 2;
            }
            if a.music_volume != 127 {
                for v in out.iter_mut() {
                    *v = (i32::from(*v) * i32::from(a.music_volume) / 127) as i16;
                }
            }
        }
        self.effects.mix(out, a.fx_volume);
    }
}

#[cfg(test)]
impl Mixer {
    pub(super) fn using_fluid(&self) -> bool {
        matches!(self.synth, Some(Backend::Fluid(_)))
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_cues_mix_coalesce_prioritize_and_stop() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let p = Preferences {
        midi_backend: "none".into(),
        ..Preferences::default()
    };
    let mut m = Mixer::load(&root, &p);
    let sample = |id: usize| m.effects.samples[id].as_ref().unwrap();
    assert_ne!(sample(61).data, sample(64).data);
    assert_eq!((sample(61).rate, sample(64).rate), (22000, 11000));
    for id in [3, 4, 5, 22, 53, 54, 55, 57, 61, 64] {
        m.cue(id);
    }
    assert_eq!(m.played, 10);
    for id in [61, 64] {
        assert!(m.effects.voices.iter().flatten().any(|v| v.id == id));
    }
    m.cue(64);
    assert_eq!(m.suppressed, 1);
    let mut out = [0; 4096];
    m.fill(&mut out);
    assert!(out.iter().any(|&v| v != 0));
    m.configure(
        AudioSettings {
            effects: false,
            ..p.controls()
        },
        false,
    );
    m.cue(61);
    m.fill(&mut out);
    assert_eq!(out, [0; 4096]);
    assert!(m.effects.voices.iter().all(Option::is_none));
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_fire_cue_has_output_and_coalesces_adjacent_fires() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut effects = Effects::load(&root).unwrap();
    assert!(effects.start(46));
    assert!(!effects.start(46));
    let mut block = [0; 4096];
    effects.mix(&mut block, 127);
    assert!(block.iter().any(|&v| v != 0));
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_mail_cues_have_output() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    for id in [60, 64] {
        let mut effects = Effects::load(&root).unwrap();
        assert!(effects.start(id), "post cue {id}");
        let mut block = [0; 4096];
        effects.mix(&mut block, 127);
        assert!(block.iter().any(|&v| v != 0), "silent post cue {id}");
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_refusal_is_one_bounded_voice() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut effects = Effects::load(&root).unwrap();
    let sample = effects.samples[59].as_ref().unwrap();
    eprintln!(
        "Refusal: {} bytes, {} Hz, level {}, variation {}",
        sample.data.len(),
        sample.rate,
        sample.level,
        sample.variation
    );
    assert!(effects.start(59));
    assert!(!effects.start(59));
    assert_eq!(effects.voices.iter().flatten().count(), 1);
    let mut out = vec![0; RATE as usize * 4];
    effects.mix(&mut out, 127);
    assert_eq!(effects.voices.iter().flatten().count(), 0);
    let peak = out.iter().map(|s| s.unsigned_abs()).max().unwrap();
    eprintln!("Refusal peak {peak}");
    assert!((1..32767).contains(&peak));
}
