use super::*;
use crate::render::ENTRY_COUNT;
use minifb::Key;
use std::env;

fn click(menu: &mut Startup, x: i32, y: i32) -> Option<StartAction> {
    assert_eq!(menu.input(Some((x, y)), true, false), None);
    menu.input(Some((x, y)), false, false)
}

#[test]
#[ignore = "requires German Gold game files"]
fn free_mouse_setup_switches_player_slot_leaders_stock_rules_and_start() {
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mut m = Startup::load(&root).unwrap();
    m.key(Key::Space);
    click(&mut m, 120, 265);
    let pristine = m.draw().to_vec();
    assert_eq!(m.free.players(), 4);
    click(&mut m, 170, 160);
    assert_eq!(m.free.players(), 3);
    assert_eq!(m.hit((250, 160)), None);
    click(&mut m, 170, 160);
    assert_eq!(m.free.players(), 4);
    click(&mut m, 260, 130);
    assert_eq!(m.free.leaders[1], 7);
    click(&mut m, 480, 100);
    assert_eq!(click(&mut m, 100, 423), None);
    click(&mut m, 480, 130);
    assert_eq!(m.free.human, Some(1));
    for (x, y) in [(120, 390), (300, 350), (300, 390), (470, 350), (470, 390)] {
        click(&mut m, x, y);
    }
    assert_eq!(
        (m.free.alliances, m.free.goal, m.free.stock),
        (1, 1, Stock::High)
    );
    assert!(!m.free.explore && m.free.randomized());
    assert_ne!(m.draw(), pristine);
    let expected = StartAction::Play("DATA/MAPS4/KARTE01.WLD".into(), m.free);
    assert_eq!(click(&mut m, 100, 423), Some(expected));
}

#[test]
#[ignore = "requires German Gold game files"]
fn free_der_ring_player_rows_and_controls_match_german_dos() {
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mut m = Startup::load(&root).unwrap();
    m.key(Key::Space);
    click(&mut m, 120, 265);
    // CRC over RGB rows from DOSBox Gold V1.51. Avoid moving hand
    // position and the historical DOS memory estimate.
    for (cycle, (players, controls)) in [
        (0xe17d5277, 0x70d496b2),
        (0xe17d5277, 0xfd69076f),
        (0xb028d75d, 0x806d7d1c),
    ]
    .into_iter()
    .enumerate()
    {
        if cycle != 0 {
            for (x, y) in [(120, 390), (300, 350), (300, 390)] {
                click(&mut m, x, y);
            }
        }
        if cycle == 1 {
            for y in [350, 390] {
                click(&mut m, 470, y);
            }
        }
        if cycle == 2 {
            for y in [130, 190] {
                click(&mut m, 260, y);
            }
        }
        m.input(Some((120, 270)), false, false);
        let frame = m.draw();
        for (start, end, expected) in [(0, 219, players), (318, 435, controls)] {
            let mut crc = crc32fast::Hasher::new();
            for pixel in &frame[start * 640..end * 640] {
                crc.update(&pixel.to_be_bytes()[1..]);
            }
            assert_eq!(crc.finalize(), expected, "cycle {cycle}, y={start}");
        }
    }
}

#[test]
fn scroll_track_has_a_bounded_last_page_even_with_empty_categories() {
    assert_eq!(scroll_top(270, 0), 0);
    for range in [1, 6, 9, 83, 4084] {
        assert_eq!(scroll_top(120, range), 0);
        assert_eq!(scroll_top(310, range), range);
        assert!((120..310).map(|y| scroll_top(y, range)).is_sorted());
    }
}

