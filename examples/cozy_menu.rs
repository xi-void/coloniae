//! Reproducible, unpaced Cozy menu measurements. No X11 or save directory.
use settlers2_rs::{
    assets::Language,
    render::{CozyMenu, Resolution, Startup},
};
use std::{
    env,
    hint::black_box,
    path::Path,
    time::{Duration, Instant},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = env::var_os("S2_DATA").ok_or("set S2_DATA to the installation")?;
    let frames = env::var("S2_MENU_FRAMES")
        .map_or(Ok(240), |v| v.parse::<usize>())?
        .clamp(1, 100_000);
    let mut setup = Startup::localized(Path::new(&root), Language::En)?;
    let mut menu = CozyMenu::load(Path::new("visuals/cozy"))?;
    menu.enter(&mut setup, None);
    let mut times = Vec::with_capacity(frames);
    println!("width,height,frames,mean_ms,p50_ms,p95_ms,p99_ms,over_16_67_ms");
    for i in [0, 3, 4, 5, 6] {
        setup.set_resolution(i);
        let (w, h) = Resolution::ALL[i].size();
        let pixels = menu.draw(&mut setup, Duration::ZERO).as_ptr();
        times.clear();
        for n in 1..=frames {
            let time = Duration::from_secs_f64(n as f64 / 60.);
            let start = Instant::now();
            let frame = black_box(menu.draw(&mut setup, time));
            times.push(start.elapsed().as_secs_f64() * 1000.);
            assert_eq!(frame.as_ptr(), pixels);
        }
        times.sort_unstable_by(f64::total_cmp);
        let avg = times.iter().sum::<f64>() / frames as f64;
        let percentile = |p: usize| times[(frames * p - 1) / 100];
        let late = times.iter().filter(|&&ms| ms > 1000. / 60.).count();
        println!(
            "{w},{h},{frames},{avg:.3},{:.3},{:.3},{:.3},{late}",
            percentile(50),
            percentile(95),
            percentile(99)
        );
    }
    Ok(())
}
