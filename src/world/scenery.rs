//! Static map decorations shared with art and map tools. The editor's
//! landscape groups don't describe blocking, removability or yield.
use super::SMALL_STONES;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Group {
    Pebbles,
    Stones,
    Skeletons,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Decoration {
    pub word: u16,
    pub group: Group,
    /// Texture-set independent role, without the biome prefix.
    pub role: &'static str,
}

const fn decor(word: u16, group: Group, role: &'static str) -> Decoration {
    Decoration { word, group, role }
}

use Group::*;
pub const DECOR: [Decoration; 11] = [
    decor(0xc825, Pebbles, "pebbles.large"),
    decor(0xc826, Pebbles, "pebbles.medium"),
    decor(0xc827, Pebbles, "pebbles.small"),
    decor(0xc802, Stones, "stone.small"),
    decor(SMALL_STONES, Stones, "stone.chips"),
    decor(0xc804, Stones, "stone.pair"),
    decor(0xc823, Stones, "stone.moss"),
    decor(0xc824, Stones, "stone.flowers"),
    decor(0xc80b, Stones, "stone.coastal"),
    decor(0xc807, Skeletons, "skeleton.large"),
    decor(0xc808, Skeletons, "skeleton.small"),
];

/// Gold dispatches by object class, then by the low byte (DECOR_KIND).
pub fn decode(word: u16) -> Option<Decoration> {
    if word & 0xfc00 != 0xc800 {
        return None;
    }
    DECOR.iter().copied().find(|d| d.word as u8 == word as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_scoped_decorations_and_no_fade_timers() {
        for d in DECOR {
            for bits in 0..4 {
                let word = d.word | (bits << 8);
                assert_eq!(decode(word), Some(d));
                assert_eq!(super::super::vegetation::decode(word), None);
            }
        }
        for word in [
            0xc815, 0xc821, 0xc832, 0xcc03, 0xcd06, 0xd407, 0xd42f, 0xd430, 0xd7af, 0xd7b0, 0xdc00,
            0xe000,
        ] {
            assert_eq!(decode(word), None);
        }
    }
}
