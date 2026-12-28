use super::*;

#[test]
fn menus_and_picking_follow_the_same_order() {
    let main = Page::Main.items(None);
    assert!(
        main == [
            Item::Open(Page::Campaigns),
            Item::Setup(StartScreen::Free),
            Item::Load,
            Item::Open(Page::Options),
            Item::Open(Page::Confirm)
        ]
    );
    let resume = Page::Main.items(Some(1));
    assert!(resume[0] == Item::Resume && resume[1..] == main);
    assert_eq!(Page::Campaigns.items(None).len(), CAMPAIGNS.len() + 1);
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
    let at = Duration::from_secs(5);
    let before = shell.draw(&mut menu, at).to_vec();
    let pointer = before.len() / 2;
    shell.key(&mut menu, Key::Enter);
    let during = shell.draw(&mut menu, at);
    for (a, b) in before
        .as_chunks::<854>()
        .0
        .iter()
        .zip(during.as_chunks::<854>().0)
    {
        assert_eq!(a[370..], b[370..]);
    }
    assert!(shell.draw(&mut menu, at + Duration::from_secs(1))[..pointer] != before[..pointer]);
    shell.key(&mut menu, Key::Enter);
    assert_eq!(menu.screen(), StartScreen::Roman);
    assert_eq!(
        shell.key(&mut menu, Key::Enter),
        Some(StartAction::Campaign(false, 1))
    );
    shell.input(&mut menu, None, false, true);
    shell.input(&mut menu, None, false, false);
    assert!(shell.page == Page::Campaigns);
    shell.key(&mut menu, Key::Down);
    shell.key(&mut menu, Key::Enter);
    assert_eq!(menu.screen(), StartScreen::World);
    assert_eq!(
        shell.key(&mut menu, Key::Enter),
        Some(StartAction::Campaign(true, 1))
    );
    menu.progress(1, 0b101, 0);
    shell.key(&mut menu, Key::Down);
    shell.key(&mut menu, Key::Down);
    assert!(matches!(menu.keyboard, Some(Action::Go(StartScreen::Main))));
    shell.key(&mut menu, Key::Right);
    assert_eq!(
        shell.key(&mut menu, Key::Enter),
        Some(StartAction::Campaign(true, 3))
    );
    shell.key(&mut menu, Key::Escape);
    shell.key(&mut menu, Key::Escape);
    assert_eq!(shell.draw(&mut menu, at), before);
    for down in [true, false] {
        shell.input(&mut menu, Some((174, 247)), down, false);
    }
    assert_eq!(menu.screen(), StartScreen::Free);
    // Switching to the keyboard before release must not toggle the row
    // that was originally pressed in the embedded Free Play panel.
    let roster = menu.free.active;
    let player = Some((107 + 175, 100));
    shell.input(&mut menu, player, true, false);
    assert!(matches!(menu.pressed, Some(Action::Participate(0))));
    shell.key(&mut menu, Key::Down);
    shell.input(&mut menu, player, false, false);
    assert_eq!(menu.free.active, roster);
    shell.input(&mut menu, None, false, false);
    assert!(matches!(
        shell.key(&mut menu, Key::Enter),
        Some(StartAction::Play(..))
    ));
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
    assert_eq!(shell.title(&de), "Die Siedler II");
    shell.key(&mut de, Key::Escape);
    shell.key(&mut de, Key::Escape);
    assert!(shell.items[shell.selected] == Item::Back);
    shell.key(&mut de, Key::Up);
    assert_eq!(shell.key(&mut de, Key::Enter), Some(StartAction::Quit));
    shell.enter(&mut de, Some(7));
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
