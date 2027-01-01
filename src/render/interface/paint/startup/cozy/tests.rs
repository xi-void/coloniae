use super::*;

#[test]
fn menus_and_picking_follow_the_same_order() {
    let main = Page::Main.items(None);
    assert!(
        main == [
            Item::Campaigns,
            Item::Browse(View::Maps),
            Item::Load,
            Item::Open(Page::Options),
            Item::Open(Page::Confirm)
        ]
    );
    let resume = Page::Main.items(Some(1));
    assert!(resume[0] == Item::Campaigns && resume[1] == Item::Resume && resume[2..] == main[1..]);

    for mode in Resolution::ALL {
        let (w, h) = mode.size();
        for n in 2..=8 {
            let layout = Layout::new((w, h), n);
            let mut rows = Vec::new();
            for y in 0..h as i32 {
                let x = (w as i32 * 207 / 1000).max(h as i32 * 139 / 480);
                if let Some(row) = layout.hit((x, y)) {
                    if rows.last() != Some(&row) {
                        rows.push(row)
                    }
                    assert_eq!(layout.hit((0, y)), None);
                }
            }
            assert_eq!(rows, (0..n).collect::<Vec<_>>())
        }
    }
}

#[test]
#[ignore = "installed German Gold and external Cozy menu"]
fn cozy_launcher_actions_and_uninterrupted_scene() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut shell = CozyMenu::load(Path::new("visuals/cozy")).unwrap();
    let mut menu = Startup::localized(&root, Language::En).unwrap();
    menu.set_resolution(3);
    shell.enter(&mut menu, None);
    assert_eq!(shell.title(&menu), "Coloniae II");
    let at = Duration::from_secs(5);
    let before = shell.draw(&mut menu, at).to_vec();
    shell.key(&mut menu, Key::Enter);
    assert_eq!(menu.screen(), StartScreen::Campaigns);
    shell.key(&mut menu, Key::Down);
    shell.key(&mut menu, Key::Enter);
    let during = shell.draw(&mut menu, at).to_vec();
    assert_ne!(before[50], during[50]); // dimmed
    assert_ne!(shell.draw(&mut menu, at + Duration::from_secs(1)), during);
    assert_eq!(shell.key(&mut menu, Key::Enter), None);
    assert_eq!(
        shell.key(&mut menu, Key::Enter),
        Some(StartAction::Campaign(false, 1))
    );
    shell.key(&mut menu, Key::Down);
    shell.key(&mut menu, Key::Down);
    assert_eq!(menu.roman, 1); // wraps over the two available chapters
    menu.progress(7, 0b101, 1);
    shell.roman_completed(2);
    assert_eq!(shell.browser.roman_completed, 2);
    assert_eq!(menu.roman, 3);
    shell.key(&mut menu, Key::Home);
    assert_eq!(menu.roman, 1);
    shell.key(&mut menu, Key::End);
    assert_eq!(menu.roman, 3);
    shell.draw(&mut menu, at);
    for key in [Key::Tab, Key::Enter, Key::Down, Key::Enter] {
        assert_eq!(shell.key(&mut menu, key), None);
    }
    assert!(shell.browser.world);
    assert_eq!(menu.world, 3);
    shell.key(&mut menu, Key::Right);
    assert_eq!(menu.world, 1);
    shell.key(&mut menu, Key::Right);
    shell.key(&mut menu, Key::Enter);
    assert_eq!(
        shell.key(&mut menu, Key::Enter),
        Some(StartAction::Campaign(true, 3))
    );
    shell.input(&mut menu, None, false, true);
    shell.input(&mut menu, None, false, false);
    assert_eq!(menu.screen(), StartScreen::Campaigns);
    shell.key(&mut menu, Key::Escape);
    assert_eq!(shell.draw(&mut menu, at), before);
    for down in [true, false] {
        shell.input(&mut menu, Some((174, 247)), down, false);
    }
    assert_eq!(shell.browser.view, Some(View::Maps));
    for c in "karte01.wld".chars() {
        shell.text(c)
    }
    shell.draw(&mut menu, at);
    assert!(shell.browser.maps.selected.is_some());
    // Both favourite buttons and each team's anchor must be reachable
    // independently. Tab must keep advancing all the way to Next.
    let tab_to_next = |shell: &mut CozyMenu, menu: &mut Startup| {
        let mut visited = Vec::new();
        loop {
            assert_eq!(shell.key(menu, Key::Tab), None);
            let target = shell.browser.focus.unwrap();
            if target == browser::Target::Next {
                break;
            }
            assert!(!visited.contains(&target), "focus loop at {target:?}");
            visited.push(target);
        }
    };
    tab_to_next(&mut shell, &mut menu);
    shell.key(&mut menu, Key::Enter);
    assert_eq!(shell.browser.view, Some(View::Players));
    shell.draw(&mut menu, at);
    tab_to_next(&mut shell, &mut menu);
    let roster = shell.browser.setup;
    let player = Some((151, 160));
    shell.input(&mut menu, player, true, false);
    assert!(shell.browser.held.is_some());
    shell.key(&mut menu, Key::Down);
    shell.input(&mut menu, player, false, false);
    assert!(shell.browser.popup.is_none());
    assert_eq!(shell.browser.setup, roster);
    shell.key(&mut menu, Key::Escape);
    assert_eq!(shell.browser.maps.filters.query, "karte01.wld");
    shell.key(&mut menu, Key::Enter);
    shell.key(&mut menu, Key::Enter);
    assert!(matches!(
        shell.key(&mut menu, Key::Enter),
        Some(StartAction::Play(..))
    ));
    shell.key(&mut menu, Key::Escape);
    shell.key(&mut menu, Key::Escape);
    shell.key(&mut menu, Key::Down);
    assert_eq!(shell.key(&mut menu, Key::Enter), Some(StartAction::Load));
    shell.refresh_resume(Some(5));
    assert_eq!(shell.key(&mut menu, Key::Enter), Some(StartAction::Load));
    shell.refresh_resume(None);
    assert_eq!(shell.key(&mut menu, Key::Enter), Some(StartAction::Load));
    for key in [Key::Down, Key::Enter, Key::Enter, Key::Down] {
        shell.key(&mut menu, key);
    }
    assert_eq!(
        shell.key(&mut menu, Key::Enter),
        Some(StartAction::ChooseLanguage(Language::De))
    );
    shell.setting_failed(&mut menu, &StartAction::ChooseLanguage(Language::De));
    assert_eq!(menu.message, Some("startup.language_error"));
    assert!(shell.items[shell.selected] == Item::Open(Page::Language));
    assert_eq!(menu.language(), Language::En);
    shell.setting_failed(&mut menu, &StartAction::VisualStyle);
    assert_eq!(menu.message, Some("startup.style_error"));
    assert_eq!(
        shell.key(&mut menu, Key::Enter),
        Some(StartAction::VisualStyle)
    );
    assert!(menu.message.is_none());
    let mut de = Startup::localized(&root, Language::De).unwrap();
    de.set_resolution(3);
    shell.localized(&mut de);
    assert_eq!(shell.title(&de), "Coloniae II");
    shell.key(&mut de, Key::Escape);
    shell.key(&mut de, Key::Escape);
    assert!(shell.items[shell.selected] == Item::Back);
    shell.key(&mut de, Key::Up);
    assert_eq!(shell.key(&mut de, Key::Enter), Some(StartAction::Quit));
    shell.enter(&mut de, Some(7));
    shell.key(&mut de, Key::Down);
    assert_eq!(shell.key(&mut de, Key::Enter), Some(StartAction::Slot(7)));
    shell.refresh_resume(Some(4));
    assert_eq!(shell.key(&mut de, Key::Enter), Some(StartAction::Slot(4)));
    shell.refresh_resume(None);
    assert!(shell.items == Page::Main.items(None));
    assert_eq!(shell.selected, 0);
    shell.animated = false;
    let still = shell.draw(&mut de, Duration::ZERO).to_vec();
    assert_eq!(shell.draw(&mut de, at), still);
    shell.animated = true;
    assert!(shell.draw(&mut de, at) != still);
}

