use super::*;
use crate::{
    assets::{FlagSprites, Graphics, Map, Workers},
    render::{Camera, Renderer, Resolution},
    sim::replay::{
        save::{Save, Scenario},
        Replay,
    },
};

fn root() -> std::path::PathBuf {
    std::env::var_os("S2_DATA").unwrap().into()
}

// Keep the full footprint including the Japanese stone's rightmost pixel.
fn crop(frame: &[u32], x: usize, y: usize) -> Vec<u32> {
    (y - 20..y + 2)
        .flat_map(|row| frame[row * 640 + x - 7..row * 640 + x + 9].iter().copied())
        .collect()
}

struct Art {
    gfx: Graphics,
    flags: FlagSprites,
    workers: Workers,
}

impl Art {
    fn load(set: u8) -> Self {
        let root = root();
        let gfx = Graphics::load(&root, set).unwrap();
        let flags = FlagSprites::load(&root, set).unwrap();
        let workers = Workers::load(&root, &gfx, &flags).unwrap();
        Self {
            gfx,
            flags,
            workers,
        }
    }

    fn midpoint(&self, run: &Replay, at: Node) -> Vec<u32> {
        let before = run.checkpoint();
        let mut scene = Renderer::with_resolution(run.world(), &self.gfx, Resolution::VGA);
        let camera = Camera::at_site(run.world(), run.network(), at);
        let frame = scene.draw_settlement(camera, 0, run, &self.flags, &self.workers);
        assert!(run.checkpoint() == before);
        crop(frame, 348, 240)
    }

    fn compare(&self, run: &Replay, at: Node, nation: usize, color: u8) {
        assert_ne!(run.network().queries().border_edges(at) & 16, 0);
        self.check_stone(&self.midpoint(run, at), nation, color);
    }

