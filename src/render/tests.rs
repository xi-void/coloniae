//! Only expectations and test geometry live here. Load art and the optional
//! private occupation reproduction from the caller's read-only paths.
use super::*;
use crate::{
    assets::Map,
    logistics::{GoldStart, Stock},
    sim::{replay::save::Save, Pacer, TICK},
};
use std::path::PathBuf;

fn root() -> PathBuf {
    std::env::var_os("S2_DATA").unwrap().into()
}

#[test]
#[ignore = "requires German Gold game files"]
fn paired_smoke_flames_and_ash_art_for_every_terrain_set() {
    let n = Node { x: 4, y: 7 };
    let size = Resolution::VGA;
    let (x, y) = size.center();
    for set in 0..3 {
        let gfx = Graphics::load(&root(), set).unwrap();
        let mut actual = Surface::new(size, 0);
        let mut expected = Surface::new(size, 0);
        for (large, fire, ash) in [(false, 2500, 2524), (true, 2508, 2525)] {
            let mut cues = 0;
            for phase in 0..8 {
                actual.fill(57);
                expected.fill(57);
                let stage = Remains::Fire { large, visits: 5 };
                let cue = draw_remains(&mut actual, &gfx, n, stage, phase, (x, y));
                // 5 remaining + 3*4 + 2*7 = 31. Phase one starts the loop.
                let slot = fire + usize::from((phase + 7) & 7);
                assert_eq!(cue, phase == 1);
                cues += u8::from(cue);
                let shadow = gfx.shape(slot + 30).unwrap();
                assert!(shadow.spans.iter().all(|s| s.pixels.is_empty()));
                blit(&mut expected, shadow, x, y, &gfx.fire_smoke);
                blit(&mut expected, gfx.shape(slot).unwrap(), x, y, &gfx.shadow);
                assert!(expected == actual && actual.iter().any(|&v| v != 57));
            }
            assert_eq!(cues, 1);
            expected.fill(57);
            blit(&mut expected, gfx.shape(ash).unwrap(), x, y, &gfx.shadow);
            for visits in 0..=2 {
                actual.fill(57);
                assert!(!draw_remains(
                    &mut actual,
                    &gfx,
                    n,
                    Remains::Ashes { large, visits },
                    3,
                    (x, y)
                ));
                assert!(actual == expected);
            }
        }
    }
}

