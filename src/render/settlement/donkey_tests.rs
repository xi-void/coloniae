use super::*;
use crate::{
    render::{Resolution, Surface},
    world::Direction,
};

#[test]
#[ignore = "requires German Gold game files"]
fn donkey_loads_match_gold_in_every_pose() {
    // Independent Z-list composites at (28, 32) on index 64. See
    // docs/M013_DONKEYS.md for archive slots and sample ordering.
    let expected = [
        0x37c018b8, 0xd4398be3, 0xe3a54164, 0xfdbf902c, 0xf0729b3a, 0x48cebbb6,
    ];
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut dst = Surface::new(Resolution { w: 56, h: 44 }, 64);
    for set in 0..3 {
        let gfx = Graphics::load(&root, set).unwrap();
        let flags = FlagSprites::load(&root, set).unwrap();
        let art = Workers::load(&root, &gfx, &flags).unwrap();
        let mut paint = Painter {
            color: 4, // The shield contains literal palette indices in the player colour range.
            node: Default::default(),
            dst: &mut dst,
            cues: &mut vec![],
            gfx: &gfx,
            flags: &flags,
            phase: 0,
        };
        for (direction, expected) in Direction::ALL.into_iter().zip(expected) {
            let mut crc = crc32fast::Hasher::new();
            for frame in 0..8 {
                let pose = (direction as usize, frame);
                for cargo in std::iter::once(None).chain(Material::ALL.map(Some)) {
                    paint.dst.fill(64);
                    paint.figure(&art, Job::Donkey, cargo, true, pose, (28, 32));
                    crc.update(paint.dst);
                }
            }
            assert_eq!(crc.finalize(), expected, "set {set} {direction:?}");
        }
    }
}