    fn check_stone(&self, crop: &[u32], nation: usize, color: u8) {
        let marker = self.workers.national(&self.flags, nation as u8 * 3);
        assert_eq!(marker.nation, nation);
        let stone = marker.shape(0).unwrap();
        let mut checks = 0;
        let mut shade = 0;
        let mut errors = 0;
        for span in &stone.spans {
            for (dx, &pixel) in span.pixels.iter().enumerate() {
                let x = usize::try_from(7 + span.x).unwrap() + dx;
                let y = usize::try_from(20 + span.y).unwrap();
                let index = if (128..132).contains(&pixel) {
                    shade += 1;
                    pixel + 4 * color
                } else {
                    pixel
                };
                assert!(x < 16 && y < 22);
                errors += usize::from(crop[y * 16 + x] != self.gfx.palette[usize::from(index)]);
                checks += 1;
            }
        }
        let crc = crc32fast::hash(
            &crop
                .iter()
                .flat_map(|v| v.to_le_bytes())
                .collect::<Vec<_>>(),
        );
        eprintln!("nation {nation} color {color}, crop {crc:08x}, {errors} / {checks} mismatch, {shade} shades");
        assert_eq!(checks, [62, 94, 92, 118][nation]);
        assert_eq!(shade, if nation == 1 { 14 } else { 13 });
        assert_eq!(errors, 0);
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn tor_an_tor_uses_the_four_dosbox_border_markers_at_the_same_relative_positions() {
    let root = root();
    let mut config = FreeConfig::default();
    config.reset_roster(4);
    config.leaders[..4].copy_from_slice(&[0, 4, 11, 6]);
    config.explore = false;
    let name = "DATA/MAPS4/KARTE10.WLD";
    let mut map = Map::load(&root.join(name)).unwrap();
    let art = Art::load(map.set);
    let run = Replay::mission(
        &mut map.world,
        art.gfx.rules(),
        config.mission(&root, name).unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let mut scene = Renderer::with_resolution(run.world(), &art.gfx, Resolution::VGA);
    let camera = Camera::at_site(run.world(), run.network(), Node { x: 32, y: 34 });
    let frame = scene.draw_settlement(camera, 0, &run, &art.flags, &art.workers);
    // See M013_BORDERS. Apply one viewport translation to the four DOS anchors.
    for (x, y, nation, color) in [
        (302, 42, 0, 0),
        (484, 265, 1, 1),
        (92, 288, 3, 2),
        (344, 89, 2, 3),
    ] {
        art.check_stone(&crop(frame, x + 60, y - 20), nation, color);
    }
}

fn snapshot<'a>(net: &'a Network, l: &Logistics, c: &Campaign) -> Replay<'a> {
    Replay::prepared(Network::from_queries(net.queries()), l.clone(), 1234)
        .with_test_campaign(c.clone())
}

#[test]
#[ignore = "requires German Gold game files"]
fn border_stones_use_each_owners_shapes_and_colors_on_every_terrain() {
    let edge = Node { x: 34, y: 5 };
    for set in 0..3 {
        let art = Art::load(set);
        super::super::tests::synthetic(|net, l, c| {
            assert_eq!(net.queries().owner(edge), Some(1));
            c.domain
                .reveal(net, fields::nearby(net.base.world, edge, 3));
            c.domain.seen.insert(edge);
            let mut cached = Renderer::with_resolution(net.base.world, &art.gfx, Resolution::VGA);
            let camera = Camera::at_site(net.base.world, net, edge);
            let mut check_cache = |run: &Replay, nation, color| {
                let frame = cached.draw_settlement(camera, 0, run, &art.flags, &art.workers);
                let mut fresh = Renderer::with_resolution(run.world(), &art.gfx, Resolution::VGA);
                assert!(frame == fresh.draw_settlement(camera, 0, run, &art.flags, &art.workers));
                art.check_stone(&crop(frame, 348, 240), nation, color);
            };
            for (i, cast) in [2, 3, 7, 10].into_iter().enumerate() {
                Arc::make_mut(&mut c.spec).actors[1].cast = cast;
                check_cache(&snapshot(net, l, c), i, 1);
            }
            // Five disabled rows leave dense owner 1 in color
            // slot 6. The human is now Nubian and the opponent Roman.
            let mut cfg = FreeConfig::default();
            cfg.reset_roster(7);
            cfg.active = 0b1000001;
            cfg.leaders[0] = 11;
            cfg.leaders[6] = 2;
            c.free = Some(cfg);
            let actors = &mut Arc::make_mut(&mut c.spec).actors;
            actors[0].cast = 11;
            actors[1].cast = 2;
            let run = snapshot(net, l, c);
            check_cache(&run, 0, 6);
            art.compare(&run, Node { x: 12, y: 5 }, 3, 0);
        });
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn guardhouse_conquest_recolors_the_surviving_claim_after_hq_loss_and_restore() {
    let art = Art::load(0);
    super::super::tests::synthetic(|net, l, c| {
        Arc::make_mut(&mut c.spec).actors[1].cast = 9;
        let post = Node { x: 19, y: 14 };
        let edge = Node { x: 19, y: 5 };
        let hq_edge = Node { x: 34, y: 5 };
        for n in [edge, hq_edge] {
            c.domain.reveal(net, fields::nearby(net.base.world, n, 4));
            c.domain.seen.insert(n);
        }
        let blank = art.midpoint(&snapshot(net, l, c), edge);
        assert_eq!(net.queries().owner(edge), None);
        super::evacuation_tests::staffed_site(net, l, post, BuildingKind::Guardhouse);
        c.borders(net, l);
        assert_eq!(net.queries().owner(edge), Some(0));
        art.compare(&snapshot(net, l, c), edge, 0, 0);
        assert_ne!(art.midpoint(&snapshot(net, l, c), edge), blank);
        c.transfer_post(net, l, post, 0, 1, 2);
        c.borders(net, l);
        assert_eq!(net.queries().owner(edge), Some(1));
        assert_eq!(c.builder(post, 1), 0);
        let run = snapshot(net, l, c);
        art.compare(&run, edge, 3, 1);
        let mut roman = c.clone();
        Arc::make_mut(&mut roman.spec).actors[1].cast = 1;
        art.compare(&snapshot(net, l, &roman), edge, 0, 1);
        let bytes = Save::capture(&run, "synthetic.WLD", Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        let restored = Save::decode(&bytes).unwrap().resume(&run).unwrap();
        assert!(run.checkpoint() == restored.checkpoint());
        assert_eq!(art.midpoint(&run, edge), art.midpoint(&restored, edge));
        let target = c.rivals[0].economy.depot.position;
        c.rivals[0].on_map(net, |v, e, _| e.destroy_headquarters(v));
        c.share_fire(net, l, target, 1);
        c.borders(net, l);
        c.check_survivors(l);
        let run = snapshot(net, l, c);
        assert_eq!(net.queries().owner(hq_edge), None);
        assert_eq!(net.queries().border_edges(hq_edge), 0);
        assert_eq!(art.midpoint(&run, hq_edge), blank);
        art.compare(&run, edge, 3, 1);
    });
}

#[test]
#[ignore = "requires German Gold game files"]
fn world_leaders_rebind_without_changing_simulation_or_save_bytes() {
    let root = root();
    let rules = WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut nations = BTreeSet::new();
    for chapter in 1..=9 {
        let mission = Mission::world(&root, chapter).unwrap();
        let name = mission.path();
        let bytes = std::fs::read(root.join(&name)).unwrap();
        for (i, a) in mission.actors.iter().enumerate() {
            assert_eq!(a.cast, bytes[85 + i]);
            nations.insert(a.cast / 3);
        }
        // Earlier native World games defaulted every leader to zero.
        let mut original = mission.clone();
        for a in &mut original.actors {
            a.cast = 0;
        }
        let mut map = Map::decode(&bytes).unwrap();
        let mut second = Map::decode(&bytes).unwrap();
        let mut old =
            Replay::mission(&mut map.world, &rules, original, stock.clone(), 1234).unwrap();
        let mut run =
            Replay::mission(&mut second.world, &rules, mission, stock.clone(), 1234).unwrap();
        for _ in 0..256 {
            old.step();
            run.step();
        }
        let encode = |r: &Replay| {
            Save::capture(r, &name, Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap()
        };
        let old_bytes = encode(&old);
        assert!(old_bytes == encode(&run));
        let mut restored = Save::decode(&old_bytes).unwrap().resume(&run).unwrap();
        assert!(restored.checkpoint() == run.checkpoint());
        for _ in 0..64 {
            run.step();
            restored.step();
        }
        assert!(restored.checkpoint() == run.checkpoint());
    }
    assert_eq!(nations, BTreeSet::from([0, 1, 2, 3]));
}
