//! Synthetic flat map for private scenery comparisons.
use settlers2_rs::{assets::Map, world::Node};

pub fn meadow(objects: impl Fn(Node) -> u16) -> Map {
    let mut bytes = b"WORLD_V1.0".to_vec();
    bytes.resize(2342, 0);
    bytes.extend(10001u16.to_le_bytes());
    let rect = [0, 0, 0, 0, 32, 0, 32, 0];
    bytes.extend(rect);
    for layer in 0..14 {
        bytes.extend(10000u16.to_le_bytes());
        bytes.extend(rect);
        bytes.extend([1, 0, 0, 4, 0, 0]);
        for i in 0..1024 {
            let word = objects(Node {
                x: i % 32,
                y: i / 32,
            });
            bytes.push(match layer {
                0 => 10,
                1 | 2 => 8,
                4 => word as u8,
                5 => (word >> 8) as u8,
                9 => 7,
                12 => 64,
                _ => 0,
            });
        }
    }
    bytes.push(255);
    Map::decode(&bytes).unwrap()
}
