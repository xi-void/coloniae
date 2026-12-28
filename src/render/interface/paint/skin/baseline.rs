//! Check the raster itself, before the background and hand are composited.
use super::*;
use fontdue::Font;

fn face(path: &str) -> Font {
    Font::from_bytes(std::fs::read(path).unwrap(), Default::default()).unwrap()
}

// Compare every pixel with the tight glyph image at the expected origin.
// This also catches clipping, changed advances and accidental refitting.
fn check(font: &Font, text: &str, px: i32, width: i32, height: i32, baseline: i32) {
    let tight = raster_text(font, text, width, px, IVORY, 2, None);
    let line = raster_text(font, text, width, px, IVORY, 2, Some(height));
    let ascent = text
        .chars()
        .map(|ch| {
            let m = font.metrics(ch, px as f32);
            m.height as i32 + m.ymin
        })
        .max()
        .unwrap();
    let mut expected = vec![0; tight.w * height as usize];
    let start = (baseline - ascent) as usize * tight.w;
    expected[start..start + tight.pixels.len()].copy_from_slice(&tight.pixels);
    assert!(
        line.w == tight.w && line.pixels == expected,
        "{text} at {px}px in {height}px"
    );
}

#[test]
fn window_baselines_keep_capitals_tails_and_accents_together() {
    let reading = face("visuals/cozy/fonts/nunito-bold.ttf");
    for (px, height, baseline) in [(12, 14, 11), (27, 31, 25), (27, 32, 26)] {
        for text in [
            "Build road",
            "Send out scout",
            "Call in geologist",
            "Pull down flag",
            "ÄÖÜ gjpqy",
            "Münzprägerei",
        ] {
            check(&reading, text, px, 400, height, baseline);
        }
    }
    // A compact tip has to leave space for the capital Q as well.
    for text in ["Stock", "Quarry", "Gebäude", "Héj"] {
        check(&reading, text, 26, 374, 27, 21);
    }
    let display = face("visuals/cozy/menu/eczar.ttf");
    for text in ["Post office", "Activity window", "Häuser", "Hgjpqy"] {
        check(&display, text, 15, 200, 17, 13);
    }
    // An oversized row must still trigger the reading face's height retry.
    let tall = raster_text(&reading, "Ägj", 120, 27, IVORY, 2, Some(24));
    assert!(tall.pixels.len() / tall.w > 24);
}

#[test]
#[ignore = "installed German and English captions"]
fn visual_activity_baselines() {
    use crate::assets::Language;
    use crate::render::interface::context::HOUSE;
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let gfx = Graphics::load(&root, 0).unwrap();
    let font = face("visuals/cozy/fonts/nunito-bold.ttf");
    for lang in [Language::En, Language::De] {
        let art = InterfaceArt::localized(&root, &gfx, lang).unwrap();
        assert_eq!(art.original, lang);
        // Context tabs, actions, attack controls and all construction pictures.
        let tips = [
            158, 230, 231, 234, 235, 236, 239, 240, 241, 242, 243, 245, 246, 248, 252, 254, 255,
            257, 258, 259,
        ]
        .into_iter()
        .chain(266..=271)
        .chain(BuildingKind::ALL.map(|kind| HOUSE + kind as usize))
        .map(|id| crate::assets::locale::decode(&art.labels[&id]))
        .collect::<Vec<_>>();
        for size in [Resolution::ALL[3], Resolution::ALL[6]] {
            let mut scale = UiScale::Auto;
            for _ in 0..6 {
                let reference = scale.reference(size, (0, 0)).h;
                let px = (12 * size.h + reference / 2) / reference;
                let width = 180 * size.h / reference - 4;
                // Both possible sampled strip heights as the window is moved.
                let first = 14 * size.h / reference;
                let last = (14 * size.h + reference - 1) / reference;
                for h in first..=last {
                    let baseline = line_baseline(&font, px as f32, h);
                    for text in &tips {
                        check(&font, text, px, width, h, baseline);
                    }
                }
                scale = scale.next();
            }
        }
    }
}
