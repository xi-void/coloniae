//! Gameplay metadata for the verified Gold installations.
use super::{invalid, Reader, Result};
use crate::world::{Ground as Kind, WorldRules};
use std::path::Path;

impl WorldRules {
    /// Headless games only need the gameplay data records.
    pub fn load(root: &Path) -> Result<Self> {
        Self::parse(&super::records(root)?)
    }

    pub(super) fn parse(exe: &[u8]) -> Result<Self> {
        use Kind::*;
        let mut grounds = [Meadow; 23];
        let mut decor_removable = [false; 55];
        let mut decor_blocks = [false; 55];
        for (i, kind) in grounds.iter_mut().enumerate() {
            *kind = match exe[0x1c9a14 + 10 * i] {
                0 => Meadow,
                1 => Savannah,
                2 => Mountain1,
                3 => Mountain2,
                4 => Snow,
                5 => Swamp,
                6 => Desert,
                7 => Water,
                8 => MountainMeadow,
                9 => Texture7,
                10 => Steppe,
                11 => Lava,
                12 => Texture17,
                13 => Texture19,
                _ => return Err(invalid("invalid ground kind")),
            };
        }
        for (i, blocks) in decor_blocks.iter_mut().enumerate() {
            let at = 0x1cc4cc + 9 * i + 5;
            let mut record = Reader(&exe[at..]);
            *blocks = match record.word()? {
                0 => false,
                1 => true,
                _ => return Err(invalid("invalid decoration blocking flag")),
            };
            decor_removable[i] = match record.word()? {
                0 => false,
                1 => true,
                _ => return Err(invalid("invalid decoration removal flag")),
            };
        }
        Ok(Self {
            decor_removable,
            grounds,
            decor_blocks,
        })
    }
}
