//! Translate the installed Miles timbres and live XMIDI events into two-operator
//! voices. Nothing about the bank, oscillator or voice policy enters gameplay.
use super::{read, xmi::Message, RATE};
use oplon::{ChannelPatch, OpPatch, Opl2};
use std::path::Path;

#[derive(Clone, Copy)]
struct Timbre {
    transpose: i8,
    patch: ChannelPatch,
}

fn operator(bytes: &[u8]) -> OpPatch {
    let flags = bytes[0];
    OpPatch {
        mul: flags & 15,
        ksr: flags & 16 != 0,
        sustaining: flags & 32 != 0,
        vib: flags & 64 != 0,
        am: flags & 128 != 0,
        ksl: bytes[1] >> 6,
        tl: bytes[1] & 63,
        attack: bytes[2] >> 4,
        decay: bytes[2] & 15,
        sustain: bytes[3] >> 4,
        release: bytes[3] & 15,
        waveform: bytes[4] & 7,
    }
}

struct Bank(Vec<(u16, Timbre)>);
impl Bank {
    fn parse(bytes: &[u8]) -> Option<Self> {
        let mut entries = Vec::new();
        let mut index = 0;
        let mut first = bytes.len();
        while bytes.get(index..index + 2)? != [255, 255] {
            let item = bytes.get(index..index + 6)?;
            if item[0] > 127 || item[1] > 127 || entries.len() >= 16384 {
                return None;
            }
            let key = u16::from_le_bytes([item[0], item[1]]);
            let offset = u32::from_le_bytes(item[2..].try_into().ok()?) as usize;
            first = first.min(offset);
            let record = bytes.get(offset..offset.checked_add(14)?)?;
            if record[..2] != [14, 0] {
                return None;
            }
            entries.push((
                key,
                Timbre {
                    transpose: record[2] as i8,
                    patch: ChannelPatch {
                        modulator: operator(&record[3..8]),
                        carrier: operator(&record[9..]),
                        additive: record[8] & 1 != 0,
                        feedback: (record[8] >> 1) & 7,
                    },
                },
            ));
            index += 6;
        }
        entries.sort_unstable_by_key(|e| e.0);
        if index + 2 > first || entries.is_empty() || entries.windows(2).any(|w| w[0].0 == w[1].0) {
            return None;
        }
        Some(Self(entries))
    }
    fn lookup(&self, bank: u8, patch: u8) -> Option<Timbre> {
        let id = u16::from_le_bytes([patch, bank]);
        self.0
            .binary_search_by_key(&id, |e| e.0)
            .ok()
            .map(|i| self.0[i].1)
    }
}

