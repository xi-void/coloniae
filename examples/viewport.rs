//! Separate map loading and window presentation from CPU drawing measurements.
use settlers2_rs::assets::{Graphics, Map};
use settlers2_rs::render::{Camera, Renderer};
use std::hint::black_box;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::path::PathBuf::from(std::env::var_os("S2_DATA").ok_or("set S2_DATA")?);
    let map = Map::load(&dir.join("DATA/MAPS/MISS200.WLD"))?;
    let gfx = Graphics::load(&dir, map.set)?;
    let mut scene = Renderer::new(&map.world, &gfx);
    let mut camera = Camera::at(&map.world, map.start.unwrap());
    black_box(scene.draw(camera, 0, 0));
    for movement in [0, 7] {
        let mut ms = [0.0; 61];
        for (i, t) in ms.iter_mut().enumerate() {
            camera.pan(&map.world, movement, 0);
            let start = Instant::now();
            black_box(scene.draw(camera, (i % 8) as u8, i));
            *t = start.elapsed().as_secs_f64() * 1000.0;
        }
        ms.sort_by(f64::total_cmp);
        println!(
            "dx={movement}  CPU ms/frame  median={:.2}  p95={:.2}  max={:.2}",
            ms[30], ms[57], ms[60]
        );
    }
    Ok(())
}
