//! Exercise the live workshop controls on an independent Roman IV continuation.
use super::*;
use crate::logistics::Manage;
use context::Shared;

fn apply(run: &mut Replay, command: Command) {
    run.schedule(
        Stamp {
            tick: run.simulation().ticks() + 1,
            sequence: 0,
        },
        command,
    )
    .unwrap();
    assert_eq!(
        run.step()[0].outcome,
        crate::sim::replay::Outcome::Campaign(Ok(()))
    );
}

#[test]
#[ignore = "installed German Gold and private Roman IV siege save"]
fn visual_sakura_production() {
    use BuildingKind::*;
    let Some(file) = std::env::var_os("S2_SIEGE_SAVE") else {
        return;
    };
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let load = || Save::read(Path::new(&file)).unwrap();
    let save = load();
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
    let flags = FlagSprites::load(&root, m.set).unwrap();
    for (profile, visuals) in [("gold", Visuals::default()), ("cozy", cozy())] {
        let gears = visuals
            .hud
            .as_ref()
            .is_some_and(|h| h.window_icons(24).is_some());
        let gfx = Graphics::load(&root, m.set).unwrap().with_visuals(&visuals);
        let workers = Workers::load(&root, &gfx, &flags).unwrap();
        for scale in 1..=3 {
            let size = Resolution {
                w: 640 * scale,
                h: 480 * scale,
            };
            let mut ui = Interface::with_resolution(
                InterfaceArt::for_player(&root, &gfx, Language::De, base.campaign()).unwrap(),
                size,
            );
            ui.set_ui_scale(UiScale::Auto);
            assert_eq!(ui.size, Resolution::VGA);
            if gears {
                // A direct installed draw must fail even if its art is available.
                ui.art.icons.remove(&178);
                ui.art.icons.remove(&179);
                ui.art.icons.remove(&200);
                ui.art.icons.remove(&201);
                ui.art.sprites.remove("iocon_300");
                ui.art.sprites.remove("iocon_301");
            }
            let mut scene = Renderer::with_resolution(base.world(), &gfx, size);
            for kind in [
                Sawmill, IronMine, Farm, Smelter, Shipyard, Catapult, Forester, Metalworks,
                Storehouse, Guardhouse,
            ] {
                let mut run = load().resume(&base).unwrap();
                let b = run
                    .logistics()
                    .unwrap()
                    .buildings()
                    .find(|b| b.kind == kind)
                    .unwrap();
                let (at, flag) = (b.position, b.flag);
                // Toggle both ways at zero productivity and with a nonzero history.
                match kind {
                    IronMine => assert_eq!(b.productivity, 0),
                    Metalworks => assert!(b.productivity > 0),
                    _ => {}
                }
                let ships = run.campaign().unwrap().building_ships(at);
                let mut cam = Camera::at_site(run.world(), run.network(), at).with_resolution(size);
                ui.after_load();
                click(&mut ui, &run, &mut cam, &flags, Resolution::VGA.center());
                assert_eq!(ui.selection(), Some(at), "{kind:?}");
                let mut frame = |ui: &Interface, run: &Replay, cam, tag: &str| {
                    let name = format!("{profile}-{kind:?}-{tag}");
                    let rgb = scene.draw_play(cam, 0, run, &flags, &workers, ui);
                    capture(Language::De, size, &name, rgb);
                    eprintln!(
                        "{scale} {name} {:08x}",
                        crc32fast::hash(bytemuck::cast_slice(rgb))
                    );
                };
                if matches!(kind, Storehouse | Guardhouse | Catapult) {
                    assert!(!ui.menu().unwrap().buttons.iter().any(|b| b.tip == 545));
                    frame(&ui, &run, cam, "normal");
                    if kind == Guardhouse {
                        for _ in 0..2 {
                            let on = run.logistics().unwrap().management().coins(flag);
                            let menu = ui.menu().unwrap();
                            let coin = menu.buttons.iter().find(|b| b.tip == 273).unwrap();
                            assert!(coin.rect == Rect(90, 147, 32, 32));
                            assert!(matches!(coin.icon, Icon::Coin(value) if value == on));
                            let p = ui.layout.screen(menu.absolute(coin.rect).center());
                            let state = if on { "coins-on" } else { "coins-off" };
                            ui.input(&run, &mut cam, &flags, None, false, false);
                            frame(&ui, &run, cam, state);
                            for down in [false, true] {
                                assert_eq!(
                                    ui.input(&run, &mut cam, &flags, Some(p), down, false),
                                    None
                                );
                                assert!(ui.menu().unwrap().hover);
                                let tag = if down { "held" } else { "hover" };
                                frame(&ui, &run, cam, &format!("{state}-{tag}"));
                            }
                            let order = Command::Manage(Manage::Coins(flag, !on));
                            assert_eq!(
                                ui.input(&run, &mut cam, &flags, Some(p), false, false),
                                Some(order.clone())
                            );
                            apply(&mut run, order);
                            let bytes = Save::capture(&run, save.map(), save.scenario())
                                .unwrap()
                                .encode()
                                .unwrap();
                            run = Save::decode(&bytes).unwrap().resume(&base).unwrap();
                            assert_eq!(run.logistics().unwrap().management().coins(flag), !on);
                            ui.after_load();
                            click(&mut ui, &run, &mut cam, &flags, Resolution::VGA.center());
                        }
                    }
                    if kind != Catapult {
                        continue;
                    }
                    // Reproduce the legacy stopped state. Resume is the only UI action.
                    apply(&mut run, Command::Manage(Manage::Production(flag, false)));
                    ui.refresh_windows(&run);
                }
                for _ in 0..2 {
                    let on = run.logistics().unwrap().management().producing(flag);
                    let state = if on { "enabled" } else { "stopped" };
                    let menu = ui.menu().unwrap();
                    let b = menu.buttons.iter().find(|b| b.tip == 545).unwrap();
                    let expected = if on {
                        Shared::ProductionEnabled
                    } else {
                        Shared::ProductionStopped
                    };
                    assert!(matches!(b.icon, Icon::Shared(key) if key == expected));
                    let x = if kind == Shipyard { 144 } else { 90 };
                    assert!(b.rect == Rect(x, 147, 32, 32));
                    let p = ui.layout.screen(menu.absolute(b.rect).center());
                    ui.input(&run, &mut cam, &flags, None, false, false);
                    frame(&ui, &run, cam, state);
                    for down in [false, true] {
                        assert_eq!(ui.input(&run, &mut cam, &flags, Some(p), down, false), None);
                        assert!(ui.menu().unwrap().hover);
                        if matches!(kind, Shipyard | Sawmill | Catapult) {
                            let tag = if down { "held" } else { "hover" };
                            frame(&ui, &run, cam, &format!("{state}-{tag}"));
                        }
                    }
                    let command = Command::Manage(Manage::Production(flag, !on));
                    assert_eq!(
                        ui.input(&run, &mut cam, &flags, Some(p), false, false),
                        Some(command.clone())
                    );
                    apply(&mut run, command);
                    ui.refresh_windows(&run);
                    assert!(!ui.menu().unwrap().hover);
                    assert_eq!(run.logistics().unwrap().management().producing(flag), !on);
                    if kind == Catapult {
                        assert!(!ui.menu().unwrap().buttons.iter().any(|b| b.tip == 545));
                        break;
                    }
                    if kind == Shipyard {
                        assert_eq!(run.campaign().unwrap().building_ships(at), ships);
                    }
                }
                if kind == Shipyard {
                    let producing = run.logistics().unwrap().management().producing(flag);
                    let check_order = |ui: &Interface, run: &Replay, expected| {
                        assert_eq!(run.campaign().unwrap().building_ships(at), expected);
                        assert_eq!(
                            run.logistics().unwrap().management().producing(flag),
                            producing
                        );
                        let menu = ui.menu().unwrap();
                        let selector = menu.buttons.iter().find(|b| b.tip == 519).unwrap();
                        let mode = if expected {
                            Shared::ShipMode
                        } else {
                            Shared::BoatMode
                        };
                        assert!(selector.rect == Rect(90, 147, 48, 32));
                        assert!(matches!(selector.icon, Icon::Shared(key) if key == mode));
                        ui.layout.screen(menu.absolute(selector.rect).center())
                    };
                    let p = check_order(&ui, &run, ships);
                    assert_eq!(ui.input(&run, &mut cam, &flags, Some(p), true, false), None);
                    frame(&ui, &run, cam, "mode-held");
                    let command = Command::Campaign(Order::Ships(at));
                    assert_eq!(
                        ui.input(&run, &mut cam, &flags, Some(p), false, false),
                        Some(command.clone())
                    );
                    apply(&mut run, command);
                    // Preserve the order and independent production switch on reload.
                    let bytes = Save::capture(&run, save.map(), save.scenario())
                        .unwrap()
                        .encode()
                        .unwrap();
                    let restored = Save::decode(&bytes).unwrap().resume(&base).unwrap();
                    assert!(restored.checkpoint() == run.checkpoint());
                    run = restored;
                    ui.after_load();
                    click(&mut ui, &run, &mut cam, &flags, Resolution::VGA.center());
                    let p = check_order(&ui, &run, !ships);
                    frame(&ui, &run, cam, "mode-changed");
                    assert_eq!(ui.input(&run, &mut cam, &flags, Some(p), true, false), None);
                    frame(&ui, &run, cam, "mode-changed-held");
                    let back = ui
                        .input(&run, &mut cam, &flags, Some(p), false, false)
                        .unwrap();
                    assert_eq!(back, Command::Campaign(Order::Ships(at)));
                    apply(&mut run, back);
                    ui.refresh_windows(&run);
                    check_order(&ui, &run, ships);
                }
            }
        }
    }
}
