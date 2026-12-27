//! Greenland object vocabulary shared with map tools. These describe existing
//! WLD words, never which trees a worker may plant or cut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Group {
    Trees,
    Fungi,
    Deadwood,
    Flowers,
    Bushes,
    Cacti,
    Reeds,
    Grasses,
    Grain,
}
use Group::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Plant {
    /// Canonical object word without phase, growth or fade timer.
    pub base: u16,
    pub group: Group,
    pub name: &'static str,
}

const fn plant(base: u16, group: Group, name: &'static str) -> Plant {
    Plant { base, group, name }
}

/// In editor kind order, independent of the order of the icon numbers.
pub const TREES: [Plant; 9] = [
    plant(0xc400, Trees, "pine"),
    plant(0xc440, Trees, "birch"),
    plant(0xc480, Trees, "oak"),
    plant(0xc4c0, Trees, "palm1"),
    plant(0xc500, Trees, "palm2"),
    plant(0xc540, Trees, "pineapple"),
    plant(0xc580, Trees, "cypress"),
    plant(0xc5c0, Trees, "cherry"),
    plant(0xc600, Trees, "fir"),
];

pub const DECOR: &[Plant] = &[
    plant(0xc800, Fungi, "porcini"),
    plant(0xc801, Fungi, "toadstool"),
    plant(0xc805, Deadwood, "log"),
    plant(0xc806, Deadwood, "snag"),
    plant(0xc809, Flowers, "wildflowers"),
    plant(0xc80a, Bushes, "bush"),
    plant(0xc80c, Cacti, "cactus"),
    plant(0xc80d, Cacti, "prickly_pear"),
    plant(0xc80e, Reeds, "cattails"),
    plant(0xc80f, Grasses, "grass"),
    plant(0xc810, Bushes, "berry_bush"),
    plant(0xc811, Bushes, "flowering_bush"),
    plant(0xc812, Bushes, "small_bush"),
    plant(0xc813, Reeds, "reeds"),
    plant(0xc814, Reeds, "short_reeds"),
    plant(0xc81f, Deadwood, "dead_tree"),
    plant(0xc820, Deadwood, "twisted_tree"),
    plant(0xc822, Fungi, "brown_caps"),
    plant(0xc828, Grasses, "alpine_grass"),
    plant(0xc829, Flowers, "blue_flowers"),
    plant(0xc82a, Grasses, "dry_grass"),
];

pub const FIELDS: [Plant; 2] = [
    plant(0xd000, Grain, "grain1"),
    plant(0xd100, Grain, "grain2"),
];
pub const FADING: [Plant; 3] = [
    plant(0xd41f, Deadwood, "stump"),
    plant(0xd424, Grain, "stubble1"),
    plant(0xd429, Grain, "stubble2"),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    Growing(u8),
    Mature(u8),
    Falling(u8),
    Field(u8),
    Static,
}

pub fn decode(word: u16) -> Option<(Plant, Stage)> {
    let low = word as u8;
    match word & 0xfc00 {
        0xc400 => {
            let species = *TREES.get(usize::from((word >> 6) & 15))?;
            let n = (low >> 4) & 3;
            let stage = if low & 8 != 0 {
                Stage::Falling(n)
            } else if n == 3 {
                Stage::Mature(low & 7)
            } else {
                Stage::Growing(n)
            };
            Some((species, stage))
        }
        0xc800 => DECOR
            .iter()
            .find(|p| p.base as u8 == low)
            .map(|p| (*p, Stage::Static)),
        0xd000 if low & 7 < 4 => Some((
            *FIELDS.get(usize::from((word >> 8) & 3))?,
            Stage::Field(low & 7),
        )),
        0xd400 => FADING
            .iter()
            .find(|p| p.base as u8 == low & 127)
            .map(|p| (*p, Stage::Static)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_words_and_fade_timers() {
        for (i, p) in TREES.into_iter().enumerate() {
            assert_eq!(p.base, 0xc400 + 64 * i as u16);
            for phase in 0..8 {
                for n in 0..4 {
                    let word = p.base | u16::from(n << 4 | phase);
                    let stage = if n == 3 {
                        Stage::Mature(phase)
                    } else {
                        Stage::Growing(n)
                    };
                    assert_eq!(decode(word), Some((p, stage)));
                    assert_eq!(decode(word | 8), Some((p, Stage::Falling(n))));
                }
            }
        }
        assert_eq!(decode(0xc4b7).unwrap().0.name, "oak");
        assert_eq!(decode(0xc5f0).unwrap().0.name, "cherry");
        for timer in 0..8 {
            for p in FADING {
                assert_eq!(decode(p.base | timer << 7), Some((p, Stage::Static)));
            }
        }
        for word in [
            0xc670, 0xc804, 0xc807, 0xc80b, 0xc815, 0xc825, 0xcc01, 0xd200, 0xd004, 0xd7af, 0xd7b0,
        ] {
            assert_eq!(decode(word), None);
        }
    }
}