#[test]
#[ignore = "requires German Gold and S2_SOLDIER_SAVE pointing to a private copy"]
fn fortress_occupation_matches_across_playback_speeds_and_reload() {
    let Some(path) = std::env::var_os("S2_SOLDIER_SAVE") else {
        eprintln!("Private fortress fixture unavailable. Set S2_SOLDIER_SAVE to a temporary copy.");
        return;
    };
    let root = root();
    let load = || Save::read(std::path::Path::new(&path)).unwrap();
    let save = load();
    assert_eq!(save.tick(), 24570);
    let mut map = Map::load(&root.join(save.map())).unwrap();
    let gfx = Graphics::load(&root, map.set).unwrap();
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let art = Workers::load(&root, &gfx, &flags).unwrap();
    let spec = save.mission_base(&root).unwrap().unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let base = Replay::mission(&mut map.world, gfx.rules(), spec, stock, 1234).unwrap();
    let posts = [Node { x: 18, y: 57 }, Node { x: 25, y: 79 }];
    let edge = Node { x: 19, y: 58 };
    let mut reference = None;
    let size = Resolution::ALL[3];
    let mut frames = Vec::new();
    for speed in [1, 2, 4] {
        let mut run = load().resume(&base).unwrap();
        let mut clock = Pacer::default();
        let camera = Camera::at_site(run.world(), run.network(), edge);
        let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
        let mut sample = Surface::new(size, 0);
        let mut cues = Vec::new();
        let c = run.campaign().unwrap();
        assert_eq!(c.reinforcements().count(), 12);
        let inside = |r: &Replay| {
            let l = r.logistics().unwrap();
            posts.map(|n| l.garrison_inside(l.building_at(n).unwrap(), r.campaign()))
        };
        assert_eq!(posts.map(|n| c.reserves(n)), [2, 2]);
        assert_eq!(inside(&run), [3, 3]);
        for _ in 0..192 / speed {
            for _ in 0..clock.advance(TICK * speed) {
                run.step();
                let elapsed = run.simulation().ticks() - save.tick();
                if elapsed == 9 {
                    let bytes = Save::capture(&run, save.map(), save.scenario())
                        .unwrap()
                        .encode()
                        .unwrap();
                    let copy = Save::decode(&bytes).unwrap().resume(&base).unwrap();
                    assert!(copy.checkpoint() == run.checkpoint());
                    run = copy;
                }
                if elapsed == 1 || elapsed == 9 {
                    assert_eq!(inside(&run), [4, 4]);
                }
                if elapsed <= 16 {
                    let c = run.campaign().unwrap();
                    let (_, _, _, m) = c
                        .posts()
                        .arrivals(run.world())
                        .find(|a| a.0 == edge)
                        .unwrap();
                    assert_eq!(m.from, Node { x: 20, y: 58 });
                    assert_eq!(m.remaining, ((16 - elapsed) * 16) as u8);
                    let paint = settlement::Painter {
                        color: 0,
                        node: edge,
                        cues: &mut cues,
                        dst: &mut sample,
                        gfx: &gfx,
                        flags: &flags,
                        phase: run.simulation().animation(),
                    };
                    let (dx, _) = paint.step_position(
                        run.network(),
                        run.logistics().unwrap(),
                        &art,
                        m,
                        (0, 0),
                    );
                    assert_eq!(dx, (56 * (16 - elapsed) as i32) / 16);
                    // Compare the entire composed road, including shadows,
                    // at matching ticks, independent of host render cadence.
                    if elapsed % u64::from(speed) == 0 {
                        let pixels = scene.draw_settlement(camera, 0, &run, &flags, &art);
                        if speed == 1 {
                            frames.push(pixels.to_vec());
                        } else {
                            assert!(pixels == frames[elapsed as usize - 1]);
                        }
                    }
                }
            }
        }
        let c = run.campaign().unwrap();
        assert_eq!(c.reinforcements().count(), 0);
        assert_eq!(posts.map(|n| c.reserves(n)), [8, 8]);
        assert_eq!(inside(&run), [9, 9]);
        assert_eq!(run.simulation().ticks(), save.tick() + 192);
        let end = run.checkpoint();
        assert!(reference.as_ref().is_none_or(|first| *first == end));
        reference = Some(end);
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn national_territorial_flags_use_the_installed_offsets_and_four_tick_cycles() {
    use crate::logistics::BuildingKind::*;
    let root = root();
    let gfx = Graphics::load(&root, 0).unwrap();
    let flags = FlagSprites::load(&root, 0).unwrap();
    let workers = Workers::load(&root, &gfx, &flags).unwrap();
    let exe = std::fs::read(root.join("S2.EXE")).unwrap();
    let mut actual = Surface::new(Resolution::VGA, 0);
    let mut expected = Surface::new(Resolution::VGA, 0);
    assert_eq!(workers.sites.len(), 4);
    for (nation, sites) in workers.sites.iter().enumerate() {
        for (i, k) in [Barracks, Guardhouse, Watchtower, Fortress]
            .into_iter()
            .enumerate()
        {
            let ix = 0x1c9998 + nation * 8 + i * 2;
            let (dx, dy) = (i32::from(exe[ix] as i8), i32::from(exe[ix + 1] as i8));
            for (band, first) in [(0, 3150), (1, 3154), (2, 3158)] {
                for tick in 0..8 {
                    actual.fill(57);
                    expected.fill(57);
                    let mut p = settlement::Painter {
                        color: 1,
                        dst: &mut actual,
                        node: Node::default(),
                        cues: &mut vec![],
                        gfx: &gfx,
                        flags: &flags,
                        phase: 5,
                    };
                    p.territorial_flag(sites[k as usize].threat, (120, 150), band, tick);
                    blit_color(
                        &mut expected,
                        gfx.shape(first + tick as usize % 4).unwrap(),
                        120 + dx,
                        150 + dy,
                        &gfx.shadow,
                        1,
                    );
                    assert!(actual == expected && actual.iter().any(|&v| v != 57));
                }
            }
        }
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn garrison_stacks_use_national_anchors_owner_shades_and_staggered_frames() {
    let root = root();
    let gfx = Graphics::load(&root, 0).unwrap();
    let flags = FlagSprites::load(&root, 0).unwrap();
    let workers = Workers::load(&root, &gfx, &flags).unwrap();
    let exe = std::fs::read(root.join("S2.EXE")).unwrap();
    let signed = |i| i32::from(i16::from_le_bytes([exe[i], exe[i + 1]]));
    let size = Resolution { w: 32, h: 32 };
    let mut actual = Surface::new(size, 57);
    let mut expected = Surface::new(size, 57);
    for (nation, sites) in workers.sites.iter().enumerate() {
        for (kind, max) in [(24, 4), (25, 2), (26, 3), (27, 6), (28, 9)] {
            let at = 0x1c8718 + (nation * 32 + kind) * 36 + 10;
            // Put the first flag at (7,10) regardless of nation.
            let origin = (7 - signed(at), 12 - signed(at + 2));
            let offset = if kind == 24 { 0 } else { 5 };
            for color in 0..7 {
                for phase in 0..8 {
                    for inside in 0..=max {
                        actual.fill(57);
                        expected.fill(57);
                        let mut painter = settlement::Painter {
                            color,
                            dst: &mut actual,
                            node: Node::default(),
                            cues: &mut vec![],
                            gfx: &gfx,
                            flags: &flags,
                            phase,
                        };
                        painter.pennants(origin, sites[kind].pennant, offset, inside);
                        for (y, delta) in [(10, 0), (13, 3), (16, 6), (19, 1)]
                            .into_iter()
                            .take(inside)
                        {
                            let frame = usize::from((phase + offset + delta) % 8);
                            blit(
                                &mut expected,
                                gfx.shape(3162 + frame).unwrap(),
                                7,
                                y,
                                &gfx.shadow,
                            );
                        }
                        for px in expected.iter_mut().filter(|v| (128..132).contains(*v)) {
                            *px += 4 * color;
                        }
                        assert!(actual==expected, "nation {nation}, type {kind}, color {color}, phase {phase}, inside {inside}");
                        assert_eq!(actual.iter().any(|&v| v != 57), inside > 0);
                    }
                }
            }
        }
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn fading_skeletons_use_original_static_images_and_optional_masks() {
    for set in 0..3 {
        let gfx = Graphics::load(&root(), set).unwrap();
        for variant in [47, 48] {
            for phase in [0, 1, 7] {
                let (shadow, image) = gfx.scenery(0xd780 | variant, phase).unwrap();
                assert!(std::ptr::eq(
                    image.unwrap(),
                    gfx.shape(500 + usize::from(variant)).unwrap()
                ));
                // Gold requests the shadow slots, which are empty on all three sets.
                assert!(gfx.shape(600 + usize::from(variant)).is_none());
                assert!(shadow.is_none());
            }
        }
    }
}
