//! Private, fully revealed native comparisons. Use an unused output directory.
#[path = "common/meadow.rs"]
mod fixture;
use settlers2_rs::{
    assets::{Graphics, Map, VisualProfile, Visuals},
    render::{Camera, Coverage, Renderer, Resolution, Zoom},
    world::{scenery::DECOR, Node},
};
use std::{
    env,
    fs::File,
    path::{Path, PathBuf},
};

const SIZE: Resolution = Resolution::ALL[3];

fn capture(scene: &mut Renderer, map: &Map, at: Node, dir: &Path, name: &str, sample: bool) {
    for zoom in [Zoom::ORIGINAL, Zoom::ALL[5]] {
        let cam = Camera::at(&map.world, at)
            .with_resolution(SIZE)
            .with_zoom(zoom);
        let pixels = scene.draw(cam, 0, 0);
        save_frame(pixels, dir, name, zoom, sample);
    }
}

fn save_frame(pixels: &[u32], dir: &Path, name: &str, zoom: Zoom, sample: bool) {
    let (width, height) = SIZE.size();
    let (w, h) = if sample { (240, 112) } else { (width, height) };
    let (x, y) = ((width - w) / 2, (height - h) / 2);
    let rgb: Vec<_> = (y..y + h)
        .flat_map(|row| {
            let start = row * width + x;
            pixels[start..start + w].iter().flat_map(|c| {
                let [_, r, g, b] = c.to_be_bytes();
                [r, g, b]
            })
        })
        .collect();
    let file = File::create_new(dir.join(format!("{name}-{}.png", u16::from(zoom)))).unwrap();
    let mut png = png::Encoder::new(file, w as u32, h as u32);
    png.set_color(png::ColorType::Rgb);
    png.write_header().unwrap().write_image_data(&rgb).unwrap();
}

// Replay the first drift in the M015 private Roman IV fixture. Keep an
// undrawn control running across each post-impact restore.
fn siege(root: &Path, gfx: &Graphics, dir: &Path, file: &Path) -> Vec<Vec<u8>> {
    use settlers2_rs::{
        assets::{FlagSprites, Workers},
        logistics::{campaign::Order, GoldStart, Stock},
        sim::replay::{save::Save, Command, Replay, Stamp},
    };
    let save = Save::read(file).unwrap();
    let name = save.map().to_owned();
    assert_eq!(name, "DATA/MAPS/MISS203.WLD");
    assert_eq!(save.tick(), 112386);
    let scenario = save.scenario();
    let mut map = Map::load(&root.join(&name)).unwrap();
    let flags = FlagSprites::load(root, map.set).unwrap();
    let actors = Workers::load(root, gfx, &flags).unwrap();
    let mut base = Replay::mission(
        &mut map.world,
        gfx.rules(),
        save.mission_base(root).unwrap().unwrap(),
        GoldStart::load(root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    base.initialize_reserve();
    let mut run = save.resume(&base).unwrap();
    let mut control = Save::read(file).unwrap().resume(&base).unwrap();
    let mut scene = Renderer::with_resolution(run.world(), gfx, SIZE);
    let landing = Node { x: 89, y: 33 };
    let mut saves = Vec::new();
    for tick in 112387..=112720 {
        if run.campaign().unwrap().diary().is_some() {
            for r in [&mut run, &mut control] {
                r.schedule(
                    Stamp { tick, sequence: 0 },
                    Command::Campaign(Order::Continue),
                )
                .unwrap();
            }
        }
        assert_eq!(run.step(), control.step());
        if !matches!(tick, 112673..=112678 | 112720) {
            continue;
        }
        let word = run.network().queries().object(landing);
        assert_eq!(word, if tick < 112674 { 0 } else { 0xc803 });
        let encode = |r: &Replay| Save::capture(r, &name, scenario).unwrap().encode().unwrap();
        let data = encode(&run);
        let restored = Save::decode(&data).unwrap().resume(&base).unwrap();
        assert!(restored.checkpoint() == control.checkpoint());
        assert!(encode(&restored) == data && encode(&control) == data);
        let mut fresh = Renderer::with_resolution(restored.world(), gfx, SIZE);
        for z in [Zoom::ORIGINAL, Zoom::ALL[5]] {
            let cam = Camera::at_site(run.world(), run.network(), landing)
                .with_resolution(SIZE)
                .with_zoom(z);
            let before = scene.draw_settlement(cam, 0, &run, &flags, &actors);
            let after = fresh.draw_settlement(cam, 0, &restored, &flags, &actors);
            assert!(before == after, "restored landing at {tick}");
            save_frame(before, dir, &format!("miss-{tick}"), z, false);
        }
        eprintln!(
            "tick={tick} word={word:04x} save={:08x}",
            crc32fast::hash(&data)
        );
        saves.push(data);
        run = restored;
    }
    saves
}

fn main() {
    let dir = PathBuf::from(env::args_os().nth(1).expect("output directory"));
    std::fs::create_dir(&dir).unwrap();
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let pack = env::var_os("S2_PACK").map_or_else(|| PathBuf::from("visuals/cozy"), PathBuf::from);
    let roman = Map::load(&root.join("DATA/MAPS/MISS203.WLD")).unwrap();
    assert_eq!(roman.set, 0);
    let mut reference = None;
    for (profile, tag) in [(VisualProfile::Gold, "gold"), (VisualProfile::Cozy, "cozy")] {
        let out = dir.join(tag);
        std::fs::create_dir(&out).unwrap();
        let visuals = Visuals::load(profile, &pack).unwrap();
        let gfx = Graphics::load(&root, 0).unwrap().with_visuals(&visuals);
        if let Some(file) = env::var_os("S2_SIEGE_SAVE") {
            let saves = siege(&root, &gfx, &out, Path::new(&file));
            if let Some(gold) = reference.take() {
                assert!(saves == gold, "profile changed the replay");
            } else {
                reference = Some(saves);
            }
        }
        let mut scene = Renderer::with_resolution(&roman.world, &gfx, SIZE);
        for (name, x, y) in [
            ("coast", 78, 106),
            ("mountain", 30, 13),
            ("ribs", 36, 48),
            ("dense", 112, 100),
            ("transition", 97, 68),
            ("rocks", 71, 99),
        ] {
            capture(&mut scene, &roman, Node { x, y }, &out, name, false);
        }
        let words = DECOR.map(|d| d.word);
        for word in words {
            // Fixed nodes exercise both rows of the existing presentation hash.
            for (row, x) in [15, 16].into_iter().enumerate() {
                let at = Node { x, y: 16 };
                let map = fixture::meadow(|n| if n == at { word } else { 0 });
                let mut scene = Renderer::with_resolution(&map.world, &gfx, SIZE);
                capture(
                    &mut scene,
                    &map,
                    at,
                    &out,
                    &format!("{word:04x}-{row}"),
                    true,
                );
            }
        }
        let dense = fixture::meadow(|n| words[((n.x + 3 * n.y) as usize) % words.len()]);
        let mut scene = Renderer::with_resolution(&dense.world, &gfx, SIZE);
        let at = Node { x: 16, y: 16 };
        capture(&mut scene, &dense, at, &out, "stress", false);
        scene.set_coverage(Coverage::Scenery, None, None, None);
        scene.draw(
            Camera::at(&dense.world, at)
                .with_resolution(SIZE)
                .with_zoom(Zoom::ALL[0]),
            0,
            0,
        );
        scene
            .write_coverage(&mut File::create_new(out.join("coverage.csv")).unwrap())
            .unwrap();
    }
}