#[derive(Clone, Copy)]
struct Channel {
    bank: u8,
    program: u8,
    volume: u8,
    expression: u8,
    pan: u8,
    bend: u16,
    pedal: bool,
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            bank: 0,
            program: 0,
            volume: 100,
            expression: 127,
            pan: 64,
            bend: 8192,
            pedal: false,
        }
    }
}
#[derive(Clone, Copy)]
struct Voice {
    ch: u8,
    key: u8,
    velocity: u8,
    timbre: Timbre,
    age: u64,
    held: bool,
}
pub(super) struct Fm {
    bank: Bank,
    stereo: bool,
    chip: Opl2,
    channels: [Channel; 16],
    voices: [Option<Voice>; 18],
    age: u64,
}
impl Fm {
    pub fn open(root: &Path, stereo: bool) -> Result<Self, String> {
        let path = root.join(if stereo {
            "DRIVERS/SETT_SND.OPL"
        } else {
            "DRIVERS/SETT_SND.AD"
        });
        let data = read(&path, 1 << 20).map_err(|e| format!("{}: {e}", path.display()))?;
        let bank = Bank::parse(&data)
            .ok_or_else(|| format!("Invalid Miles instrument bank {}", path.display()))?;
        let mut chip = Opl2::new(RATE);
        chip.set_opl3_enabled(stereo);
        Ok(Self {
            bank,
            chip,
            stereo,
            channels: [Channel::default(); 16],
            voices: [None; 18],
            age: 0,
        })
    }
    fn refresh(&mut self, i: usize, v: Voice) {
        let c = self.channels[v.ch as usize];
        let mut patch = v.timbre.patch;
        // One OPL TL step is 0.75 dB. Scale both operators only for additive patches.
        let level =
            f64::from(v.velocity) * f64::from(c.volume) * f64::from(c.expression) / 127f64.powi(3);
        let attenuation = (-20.0 * level.log10() / 0.75).round().clamp(0., 63.) as u8;
        patch.carrier.tl = (patch.carrier.tl + attenuation).min(63);
        if patch.additive {
            patch.modulator.tl = (patch.modulator.tl + attenuation).min(63);
        }
        self.chip.set_patch(i, &patch);
        self.chip
            .set_pan(i, !self.stereo || c.pan < 96, !self.stereo || c.pan >= 32);
        let base = if v.ch == 9 { 0.0 } else { f64::from(v.key) };
        let note = base + f64::from(v.timbre.transpose) + (f64::from(c.bend) - 8192.) / 4096.;
        let hz = 440. * ((note - 69.) / 12.).exp2();
        let mut f = hz * 1048576. / f64::from(self.chip.native_rate());
        let mut block = 0;
        while f > 1023. && block < 7 {
            f *= 0.5;
            block += 1;
        }
        self.chip
            .set_frequency(i, f.round().min(1023.) as u16, block);
    }
    fn start(&mut self, ch: u8, key: u8, velocity: u8) {
        let c = self.channels[ch as usize];
        let drum = ch == 9;
        let patch = if drum {
            self.bank.lookup(127, key)
        } else {
            self.bank.lookup(c.bank, c.program)
        };
        let Some(timbre) = patch else { return };
        // Rearticulate a repeated key. Prefer a silent slot, release tail,
        // sustained key and finally the oldest still-held note, in that order.
        let slots = &self.voices[..self.chip.channel_count()];
        let i = slots
            .iter()
            .enumerate()
            .min_by_key(|(i, slot)| match slot {
                Some(v) if (v.ch, v.key) == (ch, key) => (0, 0),
                None if self.chip.channel_is_silent(*i) => (1, 0),
                None => (2, 0),
                Some(v) => (if v.held { 4 } else { 3 }, v.age),
            })
            .unwrap()
            .0;
        self.age += 1;
        let voice = Voice {
            ch,
            key,
            velocity,
            timbre,
            age: self.age,
            held: true,
        };
        self.chip.key_off(i);
        self.refresh(i, voice);
        self.chip.key_on(i);
        self.voices[i] = Some(voice);
    }
    pub fn send(&mut self, msg: Message) {
        use Message::*;
        let ch = match msg {
            Reset => {
                self.chip = Opl2::new(RATE);
                self.chip.set_opl3_enabled(self.stereo);
                self.voices.fill(None);
                self.channels.fill(Channel::default());
                self.age = 0;
                return;
            }
            Note(ch, k, v) if v != 0 => return self.start(ch, k, v),
            Program(ch, p) => {
                self.channels[ch as usize].program = p;
                return;
            }
            Pitch(ch, v) => {
                self.channels[ch as usize].bend = v;
                ch
            }
            Controller(ch, n, v) => {
                let c = &mut self.channels[ch as usize];
                match n {
                    0 => {
                        c.bank = v;
                        return;
                    }
                    7 => c.volume = v,
                    10 => c.pan = v,
                    11 => c.expression = v,
                    64 => c.pedal = v >= 64,
                    121 => {
                        *c = Channel {
                            bank: c.bank,
                            program: c.program,
                            volume: c.volume,
                            ..Channel::default()
                        }
                    }
                    123 => {}
                    _ => return,
                }
                ch
            }
            Off(ch, _) | Note(ch, _, _) => ch,
        };
        for i in 0..self.chip.channel_count() {
            let Some(mut v) = self.voices[i].filter(|v| v.ch == ch) else {
                continue;
            };
            match msg {
                Off(_, key) | Note(_, key, _) if key != v.key => continue,
                Off(..) | Note(..) | Controller(_, 123, _) => v.held = false,
                _ => self.refresh(i, v),
            }
            if !v.held && !self.channels[ch as usize].pedal {
                self.chip.key_off(i);
                self.voices[i] = None;
            } else {
                self.voices[i] = Some(v);
            }
        }
    }
    pub fn fill(&mut self, out: &mut [i16]) {
        let limit = |n: i32| n.clamp(i16::MIN.into(), i16::MAX.into()) as i16;
        for frame in out.as_chunks_mut::<2>().0 {
            let (left, right) = self.chip.render_frame();
            *frame = [limit(left), limit(right)];
        }
    }
}

#[test]
fn timbre_offsets_and_terminator_are_bounded() {
    for invalid in [
        &[][..],
        &[255, 255],
        &[0, 0, 0, 0, 0, 0, 255, 255],
        &[0, 0, 255, 255, 255, 255, 255, 255],
    ] {
        assert!(Bank::parse(invalid).is_none());
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_timbre_index_distinguishes_drums() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    for stereo in [true, false] {
        let fm = Fm::open(&root, stereo).unwrap();
        assert_eq!(fm.chip.channel_count(), if stereo { 18 } else { 9 });
        assert_eq!(fm.bank.0.len(), 181);
        assert!((0..128).all(|p| fm.bank.lookup(0, p).unwrap().transpose == 0));
        assert_eq!(
            (0..128)
                .filter(|k| fm.bank.lookup(127, *k).is_some())
                .count(),
            53
        );
    }
}
