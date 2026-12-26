use super::*;
use crate::{
    assets::Map,
    logistics::{campaign::Order, BuildingKind::Harbor, GoldStart, Stock},
    render::{Camera, Renderer, Resolution, Surface},
    sim::replay::{save::Save, Command, Outcome, Replay, Stamp},
    world::{Direction::SouthEast, Ground, Layer, Node, Remains, World, WorldRules},
};
use std::path::{Path, PathBuf};

fn issue(run: &mut Replay, command: Command) {
    let tick = run.simulation().ticks() + 1;
    run.schedule(Stamp { tick, sequence: 0 }, command.clone())
        .unwrap();
    let outcome = run.step()[0].outcome;
    assert!(
        matches!(
            outcome,
            Outcome::Found(Ok(_)) | Outcome::Build(Ok(_)) | Outcome::Campaign(Ok(()))
        ),
        "{command:?} {outcome:?}"
    );
}

#[test]
#[ignore = "requires German Gold game files"]
fn harbor_beacon_national_layers_and_clipping() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let stock = GoldStart::load(&root, Stock::High).unwrap();
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let mut world = World::new(32, 32).unwrap();
    let home = Node { x: 16, y: 16 };
    let at = Node { x: 22, y: 16 };
    world.plane_mut(Layer::Lower)[16 * 32 + 22] |= 0x40;
    let mut run = Replay::with_hq(&mut world, &rules, home, stock, 1234).unwrap();
    issue(
        &mut run,
        Command::Found {
            player: 0,
            at,
            kind: Harbor,
        },
    );
    let unfinished = run.logistics().unwrap().building_at(at).unwrap().clone();
    assert_eq!(unfinished.stage, Stage::Construction);
    issue(
        &mut run,
        Command::BeginLand {
            player: 0,
            at: at.adjacent(SouthEast),
        },
    );
    issue(
        &mut run,
        Command::RoadTo {
            player: 0,
            at: home.adjacent(SouthEast),
        },
    );
    while run.logistics().unwrap().depot_at(at).is_none() {
        assert!(run.simulation().ticks() < 5000);
        run.step();
    }
    let l = run.logistics().unwrap();
    let ready = l.building_at(at).unwrap();
    assert_eq!(ready.stage, Stage::Ready);

    // Independent indexed composites using the installed hotspots, BLDINFO
    // and both archives, ordered by set then phase. See M013_HARBOR_BEACON.
    let mut hashes: [_; 4] = std::array::from_fn(|_| crc32fast::Hasher::new());
    let mut canvas = Surface::new(Resolution { w: 192, h: 192 }, 0);
    for set in 0..3 {
        let gfx = Graphics::load(&root, set).unwrap();
        let roman = FlagSprites::load(&root, set).unwrap();
        let art = Workers::load(&root, &gfx, &roman).unwrap();
        for (nation, hash) in hashes.iter_mut().enumerate() {
            let flags = (0..12)
                .map(|cast| art.national(&roman, cast))
                .find(|f| f.nation == nation)
                .unwrap();
            let mut draw = |b: &Building, frame: u8| {
                canvas.fill(0);
                let mut paint = Painter {
                    color: 3,
                    node: at,
                    dst: &mut canvas,
                    cues: &mut vec![],
                    gfx: &gfx,
                    flags,
                    phase: frame.wrapping_sub(b.flag.phase()) & 7,
                };
                paint.site(l, b, &art, (96, 150), None, false);
                if b.stage == Stage::Ready {
                    hash.update(&canvas);
                    if set == 0 && nation == 0 && matches!(frame, 0 | 5) {
                        check_dos_colors(&canvas, &gfx, flags, usize::from(frame));
                    }
                }
                crc32fast::hash(&canvas)
            };
            let site = draw(&unfinished, 0);
            let mut distinct = std::collections::BTreeSet::new();
            for frame in 0..8 {
                assert_eq!(draw(&unfinished, frame), site);
                distinct.insert(draw(ready, frame));
            }
            assert_eq!(distinct.len(), 8, "nation {nation}, set {set}");
        }
        // Only the very top of the flame is still on the desktop. On a
        // flat map there is no extra elevation margin to keep the node in view.
        let size = Resolution::ALL[3];
        let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
        let mut camera = Camera::at(run.world(), at).with_resolution(size);
        camera.pan(run.world(), 0, -371);
        scene.draw_settlement(camera, 0, &run, &roman, &art);
        assert!(roman_flame_visible(
            &scene,
            &run,
            camera,
            at,
            ready.flag.phase()
        ));
    }
    assert_eq!(
        hashes.map(crc32fast::Hasher::finalize),
        [0xa8b13bf5, 0x1df457ac, 0x5e11cf96, 0xf1dca4f8]
    );
}

