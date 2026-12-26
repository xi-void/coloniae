//! Separate map loading and window presentation from CPU drawing measurements.
use settlers2_rs::assets::{FlagSprites, Graphics, InterfaceArt, Map, Workers};
use settlers2_rs::logistics::{GoldStart, Stock};
use settlers2_rs::render::{Camera, Interface, Renderer, Resolution};
use settlers2_rs::sim::replay::Replay;
use settlers2_rs::world::{Ground, Node, World, WorldRules};
use std::hint::black_box;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::path::PathBuf::from(std::env::var_os("S2_DATA").ok_or("set S2_DATA")?);
    let mut map = Map::load(&dir.join("DATA/MAPS/MISS200.WLD"))?;
    let gfx = Graphics::load(&dir, map.set)?;
    let mut scene = Renderer::new(&map.world, &gfx);
    let mut camera = Camera::at(&map.world, map.start.unwrap());
    black_box(scene.draw(camera, 0, 0));
    measure("viewer", |movement, i| {
        camera.pan(&map.world, movement, 0);
        black_box(scene.draw(camera, (i % 8) as u8, i));
    });
    let flags = FlagSprites::load(&dir, map.set)?;
    let workers = Workers::load(&dir, &gfx, &flags)?;
    let mut ui = Interface::new(InterfaceArt::load(&dir, &gfx)?);
    let run = Replay::with_hq(
        &mut map.world,
        gfx.rules(),
        map.start.unwrap(),
        GoldStart::load(&dir, Stock::Normal)?,
        1234,
    )
    .map_err(|e| format!("HQ placement {e:?}"))?;
    let gate = run.logistics().unwrap().depot().flag;
    let home = Camera::at(run.world(), run.network().flag(gate).unwrap().position);
    for mode in ["desktop", "bauhilfe"] {
        let mut scene = Renderer::new(run.world(), &gfx);
        let mut camera = home;
        black_box(scene.draw_play(camera, 0, &run, &flags, &workers, &ui));
        measure(mode, |movement, i| {
            camera.pan(run.world(), movement, 0);
            black_box(scene.draw_play(camera, i, &run, &flags, &workers, &ui));
        });
        ui.toggle_aid();
    }

    // Maximal, fully visible sheet. Compare the same live draws with and
    // without the Landkarte. One tick per eight frames keeps its sweep active.
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let home = Node { x: 128, y: 128 };
    let size = Resolution::ALL[3];
    for open in [false, true] {
        let mut world = World::new(256, 256).unwrap();
        let mut run = Replay::with_hq(
            &mut world,
            &rules,
            home,
            GoldStart::load(&dir, Stock::Normal)?,
            1234,
        )
        .map_err(|e| format!("HQ placement {e:?}"))?;
        let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
        let mut camera = Camera::at(run.world(), home).with_resolution(size);
        let mut ui = Interface::with_resolution(InterfaceArt::load(&dir, &gfx)?, size);
        if open {
            ui.map_key(minifb::Key::L, false, &run, &mut camera);
        }
        let mode = if open { "256/map" } else { "256/closed" };
        black_box(scene.draw_live(camera, 0, &run, (&flags, &workers), &ui, || None));
        measure(mode, |movement, i| {
            if i % 8 == 0 {
                run.step();
            }
            camera.pan(run.world(), movement, 0);
            black_box(scene.draw_live(camera, i, &run, (&flags, &workers), &ui, || None));
        });
    }
    Ok(())
}

fn measure(mode: &str, mut draw: impl FnMut(i32, usize)) {
    for movement in [0, 7] {
        let mut ms = [0.0; 61];
        for (i, t) in ms.iter_mut().enumerate() {
            let start = Instant::now();
            draw(movement, i);
            *t = start.elapsed().as_secs_f64() * 1000.0;
        }
        ms.sort_by(f64::total_cmp);
        println!(
            "{mode} dx={movement}  CPU ms/frame  median={:.2}  p95={:.2}  max={:.2}",
            ms[30], ms[57], ms[60]
        );
    }
}
