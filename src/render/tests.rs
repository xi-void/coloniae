//! Only expectations and test geometry live here. Load art and the optional
//! private occupation reproduction from the caller's read-only paths.
use super::*;
use crate::{
    assets::Map,
    logistics::{GoldStart, Job, Stock},
    sim::{replay::save::Save, Pacer, TICK},
};
use std::path::PathBuf;

fn root() -> PathBuf {
    std::env::var_os("S2_DATA").unwrap().into()
}

#[test]
fn construction_cuts_hide_unbuilt_pixels_and_shadows_before_scaling() {
    for shadow in [false, true] {
        let row = |x, y, color| Span {
            x,
            y,
            len: 1,
            pixels: if shadow { Vec::new() } else { vec![color] },
        };
        let shape = Shape {
            scales: Default::default(),
            height: 4,
            hot_y: 4,
            spans: vec![row(0, -2, 128), row(8, -1, 42)],
        };
        for zoom in Zoom::ALL {
            let mut dst = Surface::new(Resolution::VGA, 0);
            dst.grid.zoom = zoom;
            for percent in [0, 1, 24] {
                blit_part(&mut dst, &shape, 40, 40, &[1; 256], percent);
                assert_eq!(dst.sprites, 0);
            }
            blit_part(&mut dst, &shape, 40, 40, &[1; 256], 25);
            let at =
                |x, y| (zoom.scale(40 + y) as usize * dst.stride()) + zoom.scale(40 + x) as usize;
            assert_eq!(dst[at(0, -2)], 0);
            assert_eq!(dst[at(8, -1)], if shadow { 1 } else { 42 });
        }
    }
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
                        0,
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
    let exe = crate::assets::records(&root).unwrap();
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
    let exe = crate::assets::records(&root).unwrap();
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

impl Renderer<'_> {
    /// Compare a pair on clear ground to the installed pictures directly.
    /// In particular, do not use Painter::script to derive the expected
    /// uniforms for a figure instruction.
    pub(crate) fn assert_duel_frame(
        &mut self,
        run: &Replay,
        flags: &FlagSprites,
        art: &Workers,
        at: Node,
        pair: [(usize, crate::logistics::campaign::Fighter); 2],
    ) {
        use crate::logistics::campaign::Pose;
        self.paint_world(
            Camera::at(run.world(), at),
            0,
            Some((run.network(), flags)),
            Some((run, art)),
            None,
            false,
        );
        let mut expected = Surface::new(self.indexed.size, 0);
        expected.copy_from_slice(&self.ground);
        for (nation, actor) in pair {
            let (mut x, mut y) = expected.size.center();
            let (dir, phase) = match actor.pose {
                Pose::Enter if actor.right => continue,
                Pose::Return if !actor.right => continue,
                Pose::Emerge if !actor.right => (SouthEast as usize, 6),
                Pose::Enter | Pose::Return | Pose::Emerge => {
                    // A level southeast edge spans 28 pixels on both axes.
                    // The last tick, like a waiting attacker, is stationary.
                    let outward = actor.pose == Pose::Emerge;
                    let dir = if outward { SouthEast } else { NorthWest };
                    let phase = if actor.frame == 15 {
                        6
                    } else {
                        usize::from(actor.frame / 2)
                    };
                    let remaining = if actor.frame == 15 {
                        0
                    } else {
                        255 - 16 * i32::from(actor.frame)
                    };
                    let d = if outward {
                        (-28 * remaining) >> 8
                    } else {
                        -28 + ((28 * remaining) >> 8)
                    };
                    x += d;
                    y += d;
                    (dir as usize, phase)
                }
                _ => {
                    let frame = art.fight(3 * nation as u8, actor).unwrap();
                    assert_eq!(frame.figure, actor.pose == Pose::Ready);
                    x += i32::from(frame.dx);
                    y += i32::from(frame.dy);
                    if !frame.figure {
                        if nation != 0 {
                            // Only the two skeleton programs share direct
                            // pictures with Rome in the installed data.
                            let roman = art.fight(0, actor).unwrap();
                            assert_eq!(frame.picture == roman.picture, actor.pose == Pose::Fall);
                        }
                        let shape = art.work[usize::from(frame.picture)].as_ref().unwrap();
                        blit_color(&mut expected, shape, x, y, &self.gfx.shadow, actor.owner);
                        continue;
                    }
                    assert_eq!(frame.picture as u8, 22 + actor.rank);
                    (usize::from(frame.picture >> 8), usize::from(frame.phase))
                }
            };
            let job = Job::RANKS[usize::from(actor.rank)];
            let pose = art.pose(nation, job, None, false, dir, phase);
            let shadow = self.gfx.shape(900 + dir * 8 + phase).unwrap();
            for shape in [shadow, &pose.back, &pose.body] {
                blit_color(&mut expected, shape, x, y, &self.gfx.shadow, actor.owner);
            }
        }
        assert!(
            expected != self.ground && expected == self.indexed,
            "{pair:?}"
        );
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn clipped_scanlines_match_direct_barycentric_sampling() {
    let gfx = Graphics::load(&root(), 0).unwrap();
    let size = Resolution { w: 97, h: 73 };
    let clip = Clip {
        left: 7,
        top: 4,
        right: 81,
        bottom: 69,
    };
    let mut surface = Surface::new(size, 0);
    // Include a reversed face, a thin blend, an empty triangle and a
    // clipped face large enough to exercise the wide division path.
    for coords in [
        [(43, 62), (76, 25), (14, 33)],
        [(0, -5), (80, 4), (29, 68)],
        [(94, 31), (36, 34), (11, 33)],
        [(0, 0), (40, 20), (80, 40)],
        [(-270, -140), (400, -55), (12, 340)],
    ] {
        let vertices = std::array::from_fn(|i| Vertex {
            x: coords[i].0,
            y: coords[i].1,
            light: [0, 128, 69][i],
        });
        let [a, b, c] = vertices;
        let edge = |a: Vertex, b: Vertex, x, y| (b.x - a.x) * (y - a.y) - (b.y - a.y) * (x - a.x);
        let area: i32 = edge(a, b, c.x, c.y);
        for (flat, transparent) in [(false, false), (true, true), (false, true)] {
            let material = crate::assets::Material {
                flat,
                uv: [[65535, 0], [0, 65535], [25745, 36928]],
            };
            surface.fill(93);
            triangle(&mut surface, &gfx, vertices, material, transparent, clip);
            for y in 0..size.h {
                for x in 0..size.w {
                    let weights = [edge(b, c, x, y), edge(c, a, x, y), edge(a, b, x, y)]
                        .map(|w| i64::from(w * area.signum()));
                    let mut expected = 93;
                    if (clip.left..clip.right).contains(&x)
                        && (clip.top..clip.bottom).contains(&y)
                        && area != 0
                        && weights.iter().all(|&w| w >= 0)
                    {
                        let sample = |values: [i32; 3]| {
                            let sum: i64 = weights
                                .into_iter()
                                .zip(values)
                                .map(|(w, v)| w * i64::from(v))
                                .sum();
                            (sum / i64::from(area.abs())) as usize
                        };
                        let u = sample(material.uv.map(|p| p[0])) >> 8;
                        let v = sample(material.uv.map(|p| p[1])) >> 8;
                        let texel = gfx.page[v * 256 + u];
                        if !transparent || texel != 0 {
                            let light = if flat {
                                64
                            } else {
                                sample(vertices.map(|v| v.light))
                            };
                            expected = gfx.shades[light * 256 + usize::from(texel)];
                        }
                    }
                    assert_eq!(
                        surface[(y * size.w + x) as usize],
                        expected,
                        "{coords:?} at {x},{y}"
                    );
                }
            }
        }
    }
}

#[test]
#[ignore = "installed Gold art and map"]
fn zoom_integer_replication_and_reduced_sprite_coverage() {
    let dir = root();
    let map = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let size = Resolution::ALL[1];
    let g = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let mut scene = Renderer::with_resolution(&map.world, &g, size);
    let at = Camera::at(&map.world, map.start.unwrap()).with_resolution(size);
    let original = scene.draw(at, 2, 3).to_vec();
    let enlarged = scene.draw(at.with_zoom(Zoom::ALL[5]), 2, 3);
    for y in 0..600 {
        for x in 0..800 {
            assert_eq!(
                enlarged[y * 800 + x],
                original[(150 + y / 2) * 800 + 200 + x / 2]
            );
        }
    }

    // Sprite masks alone, excluding empty slots. Compare the nearest
    // texel at each hotspot-relative sample against all covered footprints.
    let shapes: Vec<_> = (0..3200)
        .filter_map(|i| g.shape(i))
        .chain((0..500).filter_map(|i| flags.shape(i)))
        .filter(|s| !s.spans.is_empty())
        .collect();
    for z in Zoom::ALL[..3].iter().copied() {
        let start = std::time::Instant::now();
        let mut missed = 0;
        let mut nearest = 0;
        let sampled = |p: i32| (z.scale(p) * 4).div_euclid(z.quarters()) == p;
        for s in &shapes {
            let count: usize = s
                .spans
                .iter()
                .filter(|r| sampled(r.y))
                .map(|r| (r.x..r.x + r.len as i32).filter(|&x| sampled(x)).count())
                .sum();
            missed += usize::from(count == 0);
            nearest += count;
        }
        let plain = start.elapsed();
        let start = std::time::Instant::now();
        let covered = || {
            shapes
                .iter()
                .map(|s| {
                    let scaled = s.at_zoom(z);
                    assert!(!scaled.is_empty());
                    scaled.iter().map(|r| r.len).sum::<usize>()
                })
                .sum::<usize>()
        };
        let pixels = covered();
        let cold = start.elapsed();
        let start = std::time::Instant::now();
        assert_eq!(covered(), pixels);
        eprintln!("{z:?} {} shapes nearest {nearest} pixels {missed} empty {plain:?}, covered {pixels} cold {cold:?}, warm {:?}",shapes.len(),start.elapsed());
    }
}

#[test]
#[ignore = "installed Gold artwork"]
fn zoom_return_rebuilds_construction_demolition_and_grade() {
    use crate::{
        logistics::BuildingKind,
        sim::replay::{Command, Stamp},
        world::{Ground, WorldRules},
    };
    let root = root();
    let gfx = Graphics::load(&root, 0).unwrap();
    let flags = FlagSprites::load(&root, 0).unwrap();
    let workers = Workers::load(&root, &gfx, &flags).unwrap();
    let mut world = World::new(32, 32).unwrap();
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let at = Node { x: 22, y: 16 };
    let mut run = Replay::with_hq(
        &mut world,
        &rules,
        Node { x: 16, y: 16 },
        GoldStart::load(&root, Stock::High).unwrap(),
        1234,
    )
    .unwrap();
    let size = Resolution::VGA;
    let camera = Camera::at(run.world(), at)
        .with_resolution(size)
        .with_zoom(Zoom::ALL[0]);
    let other = camera.with_zoom(Zoom::ORIGINAL);
    let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
    let mut previous = Vec::new();
    for tick in 0..=2 {
        if tick > 0 {
            let cmd = if tick == 1 {
                Command::Found {
                    player: 0,
                    at,
                    kind: BuildingKind::Woodcutter,
                }
            } else {
                Command::Demolish {
                    at,
                    entrance: run.logistics().unwrap().building_at(at).unwrap().flag,
                    remove_flag: false,
                }
            };
            run.schedule(Stamp { tick, sequence: 0 }, cmd).unwrap();
            run.step();
        }
        assert_eq!(
            run.logistics().unwrap().building_at(at).is_some(),
            tick == 1
        );
        let mut cold = Renderer::with_resolution(run.world(), &gfx, size);
        let pixels = scene.draw_settlement(camera, 0, &run, &flags, &workers);
        assert!(pixels == cold.draw_settlement(camera, 0, &run, &flags, &workers));
        assert!(pixels != previous);
        previous = pixels.to_vec();
        scene.draw_settlement(other, 0, &run, &flags, &workers);
        assert_eq!(scene.recent.bytes(), size.size().0 * size.size().1);
    }
    let mut net = Network::from_queries(run.network().queries());
    for height in [3, 0] {
        net.survey(at, height);
        let mut cold = Renderer::with_resolution(run.world(), &gfx, size);
        assert!(
            scene.draw_roads(camera, 0, 0, &net, &flags)
                == cold.draw_roads(camera, 0, 0, &net, &flags)
        );
        assert_eq!(scene.recent.bytes(), 0);
        scene.draw_roads(other, 0, 0, &net, &flags);
    }
}

mod lava;

#[test]
#[ignore = "requires installed Gold archives"]
fn campaign_scenery_respects_the_active_archive_and_bear_frames_have_shadows() {
    use crate::assets::Mission;
    let root = root();
    let gfx = Graphics::load(&root, 0).unwrap();
    let flags = FlagSprites::load(&root, 0).unwrap();
    let workers = Workers::load(&root, &gfx, &flags).unwrap();
    let bear = &workers.animals[0];
    assert_eq!(
        (bear.walk, bear.frames, bear.shadow, bear.shadows),
        (0, 8, 49, [0; 6])
    );
    for slot in 1600..1648 {
        let s = gfx.shape(slot).unwrap();
        assert!(s.spans.iter().any(|r| !r.pixels.is_empty()));
    }
    let shadow = &gfx.shape(1649).unwrap().spans;
    assert!(!shadow.is_empty() && shadow.iter().all(|r| r.pixels.is_empty()));
    let none = MissionArt::Active(None);
    for id in [0xc815, 0xc81f, 0xc820, 0xc821] {
        assert!(gfx.scenery_in(id, 0, none).is_none());
        assert!(gfx.scenery(id, 0).unwrap().1.is_some());
    }
    for id in [0xc807, 0xc808, 0xc80b, 0xc816, 0xc817, 0xc82b] {
        let (shadow, pic) = gfx.scenery_in(id, 0, none).unwrap();
        assert!(shadow.is_some() && pic.is_some());
    }
    for chapter in 1..=10 {
        let spec = Mission::load(&root, chapter).unwrap();
        let m = Map::load(&root.join(spec.path())).unwrap();
        let gfx = Graphics::load(&root, m.set).unwrap();
        let active = MissionArt::Active(Some(spec.bobs.into()));
        for y in 0..m.world.height() {
            for x in 0..m.world.width() {
                let id = m.world.object(Node { x, y });
                if let Some(d) = gfx.decoration(id).filter(|d| d.mission.is_some()) {
                    let (mask, pic) = gfx.scenery_in(id, 0, active).unwrap();
                    assert!(mask.is_some() && pic.is_some());
                    assert_eq!(d.mission, Some(spec.bobs));
                }
            }
        }
    }
}

#[test]
fn passive_helper_alpha_includes_the_source_coverage() {
    use crate::assets::visual::scale;
    for (percent, target) in [(FLAG_HELPER_PERCENT, 166), (BUILDING_HELPER_PERCENT, 191)] {
        let strength = helper_opacity(percent);
        let body = scale(0xe8c06030, strength);
        assert_eq!(body >> 24, target);
        assert_eq!(scale(0, strength), 0);
        let edge = scale(0x74603018, strength);
        assert!(((edge >> 24) * 2).abs_diff(target) <= 1);
        assert_eq!(scale(0xe8c06030, helper_opacity(100)), 0xe8c06030);
    }
}
