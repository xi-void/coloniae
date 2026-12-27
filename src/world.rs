//! WORLD byte planes and the six-way CURSOR::Move geometry.
//! Coordinates can be unwrapped while drawing. Only data access wraps.

mod query;
pub mod scenery;
pub mod vegetation;
pub use query::{Edge, Flag, Ground, Queries, Road, Site, Size, Terrain, WorldRules};

/// Gold OBJ_DECOR | 3. Inert scenery, including stones left after a miss.
pub(crate) const SMALL_STONES: u16 = 0xc803;

/// Temporary Gold static objects. The low bits are row visits left,
/// including a visible zero stage before the next transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Remains {
    Fire { large: bool, visits: u8 },
    Ashes { large: bool, visits: u8 },
}
impl Remains {
    pub fn ignite(size: Size) -> Self {
        Self::Fire {
            large: matches!(size, Size::Medium | Size::Large),
            visits: 5,
        }
    }

    pub fn read(word: u16) -> Option<Self> {
        let large = word & 0x100 != 0;
        let visits = (word & 31) as u8;
        match word & 0xfc00 {
            0xdc00 => Some(Self::Fire { large, visits }),
            0xe000 => Some(Self::Ashes { large, visits }),
            _ => None,
        }
    }

    pub fn word(self) -> u16 {
        let (base, large, visits) = match self {
            Self::Fire { large, visits } => (0xdc00, large, visits),
            Self::Ashes { large, visits } => (0xe000, large, visits),
        };
        base | (u16::from(large) << 8) | u16::from(visits)
    }

    pub fn next(self) -> Option<Self> {
        match self {
            Self::Fire { large, visits: 0 } => Some(Self::Ashes { large, visits: 2 }),
            Self::Ashes { visits: 0, .. } => None,
            Self::Fire { large, visits } => Some(Self::Fire {
                large,
                visits: visits - 1,
            }),
            Self::Ashes { large, visits } => Some(Self::Ashes {
                large,
                visits: visits - 1,
            }),
        }
    }
}