#[test]
#[ignore = "installed German Gold and external Cozy menu"]
fn save_controls_follow_the_selected_slot_across_sort_and_refresh() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut menu = Startup::localized(&root, Language::En).unwrap();
    let mut shell = CozyMenu::load(Path::new("visuals/cozy")).unwrap();
    shell.enter(&mut menu, None);
    let entries = |generation: u32| {
        (0..10)
            .map(|slot| CozySave {
                slot,
                fingerprint: Some(generation + slot as u32),
                serial: slot as u64 + 1,
                modified: None,
                title: vec![b'A' + slot as u8],
                map: Some("example.wld".into()),
                mission: None,
                tick: 0,
                cast: None,
                image: None,
            })
            .collect()
    };
    shell.open_saves(&mut menu, entries(10));
    shell.draw(&mut menu, Duration::ZERO);
    for key in [
        Key::Down,
        Key::Tab,
        Key::Tab,
        Key::Enter,
        Key::Down,
        Key::Enter,
    ] {
        assert_eq!(shell.key(&mut menu, key), None);
    }
    let saves = &shell.browser.saves;
    assert_eq!(saves.selected_slot(), Some(8));
    assert_eq!(saves.visible[saves.top + 4], 8);
    assert_eq!(shell.expected_snapshot(), Some(18));
    // Refresh after a failed launch must require an explicit new confirmation.
    shell.open_saves(&mut menu, entries(20));
    assert_eq!(menu.message, Some("browser.changed"));
    assert_eq!(shell.expected_snapshot(), Some(28));
    assert_eq!(shell.key(&mut menu, Key::Enter), None);
    assert_eq!(shell.key(&mut menu, Key::Enter), Some(StartAction::Slot(8)));
    shell.open_saves(&mut menu, Vec::new());
    assert_eq!(menu.message, Some("browser.changed"));
    assert_eq!(shell.expected_snapshot(), None);
    assert_eq!(shell.key(&mut menu, Key::Enter), None);
    assert_eq!(shell.key(&mut menu, Key::Enter), None);
}

