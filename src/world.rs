//! WORLD byte planes and the six-way CURSOR::Move geometry.
//! Coordinates can be unwrapped while drawing. Only data access wraps.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Node {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Direction {
    East,
    SouthEast,
    SouthWest,
    West,
    NorthWest,
    NorthEast,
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
}

impl World {
    pub fn new(width: u16, height: u16) -> Option<Self> {
        if !(1..=256).contains(&width) || !(2..=256).contains(&height) || height & 1 != 0 {
            return None;
        }
        let area = usize::from(width) * usize::from(height);
        Some(Self {
            width: width.into(),
            height: height.into(),
            planes: std::array::from_fn(|_| vec![0; area]),
        })
    }

    pub fn width(&self) -> i32 {
        self.width
    }
    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn wrap(&self, n: Node) -> Node {
        Node {
            x: n.x.rem_euclid(self.width),
            y: n.y.rem_euclid(self.height),
        }
    }

    pub fn neighbour(&self, n: Node, d: Direction) -> Node {
        self.wrap(self.wrap(n).adjacent(d))
    }

    pub fn plane(&self, layer: Layer) -> &[u8] {
        &self.planes[layer as usize]
    }
    pub(crate) fn plane_mut(&mut self, layer: Layer) -> &mut [u8] {
        &mut self.planes[layer as usize]
    }
    pub fn get(&self, layer: Layer, node: Node) -> u8 {
        let n = self.wrap(node);
        self.plane(layer)[(n.y * self.width + n.x) as usize]
    }
    pub fn elevation(&self, node: Node) -> u8 {
        self.get(Layer::Height, node) & 0x7f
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
