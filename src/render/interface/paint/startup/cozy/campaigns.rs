//! Campaign catalogue. A provider identifies playable missions and their
//! presentation keys. Only the host can extend the set of launch actions.
//! The art pack cannot register a map, script or unlock.
use super::*;

pub(super) struct Campaign {
    pub id: &'static str,
    pub label: &'static str,
    pub world: bool,
    pub count: usize,
    pub available: u16,
}

pub(super) fn discover(root: &Path) -> Vec<Campaign> {
    let roman = Campaign {
        id: "roman",
        label: "startup.roman",
        world: false,
        count: 10,
        available: 0,
    };
    let world = Campaign {
        id: "world",
        label: "startup.world",
        world: true,
        count: 9,
        available: 0,
    };
    [roman, world]
        .into_iter()
        .map(|mut story| {
            for i in 0..story.count {
                // Check the installed sources, without constructing a session or
                // executing mission events. Revalidate on the actual launch path.
                let chapter = (i + 1) as u8;
                let mission = if story.world {
                    crate::assets::Mission::world(root, chapter)
                } else {
                    crate::assets::Mission::load(root, chapter)
                };
                if mission.is_ok() {
                    story.available |= 1 << i
                }
            }
            story
        })
        .collect()
}

#[test]
fn a_script_alone_cannot_enable_a_chapter() {
    let root = std::env::temp_dir().join(format!("cozy-campaigns-{}", std::process::id()));
    let scripts = root.join("DATA/MISSIONS");
    std::fs::create_dir_all(&scripts).unwrap();
    std::fs::write(scripts.join("MIS_0000.RTX"), []).unwrap();
    assert!(discover(&root).iter().all(|story| story.available == 0));
    std::fs::remove_dir_all(root).unwrap();
}
