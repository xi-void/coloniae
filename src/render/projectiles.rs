//! SHOTS::Update keeps flight in projected pixels. Only the display
//! interpolates the 48 flight ticks, including the 50-pixel arc.
use super::{blit, Camera, Network, Node, Renderer, Workers, HEIGHT_SCALE, STEP_X, STEP_Y};
use crate::world::Direction;

const FLIGHT: u8 = 48;
const RISE: i32 = 50;

fn sample((x, y): (i32, i32), (dx, dy): (i32, i32), tick: u8, fraction: u8) -> (i32, i32, i32) {
    // At impact Gold switches to the dust script without updating X/Y.
    // Hold that final projected point to avoid a one-frame jump backwards.
    let time = (16 * i32::from(tick) + i32::from(fraction)).min(16 * i32::from(FLIGHT - 1));
    let duration = 16 * i32::from(FLIGHT);
    let half = duration / 2;
    let rise = RISE - RISE * (half - time).pow(2) / half.pow(2);
    (x + dx * time / duration, y + dy * time / duration, rise)
}

impl Renderer<'_> {
    pub(super) fn draw_projectile(
        &mut self,
        camera: Camera,
        net: &Network,
        art: &Workers,
        (from, to, dir, tick): (Node, Node, Direction, u8),
    ) {
        let w = self.world;
        let width = w.width() * STEP_X;
        let height = w.height() * STEP_Y;
        let (x, y) = camera.local(w, net, from);
        let (ox, oy) = art.launch_offsets[dir as usize];
        // Unwrap on the hex grid before applying height and launch offsets.
        // Projecting the endpoints independently can send the stone across
        // the entire map when the camera or the trajectory crosses a seam.
        let wrap = |v: i32, period: i32| (v + period / 2).rem_euclid(period) - period / 2;
        let dx = (to.x - from.x) * STEP_X + ((to.y & 1) - (from.y & 1)) * (STEP_X / 2);
        let dy = (to.y - from.y) * STEP_Y;
        let q = net.queries();
        let lift = (i32::from(q.elevation(to)) - i32::from(q.elevation(from))) * HEIGHT_SCALE;
        let (x, y, z) = sample(
            (x + ox, y + oy),
            (wrap(dx, width) - ox, wrap(dy, height) - lift - oy),
            tick,
            self.motion_substep,
        );

        // Include partial sprites, the arc and the next substep at the
        // edges. Small maps can show more than one copy of the same stone.
        let (view_w, view_h) = self.indexed.grid.extent(self.indexed.size);
        let copies = |at: i32, period: i32, edge: i32, pad: i32| {
            let first = (at + pad).rem_euclid(period) - pad;
            (first..edge + pad).step_by(period as usize)
        };
        for x in copies(x, width, view_w, STEP_X) {
            for y in copies(y, height, view_h, RISE + STEP_Y) {
                let mut draw = |slot, y| {
                    if let Some(shape) = self.gfx.shape(slot) {
                        blit(&mut self.indexed, shape, x, y, &self.gfx.shadow);
                    }
                };
                if tick < FLIGHT {
                    self.interpolating |= tick < FLIGHT - 1;
                    draw(3101, y);
                    draw(3100, y - z);
                } else {
                    draw(3102 + usize::from(tick - FLIGHT), y);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::{FlagSprites, Graphics},
        render::{Resolution, Surface},
        world::{Ground, Layer, World, WorldRules},
    };

    #[test]
    fn arc_interpolation_keeps_integer_boundaries_and_last_dust_position() {
        let start = (340, 92);
        let delta = (-481, 49);
        let at = |t, f| sample(start, delta, t, f);
        assert_eq!(at(0, 0), (340, 92, 0));
        assert_eq!(at(0, 8), (335, 92, 3));
        assert_eq!(at(24, 0), (100, 116, 50));
        assert_eq!(at(47, 0), (-130, 139, 5));
        assert_eq!(at(47, 15), at(51, 0));
        for t in 0..48 {
            assert_eq!(at(t, 0).2, 50 - (24 - i32::from(t)).pow(2) * 50 / 576);
        }
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn catapult_directions_and_wrapped_shot_layers() {
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let mut world = World::new(32, 32).unwrap();
        let from = Node { x: 31, y: 31 };
        let to = Node::default();
        world.plane_mut(Layer::Height)[0] = 3;
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let net = Network::new(&world, &rules);
        let size = Resolution::VGA;
        let (cx, cy) = size.center();
        let camera = Camera::at(&world, from).with_resolution(size);
        for set in 0..3 {
            let gfx = Graphics::load(&root, set).unwrap();
            let decor = gfx.decoration(crate::world::SMALL_STONES).unwrap();
            assert_eq!((decor.mission, decor.image, decor.shadow), (None, 503, 603));
            let (shadow, image) = gfx.scenery(crate::world::SMALL_STONES, 0).unwrap();
            assert!(std::ptr::eq(shadow.unwrap(), gfx.shape(603).unwrap()));
            assert!(std::ptr::eq(image.unwrap(), gfx.shape(503).unwrap()));
            assert!(!gfx.rules().decor_removable[3] && !gfx.rules().decor_blocks[3]);
            let flags = FlagSprites::load(&root, set).unwrap();
            let art = Workers::load(&root, &gfx, &flags).unwrap();
            let mut releases = std::collections::BTreeSet::new();
            for poses in &art.catapult {
                assert_eq!(poses.len(), 28);
                assert!(poses.iter().all(|p| p.sound == 0));
                assert_eq!(poses.last().unwrap().picture, 1776);
                releases.insert(poses[11].picture);
            }
            assert_eq!(releases.len(), 6);

            let mut scene = Renderer::with_resolution(&world, &gfx, size);
            let mut expected = Surface::new(size, 57);
            let dir = Direction::SouthEast;
            let (ox, oy) = art.launch_offsets[dir as usize];
            // Odd last row to even first row moves 28 pixels east and
            // 28 pixels south, minus 15 pixels for the higher landing.
            let (dx, dy) = (28 - ox, 13 - oy);
            for t in [0, 24, 48, 49, 50, 51] {
                scene.indexed.fill(57);
                expected.fill(57);
                scene.draw_projectile(camera, &net, &art, (from, to, dir, t));
                let x = cx + ox + dx * i32::from(t.min(47)) / 48;
                let y = cy + oy + dy * i32::from(t.min(47)) / 48;
                if t < 48 {
                    blit(&mut expected, gfx.shape(3101).unwrap(), x, y, &gfx.shadow);
                    let z = if t == 0 { 0 } else { 50 };
                    blit(
                        &mut expected,
                        gfx.shape(3100).unwrap(),
                        x,
                        y - z,
                        &gfx.shadow,
                    );
                } else {
                    let slot = 3102 + usize::from(t - 48);
                    blit(&mut expected, gfx.shape(slot).unwrap(), x, y, &gfx.shadow);
                }
                assert!(expected == scene.indexed && expected.iter().any(|&v| v != 57));
            }
        }
    }

    #[test]
    #[ignore = "requires German Gold and a private copy of the M015 siege save"]
    fn catapult_live_substeps_match_fresh_redraws_after_airborne_restore() {
        use crate::{
            assets::{InterfaceArt, Map},
            logistics::{campaign::Order, GoldStart, Stock},
            render::Interface,
            sim::replay::{save::Save, Command, Replay, Stamp},
        };
        let Some(file) = std::env::var_os("S2_SIEGE_SAVE") else {
            eprintln!("Set S2_SIEGE_SAVE to a private copy of the M015 fixture.");
            return;
        };
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let save = Save::read(std::path::Path::new(&file)).unwrap();
        assert_eq!(save.tick(), 112386);
        let name = save.map().to_owned();
        let scenario = save.scenario();
        let mut map = Map::load(&root.join(&name)).unwrap();
        let gfx = Graphics::load(&root, map.set).unwrap();
        let flags = FlagSprites::load(&root, map.set).unwrap();
        let art = Workers::load(&root, &gfx, &flags).unwrap();
        let mut base = Replay::mission(
            &mut map.world,
            gfx.rules(),
            save.mission_base(&root).unwrap().unwrap(),
            GoldStart::load(&root, Stock::Normal).unwrap(),
            1234,
        )
        .unwrap();
        base.initialize_reserve();
        let mut run = save.resume(&base).unwrap();
        // Survey traffic changes shared gameplay draws. Keep the
        // same first landing above the pennant in this continuation.
        const LANDING: u64 = 115_842;
        let (from, to, dir, _) = loop {
            let tick = run.simulation().ticks();
            let campaign = run.campaign().unwrap();
            if let Some(shot) = campaign
                .projectiles(run.logistics().unwrap().tick())
                .find(|s| s.3 == 12 && s.1 == Node { x: 89, y: 33 })
            {
                break shot;
            }
            assert!(tick < LANDING, "no shot reached quarter flight");
            if campaign.diary().is_some() {
                run.schedule(
                    Stamp {
                        tick: tick + 1,
                        sequence: 0,
                    },
                    Command::Campaign(Order::Continue),
                )
                .unwrap();
            }
            run.step();
        };
        let bytes = Save::capture(&run, &name, scenario)
            .unwrap()
            .encode()
            .unwrap();
        let copy = Save::decode(&bytes).unwrap().resume(&base).unwrap();
        let size = Resolution::ALL[3];
        let ui = Interface::with_resolution(InterfaceArt::load(&root, &gfx).unwrap(), size);
        let camera = Camera::at_site(run.world(), run.network(), from).with_resolution(size);
        let (sx, sy) = size.center();
        let (ox, oy) = art.launch_offsets[dir as usize];
        let (tx, ty) = camera.screen(run.world(), run.network(), to);
        let mut live = Renderer::with_resolution(run.world(), &gfx, size);
        let mut positions = std::collections::BTreeSet::new();
        for f in 0..16 {
            let mut fresh = Renderer::with_resolution(copy.world(), &gfx, size);
            live.motion_substep(f);
            fresh.motion_substep(f);
            let frame = live.draw_live_indexed(camera, 0, &run, (&flags, &art), &ui, || None);
            let other = fresh.draw_live_indexed(camera, 0, &copy, (&flags, &art), &ui, || None);
            assert!(frame.indices == other.indices);
            let (x, y, z) = sample((sx + ox, sy + oy), (tx - sx - ox, ty - sy - oy), 12, f);
            positions.insert((x, y - z));
            for span in &gfx.shape(3100).unwrap().spans {
                let i = ((y - z + span.y) * size.w + x + span.x) as usize;
                assert_eq!(&live.indexed[i..i + span.len], span.pixels);
            }
        }
        assert!(positions.len() > 1);
        assert!(run.checkpoint() == copy.checkpoint());

        // This drift lands immediately above the guardhouse pennant.
        // Check the actual map sprite after the projectile overlay expires.
        assert_eq!(run.simulation().ticks(), LANDING - 36);
        let camera = Camera::at_site(run.world(), run.network(), to).with_resolution(size);
        live.motion_substep(0);
        for at in [LANDING - 1, LANDING, LANDING + 3, LANDING + 4, LANDING + 46] {
            while run.simulation().ticks() < at {
                run.step();
            }
            let word = run.network().queries().object(to);
            assert_eq!(
                word,
                if at < LANDING {
                    0
                } else {
                    crate::world::SMALL_STONES
                }
            );
            let bytes = Save::capture(&run, &name, scenario)
                .unwrap()
                .encode()
                .unwrap();
            let restored = Save::decode(&bytes).unwrap().resume(&base).unwrap();
            let mut fresh = Renderer::with_resolution(restored.world(), &gfx, size);
            let frame = live.draw_live_indexed(camera, 0, &run, (&flags, &art), &ui, || None);
            let other = fresh.draw_live_indexed(camera, 0, &restored, (&flags, &art), &ui, || None);
            assert!(frame.indices == other.indices, "landing redraw at {at}");
            if at == LANDING + 46 {
                assert_eq!(run.campaign().unwrap().projectiles(at).count(), 0);
                // Isolate the map layer for the exact sprite comparison.
                // In ordinary play the foreground pennant covers part of it.
                fresh.draw_roads(camera, 0, 0, restored.network(), &flags);
                let mut visible = 0;
                let mut total = 0;
                for span in &gfx.shape(503).unwrap().spans {
                    let i = ((sy + span.y) * size.w + sx + span.x) as usize;
                    assert_eq!(&fresh.indexed[i..i + span.len], span.pixels);
                    visible += live.indexed[i..i + span.len]
                        .iter()
                        .zip(&span.pixels)
                        .filter(|(a, b)| a == b)
                        .count();
                    total += span.len;
                }
                eprintln!("slot 7 at {at}: {visible}/{total} stone pixels visible");
                assert!(visible > 0 && visible < total);
            }
        }
    }
}
