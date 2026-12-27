//! Pack roles are derived from object identities, never the reverse.
use crate::world::vegetation::{decode, Group, Plant, Stage, DECOR, FADING, FIELDS, TREES};

pub(crate) struct Role {
    pub name: String,
    pub group: Group,
    pub word: u16,
    pub count: usize,
    step: u16,
}

impl Role {
    pub fn objects(&self) -> impl Iterator<Item = u16> + '_ {
        (0..self.count).map(|i| self.word + i as u16 * self.step)
    }
    pub fn animated(&self) -> bool {
        self.count == 8
    }
}

pub(crate) fn roles() -> impl Iterator<Item = Role> {
    let single = |p: Plant| Role {
        name: p.name.into(),
        group: p.group,
        word: p.base,
        count: 1,
        step: 1,
    };
    TREES
        .into_iter()
        .flat_map(move |p| {
            [
                ("growing", 0, 3, 16),
                ("mature", 48, 8, 1),
                ("falling", 8, 4, 16),
            ]
            .map(|(suffix, offset, count, step)| Role {
                name: format!("{}.{suffix}", p.name),
                word: p.base + offset,
                count,
                step,
                group: p.group,
            })
        })
        // MAP_0_Z supplies only the eight standing pineapple frames.
        .filter(|role| role.word & 0xffc0 != TREES[5].base || role.animated())
        .chain(DECOR.iter().copied().chain(FADING).map(single))
        .chain(FIELDS.map(|p| Role {
            count: 4,
            ..single(p)
        }))
}

/// Eight poses in just over two seconds, offset at each canonical node.
/// Growth, grain and felling are strictly event driven.
pub(super) fn cell(object: u16, phase: u8, hash: u32) -> Option<(u16, usize)> {
    let (p, stage) = decode(object)?;
    Some(match stage {
        Stage::Mature(start) => (
            p.base + 48,
            usize::from(start.wrapping_add(phase).wrapping_add((hash >> 24) as u8) & 7),
        ),
        Stage::Growing(n) | Stage::Field(n) => (p.base, usize::from(n)),
        Stage::Falling(n) => (p.base + 8, usize::from(n)),
        Stage::Static => (p.base, 0),
    })
}