// RGB bytes from the two DOSBox captures, in opaque row order. The
// transparent gaps show different terrain in the two settlements.
fn check_dos_colors(canvas: &Surface, gfx: &Graphics, flags: &FlagSprites, frame: usize) {
    let mut crc = crc32fast::Hasher::new();
    for (shape, x, y) in [
        (gfx.shape(740 + frame).unwrap(), 96 + 8, 150 - 115),
        (flags.shape(500 + 5 * frame).unwrap(), 96, 150),
    ] {
        for span in &shape.spans {
            let start = (y + span.y) as usize * canvas.stride() + (x + span.x) as usize;
            for &index in &canvas[start..start + span.len] {
                crc.update(&gfx.palette[usize::from(index)].to_be_bytes()[1..]);
            }
        }
    }
    assert_eq!(
        crc.finalize(),
        if frame == 0 { 0x10e7e2ed } else { 0xe13ceb74 }
    );
}

// Require some visible pixels, including in the clipped test.
fn roman_flame_visible(
    scene: &Renderer,
    run: &Replay,
    camera: Camera,
    at: Node,
    offset: u8,
) -> bool {
    let (x, y) = camera.screen(run.world(), run.network(), at);
    let frame = usize::from((run.simulation().animation() + offset) & 7);
    let flame = scene.gfx.shape(740 + frame).unwrap();
    let mut visible = 0;
    for span in &flame.spans {
        for (i, &v) in span.pixels.iter().enumerate() {
            let p = (x + 8 + span.x + i as i32, y - 115 + span.y);
            if scene.indexed.size.contains(p) {
                visible += 1;
                if scene.indexed[p.1 as usize * scene.indexed.stride() + p.0 as usize] != v {
                    return false;
                }
            }
        }
    }
    visible > 0
}

#[test]
#[ignore = "requires German Gold and a private four-port Roman IV continuation"]
fn miss203_harbor_beacon_during_preparation_reload_and_demolition() {
    let Some(path) = std::env::var_os("S2_TRADE_SAVE") else {
        eprintln!("Set S2_TRADE_SAVE to a four-port Roman IV continuation.");
        return;
    };
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let save = Save::read(Path::new(&path)).unwrap();
    assert_eq!(save.map(), "DATA/MAPS/MISS203.WLD");
    let mut map = Map::load(&root.join(save.map())).unwrap();
    let gfx = Graphics::load(&root, map.set).unwrap();
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let art = Workers::load(&root, &gfx, &flags).unwrap();
    let base = Replay::mission(
        &mut map.world,
        gfx.rules(),
        save.mission_base(&root).unwrap().unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let scenario = save.scenario();
    let mut run = save.resume(&base).unwrap();
    let at = Node { x: 8, y: 36 };
    let entrance = run.logistics().unwrap().building_at(at).unwrap().flag;
    let size = Resolution::ALL[3];
    let mut camera = Camera::at_site(run.world(), run.network(), at).with_resolution(size);
    let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
    for i in 0..16 {
        if i == 8 {
            issue(&mut run, Command::Campaign(Order::Expedition(at)));
            assert!(run.campaign().unwrap().preparing(entrance));
        }
        camera.pan(run.world(), 7, -3);
        let pixels = scene
            .draw_settlement(camera, 0, &run, &flags, &art)
            .to_vec();
        assert!(roman_flame_visible(
            &scene,
            &run,
            camera,
            at,
            entrance.phase()
        ));
        if i == 8 {
            let bytes = Save::capture(&run, "DATA/MAPS/MISS203.WLD", scenario)
                .unwrap()
                .encode()
                .unwrap();
            let copy = Save::decode(&bytes).unwrap().resume(&base).unwrap();
            assert!(copy.checkpoint() == run.checkpoint());
            run = copy;
            scene = Renderer::with_resolution(run.world(), &gfx, size);
        }
        assert!(pixels == scene.draw_settlement(camera, 0, &run, &flags, &art));
        run.step();
    }
    issue(
        &mut run,
        Command::Demolish {
            at,
            entrance,
            remove_flag: false,
        },
    );
    assert!(matches!(
        Remains::read(run.network().queries().object(at)),
        Some(Remains::Fire { large: true, .. })
    ));
    scene.draw_settlement(camera, 0, &run, &flags, &art);
    assert!(!roman_flame_visible(
        &scene,
        &run,
        camera,
        at,
        entrance.phase()
    ));
}