#[test]
fn browse_headers_are_sorted_and_not_treated_as_complete_worlds() {
    use std::fs;
    let base = env::temp_dir().join(format!("coloniae-picker-{}", std::process::id()));
    fs::create_dir(&base).unwrap();
    let dir = base.join("WORLDS");
    fs::create_dir(&dir).unwrap();
    let mut h = [0; 56];
    h[..10].copy_from_slice(b"WORLD_V1.0");
    h[10..13].copy_from_slice(b"ABC");
    h[30] = 64;
    h[32] = 48;
    h[35] = 2;
    for name in ["Z.swd", "b.SWD", "x.sav"] {
        fs::write(dir.join(name), h).unwrap();
    }
    h[35] = 8;
    fs::write(dir.join("a.swd"), h).unwrap();
    fs::write(dir.join("broken.swd"), [0]).unwrap();
    let maps = maps::catalogue(&base, "WORLDS", "swd");
    assert_eq!(maps.len(), 2);
    assert_eq!(&maps[0].name, b"b");
    assert_eq!(&maps[1].title, b"ABC");
    assert_eq!(
        (maps[1].width, maps[1].height, maps[1].players),
        (64, 48, 2)
    );
    assert!(crate::assets::Map::load(&base.join(&maps[0].path)).is_err());
    fs::remove_dir_all(base).unwrap();
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_menu_pages_unlocks_selection_modal_errors_and_return() {
    use StartAction::*;
    use StartScreen::*;
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mut m = Startup::load(&root).unwrap();
    assert_eq!(m.screen(), Title);
    let title = m.draw().to_vec();
    assert_eq!(title.len(), 640 * 480);
    // Title click and drag-off must not activate a control on the next page.
    assert_eq!(click(&mut m, 128, 150), None);
    assert_eq!(m.screen(), Main);
    m.input(Some((120, 150)), true, false);
    assert_eq!(m.input(Some((120, 390)), false, false), None);
    assert_eq!(m.screen(), Main);
    let main = m.draw().to_vec();
    assert_ne!(title, main);
    assert_eq!(m.draw(), main);
    assert_eq!(click(&mut m, 129, 195), Some(Resume));
    assert_eq!(click(&mut m, 129, 230), Some(Load));
    let mut entries = std::array::from_fn::<_, ENTRY_COUNT, _>(|_| FileEntry::Empty);
    entries[3] = FileEntry::Saved(b"test".to_vec());
    m.open_load(FileDialog::new(FileMode::Load, entries, Interval::Off));
    assert_ne!(m.draw(), main);
    assert_eq!(click(&mut m, 300, 110), None);
    assert_eq!(click(&mut m, 300, 177), Some(Slot(3)));
    m.failed();
    assert!(m.dialog().is_some());
    m.input(Some((255, 193)), false, true);
    assert!(m.dialog().is_none());
    m.input(None, false, false);
    click(&mut m, 130, 160);
    assert_eq!(m.screen(), Campaigns);
    assert_eq!(m.buttons().len(), 3); // Roman, World, Back without any books
    click(&mut m, 315, 135);
    assert_eq!(m.screen(), Roman);
    m.draw();
    click(&mut m, 315, 159);
    assert_eq!(m.screen(), Chapters);
    for chapter in 1..=10 {
        let p = (315, 135 + 25 * (i32::from(chapter) - 1));
        assert_eq!(m.hit(p), (chapter <= 2).then_some(Action::Chapter(chapter)));
        if chapter > 2 {
            assert_eq!(click(&mut m, p.0, p.1), None);
            assert_eq!(m.screen(), Chapters);
        }
    }
    click(&mut m, 315, 157);
    assert_eq!(m.screen(), Roman);
    assert_eq!(click(&mut m, 315, 270), Some(Campaign(false, 2)));
    m.returned(Some((false, 2)));
    assert_eq!(
        m.screen(),
        Victory {
            world: false,
            chapter: 2
        }
    );
    m.draw();
    m.key(Key::Space);
    click(&mut m, 120, 160);
    click(&mut m, 315, 160);
    assert_eq!(m.screen(), World);
    let atlas = m.draw().to_vec();
    // The sea outside the silhouettes must leave SETUP990 visible.
    let background = &m.pages[&990];
    assert_eq!(
        atlas[30 * 640 + 64],
        background.palette[background.pixels[30 * 640 + 64] as usize]
    );
    for n in 1..=9 {
        let (x, y) = (30..370)
            .flat_map(|y| (64..576).map(move |x| (x, y)))
            .find(|&p| m.atlas.hit(p, 511) == Some(n))
            .unwrap();
        m.progress(1, 1, 0);
        click(&mut m, x, y);
        assert_eq!(click(&mut m, 300, 390), Some(Campaign(true, 1)));
        m.progress(1, 511, 0);
        click(&mut m, x, y);
        assert_eq!(click(&mut m, 300, 390), Some(Campaign(true, n)));
        assert_eq!(
            m.loading(&root, 0, Some((true, n)), 0, b"World")
                .unwrap()
                .len(),
            640 * 480
        );
    }
    m.progress(1, 511, 511);
    assert_ne!(m.draw(), atlas);
    for end in [(true, 9), (false, 10)] {
        m.returned(Some(end));
        m.draw();
        m.key(Key::Enter);
        assert_eq!(m.screen(), Main);
    }
    click(&mut m, 105, 300);
    m.draw();
    click(&mut m, 300, 160);
    assert_eq!(m.screen(), Resolution);
    m.draw();
    click(&mut m, 300, 180);
    assert_eq!(m.size(), (800, 600));
    assert_eq!(m.screen(), Options);
    m.key(Key::Escape);
    click(&mut m, 120, 265);
    assert_eq!(m.screen(), Free);
    m.draw();
    click(&mut m, 110, 350);
    assert_eq!(m.screen(), Maps);
    m.draw();
    assert_eq!(m.entries().len(), 12);
    click(&mut m, 222, 110);
    assert_eq!(m.screen(), Maps);
    click(&mut m, 360, 158);
    assert_eq!(m.picker.group, 1);
    m.input(Some((314, 275)), true, false);
    m.input(Some((314, 279)), true, false);
    m.input(Some((314, 279)), false, false);
    assert_eq!(m.picker.top, m.entries().len() - 12);
    m.key(Key::Escape);
    assert_eq!(m.chosen, (2, 0));
    click(&mut m, 110, 350);
    click(&mut m, 249, 145);
    click(&mut m, 370, 248);
    click(&mut m, 300, 390);
    assert_eq!(m.free.stock, Stock::High);
    let expected = Play("DATA/MAPS4/KARTE02.WLD".into(), m.free);
    assert_eq!(click(&mut m, 100, 423), Some(expected));
    m.returned(None);
    assert_eq!(m.screen(), Main);
    assert_eq!(m.key(Key::Escape), Some(Quit));
    let without = m.loading(&root, 0, None, 0, b"").unwrap().to_vec();
    let banner = m.loading(&root, 0, None, 0, b"Test").unwrap();
    assert_eq!(&banner[..429 * 640], &without[..429 * 640]);
    assert_ne!(
        &banner[429 * 640..443 * 640],
        &without[429 * 640..443 * 640]
    );
    assert_eq!(&banner[443 * 640..], &without[443 * 640..]);
    for set in 0..=2 {
        for phase in 0..5 {
            let picture = m.loading(&root, set, None, phase, b"Test").unwrap();
            assert_ne!(title, picture);
        }
    }
}

// CRC32 over row-major RGB, from fixed regions of German DOS V1.51
// captures. Exclude moving pointers. The Roman list includes all ten rows.
#[test]
#[ignore = "requires German Gold game files"]
fn installed_menu_matches_dos_regions() {
    use StartScreen::*;
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mut m = Startup::load(&root).unwrap();
    m.input(Some((0, 0)), false, false);
    for (page, x, y, w, h, expected) in [
        (Title, 0, 0, 640, 480, 0xed6c39c4),
        (Maps, 214, 101, 213, 278, 0xe0cda0b4),
        // The new menu intentionally changes the controls below this
        // strip. The logo and backdrop use the pre-change native capture.
        (Main, 0, 0, 640, 140, 0x670792f2),
        (Roman, 180, 0, 460, 480, 0x2cb918ae),
        (Chapters, 170, 125, 300, 245, 0x9539a10e),
        (World, 180, 30, 396, 340, 0xec74e9f5),
    ] {
        m.go(page);
        if page == Main {
            m.input(None, false, false);
        }
        let frame = m.draw();
        let mut digest = crc32fast::Hasher::new();
        for row in y..y + h {
            let begin = row * 640 + x;
            for pixel in &frame[begin..begin + w] {
                digest.update(&pixel.to_be_bytes()[1..]);
            }
        }
        assert_eq!(digest.finalize(), expected, "{page:?}");
    }
}

#[test]
fn roman_choices_preserve_history_and_do_not_advance_the_suggestion() {
    assert_eq!(roman_selection(0), (3, 1));
    assert_eq!(roman_selection(1), (3, 1));
    assert_eq!(roman_selection(3), (3, 2));
    assert_eq!(roman_selection(5), (7, 3));
    assert_eq!(roman_selection(0b10001), (0b10011, 5));
    assert_eq!(roman_selection(0x03ff), (0x03ff, 10));
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_menu_roman_keyboard_respects_selection_and_locked_gaps() {
    use StartScreen::*;
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mut m = Startup::load(&root).unwrap();
    m.progress(1, 1, 0);
    m.input(Some((0, 0)), false, false);
    m.key(Key::Space);
    for page in [Campaigns, Roman, Chapters] {
        m.key(Key::Down);
        m.key(Key::Enter);
        assert_eq!(m.screen(), page);
    }
    let idle = m.draw().to_vec();
    m.key(Key::Down);
    m.input(Some((0, 0)), false, false);
    assert_ne!(m.draw(), idle);
    m.key(Key::Down);
    assert_eq!(m.keyboard, Some(Action::Chapter(2)));
    m.key(Key::Escape);
    assert_eq!(m.key(Key::Enter), Some(StartAction::Campaign(false, 1)));

    m.progress(0b1001, 1, 0);
    click(&mut m, 315, 159);
    assert_eq!(m.roman, 4);
    m.key(Key::Up);
    assert_eq!(m.keyboard, Some(Action::Chapter(2)));
    m.key(Key::Down);
    assert_eq!(m.keyboard, Some(Action::Chapter(4)));
    m.input(Some((315, 160)), false, false);
    assert_eq!(m.keyboard, None);
    m.key(Key::Up);
    m.key(Key::NumPadEnter);
    assert_eq!(m.screen(), Roman);
    assert_eq!(m.key(Key::Enter), Some(StartAction::Campaign(false, 2)));
}

#[test]
#[ignore = "requires German and English Gold and the external v1 Die Schuhe campaign"]
fn installed_menu_campaign_progression_and_localized_frames() {
    use crate::assets::{locale, native, Language};
    use crate::render::interface::acceptance::capture;
    use StartScreen::{Campaigns, Chapters, Main, Missions, Roman, World};
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let listings: Vec<_> = native::discover()
        .iter()
        .map(|b| b.listing(|_| false))
        .collect();
    let i = listings
        .iter()
        .position(|b| b.missions[0].key.campaign == "tyrannus")
        .unwrap();
    let book = &listings[i];
    let encoded = |s: &str| {
        s.chars()
            .map(|c| locale::code(c).unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(book.title, encoded("Die Rüstung des Tyrannus"));
    assert_eq!(book.missions.len(), ROWS);
    assert_eq!(book.missions[0].label, b"I - Die Schuhe");
    assert_eq!(book.missions[9].label, b"X - Die Halskette");
    assert!(book.missions[0].implemented && book.missions[0].unlocked);
    assert!(book.missions[1..]
        .iter()
        .all(|m| !m.implemented && !m.unlocked));
    for lang in [Language::De, Language::En] {
        let mut m = Startup::localized(&root, lang).unwrap();
        m.campaigns(listings.clone());
        let shot = |m: &mut Startup, name| {
            m.input(None, false, false);
            capture(lang, Resolution::VGA, name, m.draw());
        };
        m.key(Key::Space);
        assert_eq!(m.buttons().len(), 8);
        assert_eq!(m.buttons().last().unwrap().action, Action::Quit);
        shot(&mut m, "campaign-main");
        click(&mut m, 120, 160);
        assert_eq!(m.screen(), Campaigns);
        assert_eq!(m.list(), Some((0, 2 + listings.len())));
        shot(&mut m, "campaign-list");
        click(&mut m, 320, 135);
        assert_eq!(m.screen(), Roman);
        shot(&mut m, "campaign-roman");
        click(&mut m, 320, 160);
        assert_eq!(m.screen(), Chapters);
        shot(&mut m, "campaign-chapters");
        m.key(Key::Escape);
        assert_eq!(m.screen(), Roman);
        click(&mut m, 320, 450);
        assert_eq!(m.screen(), Campaigns);
        click(&mut m, 320, 160);
        assert_eq!(m.screen(), World);
        shot(&mut m, "campaign-world");
        click(&mut m, 320, 420);
        assert_eq!(m.screen(), Campaigns);
        for _ in 0..i + 3 {
            m.key(Key::Down);
        }
        m.key(Key::Enter);
        assert_eq!(m.screen(), Missions(i));
        shot(&mut m, "campaign-missions");
        assert_eq!(m.buttons().len(), ROWS + 1);
        for row in 1..ROWS {
            let (x, y) = chapter_rect(row).center();
            assert_eq!(m.hit((x, y)), None);
            assert_eq!(click(&mut m, x, y), None);
            assert_eq!(m.screen(), Missions(i));
        }
        m.key(Key::Down);
        m.key(Key::Down);
        assert_eq!(m.keyboard, Some(Action::Pick(0)));
        assert_eq!(
            click(&mut m, 320, 135),
            Some(StartAction::Native(book.missions[0].key.clone()))
        );
        click(&mut m, 320, 450);
        assert_eq!(m.screen(), Campaigns);
        m.key(Key::Escape);
        assert_eq!(m.screen(), Main);
        assert_eq!(click(&mut m, 120, 405), Some(StartAction::Quit));
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_menu_campaign_scrolling_and_roman_button_states() {
    use crate::assets::native::{chapter_label, Choice, Key as MissionKey, Listing};
    use crate::render::interface::acceptance::capture;
    use StartScreen::{Campaigns, Chapters, Missions};
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mut m = Startup::load(&root).unwrap();
    let books = (0..12)
        .map(|book| Listing {
            title: format!("Kampagne {}", book + 1).into_bytes(),
            missions: (0..14)
                .map(|row| Choice {
                    label: {
                        let original = &m.ui.art.labels[&(400 + row % 10)];
                        let start = original.windows(3).position(|s| s == b" - ").unwrap() + 3;
                        chapter_label(row + 1, &original[start..])
                    },
                    key: MissionKey {
                        campaign: book.to_string(),
                        mission: row.to_string(),
                    },
                    implemented: true,
                    unlocked: matches!(row, 0 | 1 | 12),
                })
                .collect(),
        })
        .collect();
    m.campaigns(books);
    m.native[1].title = b"Die Wanderung durch die Wuesten der Welt".to_vec();
    m.native[1].missions[0].label = chapter_label(1, &m.native[1].title);
    // Compare the entire row region using the same strings and lock mask.
    let rows = |m: &mut Startup, point, left| {
        m.input(point, left, false);
        let frame = m.draw();
        (125..370)
            .flat_map(|y| &frame[y * 640 + 170..y * 640 + 470])
            .copied()
            .collect::<Vec<_>>()
    };
    for (point, left) in [
        (None, false),
        (Some((240, 135)), false),
        (Some((240, 135)), true),
        (Some((310, 185)), true),
    ] {
        m.go(Chapters);
        m.input(None, false, false);
        let reference = rows(&mut m, point, left);
        m.go(Missions(0));
        m.input(None, false, false);
        assert!(reference == rows(&mut m, point, left));
    }
    m.go(Campaigns);
    m.input(None, false, false);
    capture(m.language(), Resolution::VGA, "campaign-many", m.draw());
    click(&mut m, 320, 210);
    assert_eq!(m.screen(), Missions(1));
    m.input(None, false, false);
    capture(m.language(), Resolution::VGA, "campaign-wide", m.draw());
    m.key(Key::Escape);
    // Scrolling mid-press must never activate the replacement row.
    m.input(Some((220, 135)), true, false);
    m.wheel(false);
    assert_eq!(m.input(Some((220, 135)), false, false), None);
    assert_eq!(m.screen(), Campaigns);
    assert_eq!(m.campaign_top, 1);
    m.wheel(true);
    click(&mut m, 450, 450);
    assert_eq!(m.campaign_top, 4);
    click(&mut m, 190, 450);
    assert_eq!(m.campaign_top, 0);
    for _ in 0..14 {
        m.key(Key::Down);
    }
    assert_eq!(m.campaign_top, 4);
    m.key(Key::Enter);
    assert_eq!(m.screen(), Missions(11));
    assert_eq!(click(&mut m, 315, 185), None);
    assert_eq!(m.screen(), Missions(11));
    m.input(None, false, false);
    capture(m.language(), Resolution::VGA, "campaign-locks", m.draw());
    for _ in 0..3 {
        m.key(Key::Down);
    }
    assert_eq!(m.mission_top, 3);
    assert!(m.native[11].missions[12].label.starts_with(b"XIII - "));
    capture(m.language(), Resolution::VGA, "campaign-scrolled", m.draw());
    assert_eq!(
        m.key(Key::Enter),
        Some(StartAction::Native(m.native[11].missions[12].key.clone()))
    );
    m.key(Key::PageDown);
    assert_eq!(m.mission_top, 4);
    m.key(Key::PageUp);
    assert_eq!(m.mission_top, 0);
    m.key(Key::Escape);
    assert_eq!(m.screen(), Campaigns);
    assert_eq!(m.campaign_top, 4);
    m.key(Key::Home);
    click(&mut m, 300, 160);
    assert_eq!(m.screen(), StartScreen::World);
    m.key(Key::Escape);
    assert_eq!(m.screen(), Campaigns);
    click(&mut m, 300, 135);
    m.key(Key::Escape);
    assert_eq!(m.screen(), Campaigns);
    click(&mut m, 320, 450);
    assert_eq!(m.screen(), StartScreen::Main);
}

#[test]
fn campaign_menu_numerals_cover_the_manifest_limit() {
    use crate::assets::native::chapter_label;
    for (number, numeral) in [
        (1, "I"),
        (4, "IV"),
        (9, "IX"),
        (14, "XIV"),
        (49, "XLIX"),
        (99, "XCIX"),
        (188, "CLXXXVIII"),
        (255, "CCLV"),
    ] {
        assert_eq!(
            chapter_label(number, b"Island"),
            format!("{numeral} - Island").as_bytes()
        );
    }
}
