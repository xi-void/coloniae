//! Exercise the real map and window compositors on a developed mission.
use super::*;

#[test]
#[ignore = "installed game and private Roman IV siege save"]
fn visual_sakura_reading() {
    let Some(file) = std::env::var_os("S2_SIEGE_SAVE") else {
        return;
    };
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let save = Save::read(Path::new(&file)).unwrap();
    let mut m = Map::load(&root.join(save.map())).unwrap();
    let rules = crate::world::WorldRules::load(&root).unwrap();
    let base = Replay::mission(
        &mut m.world,
        &rules,
        save.mission_base(&root).unwrap().unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let run = save.resume(&base).unwrap();
    let before = run.checkpoint();
    let flags = FlagSprites::load(&root, m.set).unwrap();
    let home = run.logistics().unwrap().depot().position;
    for (profile, visuals) in [("gold", Visuals::default()), ("cozy", cozy())] {
        let gfx = Graphics::load(&root, m.set).unwrap().with_visuals(&visuals);
        let workers = Workers::load(&root, &gfx, &flags).unwrap();
        for size in [Resolution::ALL[3], Resolution::ALL[6]] {
            let camera = Camera::at_site(run.world(), run.network(), home).with_resolution(size);
            let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
            for lang in [Language::De, Language::En] {
                let mut ui = Interface::with_resolution(
                    InterfaceArt::for_player(&root, &gfx, lang, run.campaign()).unwrap(),
                    size,
                );
                let mut scale = UiScale::Auto;
                for _ in 0..6 {
                    ui.set_ui_scale(scale);
                    let mut cam = camera;
                    let render = |scene: &mut Renderer, ui: &Interface, cam, tag: &str| {
                        let rgb = scene.draw_live(cam, 0, &run, (&flags, &workers), ui, || None);
                        let name = format!("{profile}-type-{scale:?}-{tag}");
                        if scale == UiScale::Auto || matches!(tag, "both" | "stack") {
                            capture(lang, size, &name, rgb);
                        }
                        let hash = crc32fast::hash(bytemuck::cast_slice(rgb));
                        eprintln!("{lang:?} {} {name} {hash:08x}", size.w);
                        hash
                    };
                    let key = |ui: &mut Interface, k| {
                        let mut target = camera;
                        assert!(ui.map_key(k, false, &run, &mut target));
                    };
                    let none = render(&mut scene, &ui, cam, "none");
                    key(&mut ui, Key::C);
                    let names = render(&mut scene, &ui, cam, "names");
                    key(&mut ui, Key::S);
                    let both = render(&mut scene, &ui, cam, "both");
                    key(&mut ui, Key::C);
                    let status = render(&mut scene, &ui, cam, "status");
                    key(&mut ui, Key::S);
                    assert_ne!(none, names);
                    assert_ne!(none, status);
                    assert_ne!(names, both);
                    assert_ne!(status, both);
                    assert_eq!(render(&mut scene, &ui, cam, "cleared"), none);
                    key(&mut ui, Key::C);
                    key(&mut ui, Key::S);
                    if scale == UiScale::Auto {
                        render(&mut scene, &ui, cam.with_zoom(Zoom::ALL[0]), "overview");
                        cam.pan(run.world(), 27, -18);
                        render(&mut scene, &ui, cam, "pan");
                        cam.pan(
                            run.world(),
                            run.world().width() * 56 - 27,
                            run.world().height() * 28 + 18,
                        );
                        assert_eq!(render(&mut scene, &ui, cam, "wrap"), both);
                    }
                    ui.toggle_main();
                    ui.inspect(&run, home, ui.size.center());
                    ui.fit_ui(false);
                    let live = render(&mut scene, &ui, cam, "stack");
                    let cold = scene.draw_play(cam, 0, &run, &flags, &workers, &ui);
                    assert_eq!(live, crc32fast::hash(bytemuck::cast_slice(cold)));
                    while ui.dismiss() {}
                    ui.fit_ui(false);
                    assert_eq!(both, render(&mut scene, &ui, cam, "restored"));
                    // Keep the tick, camera and both toggles fixed. The cached
                    // object pass must still pick up each display change.
                    if profile == "cozy"
                        && lang == Language::De
                        && size.h == 1080
                        && scale == UiScale::Largest
                    {
                        let check = |ui: &Interface, scene: &mut Renderer| {
                            let live =
                                scene.draw_live(cam, 0, &run, (&flags, &workers), ui, || None);
                            let hash = crc32fast::hash(bytemuck::cast_slice(live));
                            let fresh = scene.draw_play(cam, 0, &run, &flags, &workers, ui);
                            assert_eq!(hash, crc32fast::hash(bytemuck::cast_slice(fresh)));
                            hash
                        };
                        ui.change_language(
                            InterfaceArt::for_player(&root, &gfx, Language::En, run.campaign())
                                .unwrap(),
                        );
                        let english = check(&ui, &mut scene);
                        assert_ne!(both, english);
                        ui.set_ui_scale(UiScale::Original);
                        assert_ne!(english, check(&ui, &mut scene));
                    }
                    key(&mut ui, Key::C);
                    key(&mut ui, Key::S);
                    scale = scale.next();
                }
            }
        }
    }
    assert!(run.checkpoint() == before);
}

#[test]
#[ignore = "installed German Gold and Cozy HUD"]
fn visual_sakura_partial_hud_uses_installed_controls_and_labels() {
    use crate::render::Coverage;
    use std::fs;

    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let dir = std::env::temp_dir().join(format!("coloniae-hud-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::create_dir(dir.join("hud")).unwrap();
    for file in fs::read_dir("visuals/cozy/hud").unwrap() {
        let file = file.unwrap();
        fs::copy(file.path(), dir.join("hud").join(file.file_name())).unwrap();
    }
    fs::copy("visuals/cozy/menu/eczar.ttf", dir.join("eczar.ttf")).unwrap();
    fs::copy("visuals/cozy/fonts/nunito-bold.ttf", dir.join("nunito.ttf")).unwrap();
    fs::write(
        dir.join("profile.toml"),
        r#"
schema = 1
id = "cozy"
[hud]
directory = "hud"
font = "eczar.ttf"
reading_font = "nunito.ttf"
"#,
    )
    .unwrap();
    let pack = Visuals::load(VisualProfile::Cozy, &dir);
    fs::remove_dir_all(&dir).unwrap();
    let map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&root, map.set)
        .unwrap()
        .with_visuals(&pack.unwrap());
    let ui = Interface::new(InterfaceArt::load(&root, &gfx).unwrap());
    let mut scene = Renderer::new(&map.world, &gfx);
    scene.set_coverage(Coverage::All, None, None, Some(&ui));
    let mut report = vec![];
    scene.write_coverage(&mut report).unwrap();
    let report = String::from_utf8(report).unwrap();
    assert!(report.contains(",Fonts,hud.text,eczar.ttf,"));
    assert!(!report.contains(",Fonts,hud.reading,"));
    for id in [
        "iocon_178",
        "iocon_179",
        "iocon_200",
        "iocon_201",
        "iocon_300.full",
        "iocon_301.full",
    ] {
        assert!(report.contains(&format!(",Icons,{id},")), "{id}");
    }
}