#[derive(
    serde::Serialize,
    serde::Deserialize,
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
)]
pub struct Node {
    pub x: i32,
    pub y: i32,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Direction {
    East,
    SouthEast,
    SouthWest,
    West,
    NorthWest,
    NorthEast,
}

impl Direction {
    pub const ALL: [Self; 6] = [
        Self::East,
        Self::SouthEast,
        Self::SouthWest,
        Self::West,
        Self::NorthWest,
        Self::NorthEast,
    ];
    pub fn opposite(self) -> Self {
        Self::ALL[(self as usize + 3) % 6]
    }
}

impl Node {
    pub fn adjacent(self, direction: Direction) -> Self {
        use Direction::*;
        let parity = self.y & 1;
        let (dx, dy) = match direction {
            East => (1, 0),
            SouthEast => (parity, 1),
            SouthWest => (parity - 1, 1),
            West => (-1, 0),
            NorthWest => (parity - 1, -1),
            NorthEast => (parity, -1),
        };
        Self {
            x: self.x + dx,
            y: self.y + dy,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Layer {
    Height,
    Lower,
    Right,
    Roads,
    ObjectLow,
    ObjectHigh,
    FigureLow,
    FigureHigh,
    Sites,
    Owner,
    Territory,
    Resources,
    Light,
    Scratch,
    Continent,
}

const LAYERS: usize = Layer::Continent as usize + 1;
pub(crate) const STORED: [Layer; LAYERS - 1] = {
    use Layer::*;
    [
        Height, Lower, Right, Roads, ObjectLow, ObjectHigh, FigureLow, FigureHigh, Sites, Owner,
        Territory, Resources, Light, Continent,
    ]
};

pub struct World {
    width: i32,
    height: i32,
    planes: [Vec<u8>; LAYERS],
    walk_regions: Option<query::WalkRegions>,
    pub(crate) animals: Vec<(Node, u8)>,
}

impl World {
    pub fn new(width: u16, height: u16) -> Option<Self> {
        if !(1..=256).contains(&width) || !(2..=256).contains(&height) || height & 1 != 0 {
            return None;
        }
        let area = usize::from(width) * usize::from(height);
        let mut planes = std::array::from_fn(|_| vec![0; area]);
        planes[Layer::Owner as usize].fill(7);
        Some(Self {
            width: width.into(),
            height: height.into(),
            planes,
            walk_regions: None,
            animals: Vec::new(),
        })
    }

    /// Explicit test scenario setup only. Imported ownership remains the default.
    pub fn with_fixture_owner(mut self, player: u8) -> Option<Self> {
        if player >= 7 {
            return None;
        }
        for owner in self.plane_mut(Layer::Owner) {
            if *owner & 7 == 7 {
                *owner = (*owner & !7) | player;
            }
        }
        Some(self)
    }

    pub fn width(&self) -> i32 {
        self.width
    }
    pub fn height(&self) -> i32 {
        self.height
    }

    #[inline]
    pub fn wrap(&self, n: Node) -> Node {
        if (n.x as u32) < self.width as u32 && (n.y as u32) < self.height as u32 {
            return n;
        }
        Node {
            x: n.x.rem_euclid(self.width),
            y: n.y.rem_euclid(self.height),
        }
    }

    /// Gold wraps figure-layer addresses, including the off-sheet WLD
    /// starts in GREEN and SASIA. Pre-M017.4b.2 saves used only in-bounds
    /// records and omitted the scripted kind-zero animals.
    pub(crate) fn animal_starts(&self, legacy: bool) -> impl Iterator<Item = (Node, u8)> + '_ {
        self.animals.iter().filter_map(move |&(at, kind)| {
            let node = self.wrap(at);
            (!legacy || (at == node && kind != 0)).then_some((node, kind))
        })
    }

    pub fn neighbour(&self, n: Node, d: Direction) -> Node {
        self.wrap(self.wrap(n).adjacent(d))
    }

    pub fn plane(&self, layer: Layer) -> &[u8] {
        &self.planes[layer as usize]
    }
    pub(crate) fn plane_mut(&mut self, layer: Layer) -> &mut [u8] {
        if matches!(layer, Layer::Lower | Layer::Right) {
            self.walk_regions = None;
        }
        &mut self.planes[layer as usize]
    }
    pub fn get(&self, layer: Layer, node: Node) -> u8 {
        let n = self.wrap(node);
        self.plane(layer)[(n.y * self.width + n.x) as usize]
    }
    pub fn elevation(&self, node: Node) -> u8 {
        self.get(Layer::Height, node) & 0x7f
    }
    /// Temporary figure occupancy, independent of elevation and the site's road bit.
    pub fn blocked(&self, node: Node) -> bool {
        self.get(Layer::Height, node) & 0x80 != 0
    }

    pub fn owner(&self, node: Node) -> Option<u8> {
        let id = self.get(Layer::Owner, node) & 7;
        (id != 7).then_some(id)
    }

    pub fn border(&self, node: Node) -> bool {
        self.get(Layer::Right, node) & 0x80 != 0
    }

    pub fn harbor(&self, node: Node) -> bool {
        self.get(Layer::Lower, node) & 0x40 != 0
    }

    pub fn mountain_road(&self, node: Node) -> bool {
        self.get(Layer::Right, node) & 0x40 != 0
    }

    pub fn slope(&self, node: Node) -> u8 {
        let height = self.elevation(node);
        Direction::ALL
            .into_iter()
            .map(|d| height.abs_diff(self.elevation(self.neighbour(node, d))))
            .max()
            .unwrap()
    }

    /// Clockwise. Slot d is the wedge immediately before direction d.
    pub fn triangles(&self, node: Node) -> [u8; 6] {
        use Direction::*;
        let nw = self.neighbour(node, NorthWest);
        [
            self.get(Layer::Lower, self.neighbour(node, NorthEast)),
            self.get(Layer::Right, node),
            self.get(Layer::Lower, node),
            self.get(Layer::Right, self.neighbour(node, West)),
            self.get(Layer::Lower, nw),
            self.get(Layer::Right, nw),
        ]
        .map(|v| v & 0x3f)
    }

    pub fn object(&self, node: Node) -> u16 {
        u16::from_le_bytes([
            self.get(Layer::ObjectLow, node),
            self.get(Layer::ObjectHigh, node),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Direction::*;

    #[test]
    fn direction_order_parity_and_seams() {
        let w = World::new(8, 6).unwrap();
        let dirs = [East, SouthEast, SouthWest, West, NorthWest, NorthEast];
        for (start, expected) in [
            (
                Node { x: 0, y: 0 },
                [(1, 0), (0, 1), (7, 1), (7, 0), (7, 5), (0, 5)],
            ),
            (
                Node { x: 7, y: 5 },
                [(0, 5), (0, 0), (7, 0), (6, 5), (7, 4), (0, 4)],
            ),
        ] {
            for (i, d) in dirs.iter().enumerate() {
                let dest = w.neighbour(start, *d);
                assert_eq!(*d as usize, i);
                assert_eq!((dest.x, dest.y), expected[i]);
                assert_eq!(w.neighbour(dest, dirs[(i + 3) % 6]), start);
            }
        }
        assert_eq!(w.wrap(Node { x: -17, y: 12 }), Node { x: 7, y: 0 });
    }

    #[test]
    fn wrapping_preserves_canonical_and_distant_coordinates() {
        let w = World::new(13, 10).unwrap();
        let coords = [i32::MIN, -257, -1, 0, 1, 9, 10, 12, 13, 256, i32::MAX];
        for x in coords {
            for y in coords {
                let n = Node { x, y };
                let expected = Node {
                    x: x.rem_euclid(w.width()),
                    y: y.rem_euclid(w.height()),
                };
                assert_eq!(w.wrap(n), expected);
                for d in Direction::ALL {
                    assert_eq!(w.neighbour(n, d), w.wrap(expected.adjacent(d)));
                }
            }
        }
    }

    #[test]
    fn row_major_flags_and_split_words() {
        let mut w = World::new(4, 2).unwrap();
        w.plane_mut(Layer::Height)[5] = 0x8c;
        w.plane_mut(Layer::ObjectLow)[5] = 0x33;
        w.plane_mut(Layer::ObjectHigh)[5] = 0xc4;
        let n = Node { x: 1, y: 1 };
        assert_eq!(w.elevation(n), 12);
        assert_eq!(w.get(Layer::Height, n), 0x8c);
        assert_eq!(w.object(n), 0xc433);
        assert_eq!(w.plane(Layer::Continent), &[0; 8]);
        assert!(World::new(32, 3).is_none());
        assert!(World::new(0, 32).is_none());
        assert_eq!(
            World::new(256, 256).unwrap().plane(Layer::Light).len(),
            65536
        );
    }
}

#[cfg(test)]
mod query_tests;

/// Temporary casualties share the static fading class with felled trees and stubble.
pub(crate) fn bones(word: u16) -> bool {
    word & 0xfc00 == 0xd400 && matches!(word & 127, 47 | 48)
}
