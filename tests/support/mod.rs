use settlers2_rs::roads::{Change, Edit, FlagId, Kind, Load, Network, RoadId};
use settlers2_rs::world::{Direction, Node};

pub const SEED: u32 = 0x5e771e;
pub struct Stream(pub u32);
impl Stream {
    pub fn next(&mut self) -> usize {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as usize
    }
}

pub struct Grid {
    pub ids: Vec<FlagId>,
    pub edges: Vec<(usize, usize, RoadId, u32)>,
    pub queue: Vec<u32>,
    pub load: Load,
}

// All grid edges are real two-step paths. Leave a cut between the two halves.
pub fn grid(net: &mut Network, side: usize) -> Grid {
    let mut random = Stream(SEED);
    let mut ids = Vec::new();
    let mut edges = Vec::new();
    let mut queue = Vec::new();
    let mut load = Load::default();
    for i in 0..side * side {
        let (x, y) = (i % side, i / side);
        let point = Node {
            x: (2 * x + y) as i32,
            y: (2 * y) as i32,
        };
        let Ok(Change::Placed(id)) = net.apply(0, Edit::Place(point)) else {
            panic!("place {i}")
        };
        ids.push(id);
        let count = (random.next() % 9) as u8;
        load.waiting(id, count).unwrap();
        queue.push(if count <= 4 { 0 } else { u32::from(count) - 3 });
    }
    for (i, &id) in ids.iter().enumerate() {
        let (x, y) = (i % side, i / side);
        let down = y + 1 < side && y + 1 != side / 2;
        for (ok, d, other) in [
            (x + 1 < side, Direction::East, i + 1),
            (down, Direction::SouthEast, i + side),
        ] {
            if !ok {
                continue;
            }
            net.apply(0, Edit::Begin(id, Kind::Land)).unwrap();
            net.apply(0, Edit::Step(d)).unwrap();
            let Ok(Change::Built { road, to }) = net.apply(0, Edit::Step(d)) else {
                panic!("join {i}")
            };
            assert_eq!(to, ids[other]);
            let cost = (random.next() % 17) as u8;
            load.busy(road, cost);
            edges.push((i, other, road, 2 + u32::from(cost)));
        }
    }
    Grid {
        ids,
        edges,
        queue,
        load,
    }
}