#[test]
#[ignore = "external Cozy background"]
fn rotor_stays_on_the_axle_for_a_full_turn() {
    // At 1920 × 1080 the axle projects to (1642, 360).
    let dir = visual::directory(Path::new("visuals/cozy")).unwrap();
    let mut scene = Scene::load(&dir).unwrap();
    let mut hub = Vec::new();
    for frame in 0..16 {
        scene.draw(
            Resolution::ALL[6],
            Duration::from_secs_f64(frame as f64 * 0.9375),
            true,
            false,
        );
        let point = |x: usize, y: usize| scene.pixels[y * 1920 + x];
        // Opaque cap around the pin, with a warmer rim than the green dome.
        assert!((point(1642, 360) >> 16 & 255) > (point(1642, 360) & 255));
        hub.push(point(1650, 360));
    }
    assert!(hub.windows(2).any(|p| p[0] != p[1]));
}

#[test]
#[ignore = "installed German Gold and external Cozy menu"]
fn visual_sakura_menu_pointer() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut menu = Startup::localized(&root, Language::En).unwrap();
    let mut shell = CozyMenu::load(Path::new("visuals/cozy")).unwrap();
    shell.enter(&mut menu, None);
    for index in [3, 6] {
        menu.set_resolution(index);
        let size = Resolution::ALL[index];
        let time = Duration::ZERO;
        shell.animated = false;
        shell.cursor(None);
        let plain = shell.draw(&mut menu, time).to_vec();
        let point = (size.w / 2, size.h / 2);
        let tip = (point.1 * size.w + point.0) as usize;
        shell.input(&mut menu, Some(point), false, false);
        let hover = shell.draw(&mut menu, time).to_vec();
        assert_ne!(plain[tip], hover[tip]);
        shell.input(&mut menu, Some(point), true, false);
        assert!(hover == shell.draw(&mut menu, time));
        shell.input(&mut menu, Some((size.w - 1, size.h - 1)), false, false);
        assert_eq!(shell.draw(&mut menu, time)[tip], plain[tip]);
        assert!(!shell.cursor(None));
        assert!(plain == shell.draw(&mut menu, time));

        // The GL pass ends with precisely the same premultiplied samples
        // and fingertip as the software pass, even with a cached foreground.
        shell.animated = true;
        assert!(shell.cursor(Some(point)));
        let hand = shell.hand.as_ref().unwrap();
        let pixels = hand.pixels.clone();
        let at = [
            (point.0 - hand.tip[0]) as f32,
            (point.1 - hand.tip[1]) as f32,
        ];
        for _ in 0..2 {
            let Pixels::Composed(_, layers) = shell.compose(&mut menu, time, true) else {
                panic!()
            };
            assert_eq!(
                layers
                    .iter()
                    .filter(|d| Arc::ptr_eq(&d.pixels, &pixels))
                    .count(),
                1
            );
            assert_eq!(layers.last().unwrap().at, at);
        }
    }
}
