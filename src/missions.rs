//! Native campaign host. Never write the DOS directory or schedule sound as gameplay.
use coloniae::assets::native::{self, Key, Listing};
use coloniae::logistics::campaign::{Campaign, ResultState};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
fn profile(world: bool) -> io::Result<PathBuf> {
    Ok(crate::user_data::state_dir()
        .ok_or_else(|| io::Error::other("missing state directory"))?
        .join(if world {
            "world.progress"
        } else {
            "roman.progress"
        }))
}
// Keep the existing S2P1 unlock history. The menu adds the starting
// choices, so a fresh profile can still suggest I and continue from I.
pub fn progress(world: bool) -> io::Result<u16> {
    read_progress(&profile(world)?, world)
}
fn read_progress(file: &Path, world: bool) -> io::Result<u16> {
    read_bits(file, world, 1)
}

pub fn roman_completed() -> io::Result<u16> {
    read_bits(&profile(false)?.with_extension("completed"), false, 0)
}

pub fn world_completed() -> io::Result<u16> {
    read_bits(&profile(true)?.with_extension("completed"), true, 0)
}

fn read_bits(file: &Path, world: bool, default: u16) -> io::Result<u16> {
    match fs::symlink_metadata(file) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(default),
        Ok(m) if m.is_file() && m.len() == 6 => {
            let b = fs::read(file)?;
            if b.len() == 6
                && b[..4] == *b"S2P1"
                && u16::from_le_bytes([b[4], b[5]]) < if world { 512 } else { 1024 }
            {
                Ok(u16::from_le_bytes([b[4], b[5]]) | default)
            } else {
                Err(io::Error::other("invalid campaign progress"))
            }
        }
        _ => Err(io::Error::other("unreadable campaign progress")),
    }
}
pub fn latest(world: bool) -> io::Result<u8> {
    let bits = progress(world)?;
    Ok((16 - bits.leading_zeros()) as u8)
}
fn native_profile(state: &Path, key: &Key) -> PathBuf {
    state
        .join("campaigns")
        .join(&key.campaign)
        .join(format!("{}.completed", key.mission))
}

fn native_marker(path: &Path) -> io::Result<bool> {
    match read_bits(path, false, 0)? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(io::Error::other("invalid native campaign progress marker")),
    }
}

fn completed_native(state: &Path, key: &Key) -> io::Result<bool> {
    native_marker(&native_profile(state, key))
}

fn record_native(state: &Path, key: &Key, root: &Path) -> io::Result<()> {
    if !completed_native(state, key)? {
        write_progress(&native_profile(state, key), root, 1)?;
    }
    Ok(())
}

// A win and permission to play are different facts. Remember the ID of
// each earned successor so inserting or moving a chapter cannot revoke it.
// This also resolves older completion-only profiles and newly shipped maps.
fn profile_listing(book: &native::Book, state: &Path, root: &Path) -> Listing {
    let mut listing = book.listing(|key| {
        completed_native(state, key).unwrap_or_else(|e| {
            eprintln!("Cannot read campaign progress for {key:?}: {e}");
            false
        })
    });
    for row in listing
        .missions
        .iter_mut()
        .skip(1)
        .filter(|row| row.implemented)
    {
        let path = native_profile(state, &row.key).with_extension("unlocked");
        let result = native_marker(&path).and_then(|earned| {
            if earned {
                row.unlocked = true;
            } else if row.unlocked {
                write_progress(&path, root, 1)?;
            }
            Ok(())
        });
        if let Err(e) = result {
            eprintln!("Cannot update campaign unlock {}: {e}", path.display());
        }
    }
    listing
}

pub fn listings(root: &Path) -> Vec<Listing> {
    let state = crate::user_data::state_dir();
    native::discover()
        .iter()
        .map(|book| match &state {
            Some(state) => profile_listing(book, state, root),
            None => book.listing(|_| false),
        })
        .collect()
}

pub fn record(c: &Campaign, root: &Path) -> io::Result<()> {
    if c.result() != ResultState::Victory {
        return Ok(());
    }
    if let Some(key) = c.native_key() {
        let state = crate::user_data::state_dir()
            .ok_or_else(|| io::Error::other("missing state directory"))?;
        record_native(&state, key, root)?;
        profile_listing(&key.book()?, &state, root);
        return Ok(());
    }
    record_victory(
        &profile(c.world_mode())?,
        root,
        c.world_mode(),
        c.chapter(),
        c.unlocked(),
    )
}

// A chapter can be selectable without ever having been won. Older
// profiles have no Roman victory history, so never infer one from unlocks.
fn record_victory(
    path: &Path,
    root: &Path,
    world: bool,
    chapter: u8,
    successors: u16,
) -> io::Result<()> {
    let won = 1u16 << (chapter - 1);
    let unlocked = read_progress(path, world)? | successors | won;
    let wins = path.with_extension("completed");
    let completed = read_bits(&wins, world, 0)? | won;
    write_progress(path, root, unlocked)?;
    write_progress(&wins, root, completed)
}

fn write_progress(path: &Path, root: &Path, bits: u16) -> io::Result<()> {
    let dir = coloniae::sim::replay::save::state_directory(path.parent().unwrap(), root)?;
    let tmp = dir.join(format!(".campaign-{}.tmp", std::process::id()));
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&tmp)?;
    let result = (|| {
        f.write_all(b"S2P1")?;
        f.write_all(&bits.to_le_bytes())?;
        f.sync_all()?;
        fs::rename(&tmp, dir.join(path.file_name().unwrap()))?;
        fs::File::open(dir)?.sync_all()
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    #[test]
    fn native_campaign_completion_is_idempotent_and_isolated() {
        let dir = env::temp_dir().join(format!("coloniae-native-progress-{}", std::process::id()));
        let data = dir.join("gold");
        fs::create_dir_all(&data).unwrap();
        let state = dir.join("state");
        let key = Key {
            campaign: "islands".into(),
            mission: "first".into(),
        };
        let other = Key {
            campaign: "hills".into(),
            mission: "first".into(),
        };
        assert!(!completed_native(&state, &key).unwrap());
        for _ in 0..2 {
            record_native(&state, &key, &data).unwrap();
        }
        assert!(completed_native(&state, &key).unwrap());
        assert!(!completed_native(&state, &other).unwrap());
        assert_eq!(fs::read_dir(&state).unwrap().count(), 1);
        assert!(record_native(&data, &other, &data).is_err());
        assert_eq!(fs::read_dir(&data).unwrap().count(), 0);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn native_campaign_progression_persists_across_book_updates() {
        let dir = env::temp_dir().join(format!("coloniae-book-updates-{}", std::process::id()));
        let root = dir.join("gold");
        let state = dir.join("state");
        fs::create_dir_all(&root).unwrap();

        // Only the menu reads these fixtures. No map data is required for discovery.
        let edition = |campaign: &str, chapters: &[(&str, bool)]| {
            let folder = dir.join(campaign);
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("map.WLD"), []).unwrap();
            let mut text = format!("format_version = 1\nid = '{campaign}'\ntitle = 'Islands'\n");
            for (i, &(id, ready)) in chapters.iter().enumerate() {
                text.push_str(&format!(
                    "[[missions]]\nid = '{id}'\ntitle = 'Island {i}'\n"
                ));
                if ready {
                    text.push_str(r#"
map = "map.WLD"
exploration = "classic"
locked_teams = true
shared_vision = false
goal = "Explore."
victory_message = "Done."
players = [{ slot = 0, controller = "human", nation = "romans", team = 0, stock = "normal" }]
events = [{ id = "end", lane = "diary", title = "End", body = "Done.", when = { kind = "elapsed_ticks", ticks = 1 }, victory = true }]
"#);
                } else {
                    text.push_str("placeholder = true\n");
                }
            }
            fs::write(folder.join("campaign.toml"), text).unwrap();
            native::Book::open(&dir, campaign).unwrap()
        };
        let open = |book: &native::Book| {
            profile_listing(book, &state, &root)
                .missions
                .into_iter()
                .filter(|m| m.unlocked)
                .map(|m| m.key.mission)
                .collect::<Vec<_>>()
        };
        let win = |mission: &str| {
            record_native(
                &state,
                &Key {
                    campaign: "north".into(),
                    mission: mission.into(),
                },
                &root,
            )
            .unwrap()
        };

        let initial = [("a", true), ("b", false), ("c", false)];
        let book = edition("north", &initial);
        assert_eq!(open(&book), ["a"]);
        assert!(!state.exists());
        assert!(book
            .load(&root, "b")
            .err()
            .unwrap()
            .to_string()
            .contains("placeholder"));
        win("a");
        assert_eq!(open(&book), ["a"]);

        // The next implemented chapter can arrive after the player won.
        let gap = [("a", true), ("b", false), ("c", true), ("d", true)];
        assert_eq!(open(&edition("north", &gap)), ["a", "c"]);
        assert_eq!(open(&edition("south", &gap)), ["a"]);
        assert!(!state.join("campaigns/north/c.completed").exists());
        assert!(state.join("campaigns/north/c.unlocked").is_file());

        let filled = [("a", true), ("b", true), ("c", true), ("d", true)];
        assert_eq!(open(&edition("north", &filled)), ["a", "b", "c"]);
        // A placeholder stays unavailable even if its ID was already unlocked.
        let revised = [("new", true), ("c", false), ("d", true), ("a", true)];
        assert_eq!(open(&edition("north", &revised)), ["new", "a"]);
        let reordered = [("new", true), ("c", true), ("d", true), ("a", true)];
        assert_eq!(open(&edition("north", &reordered)), ["new", "c", "a"]);
        win("c");
        win("c");
        assert_eq!(open(&edition("north", &reordered)), ["new", "c", "d", "a"]);
        assert_eq!(open(&edition("south", &reordered)), ["new"]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn roman_victories_persist_separately_and_preserve_legacy_unlocks() {
        let dir = env::temp_dir().join(format!("coloniae-roman-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let data = dir.join("original");
        fs::create_dir(&data).unwrap();
        let file = dir.join("state/roman.progress");
        let wins = file.with_extension("completed");
        let read = || {
            (
                read_progress(&file, false).unwrap(),
                read_bits(&wins, false, 0).unwrap(),
            )
        };
        assert_eq!(read(), (1, 0));
        assert!(!file.exists() && !wins.exists());

        // Start at II without playing I. Only chapter II is a victory.
        record_victory(&file, &data, false, 2, 4).unwrap();
        assert_eq!(read(), (7, 2));
        record_victory(&file, &data, false, 2, 4).unwrap();
        assert_eq!(read(), (7, 2));
        record_victory(&file, &data, false, 1, 2).unwrap();
        assert_eq!(read(), (7, 3));

        // A pre-fix profile can have gaps and no completion record.
        fs::remove_file(&wins).unwrap();
        write_progress(&file, &data, 0b11001).unwrap();
        assert_eq!(read(), (0b11001, 0));
        record_victory(&file, &data, false, 1, 2).unwrap();
        assert_eq!(read(), (0b11011, 1));
        record_victory(&file, &data, false, 10, 0).unwrap();
        assert_eq!(read(), (0b11011 | 512, 1 | 512));

        let prior = fs::read(&file).unwrap();
        fs::write(&wins, b"broken").unwrap();
        assert!(record_victory(&file, &data, false, 2, 4).is_err());
        assert_eq!(fs::read(&file).unwrap(), prior);
        assert_eq!(fs::read(&wins).unwrap(), b"broken");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn native_progress_is_bounded_and_never_uses_installation() {
        let dir = env::temp_dir().join(format!("coloniae-progress-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let data = dir.join("original");
        fs::create_dir(&data).unwrap();
        let file = dir.join("state/world.progress");
        assert_eq!(read_progress(&file, true).unwrap(), 1);
        let wins = file.with_extension("completed");
        assert_eq!(read_bits(&wins, true, 0).unwrap(), 0);
        write_progress(&wins, &data, 8).unwrap();
        assert_eq!(read_bits(&wins, true, 0).unwrap(), 8);
        assert_eq!(read_progress(&file, true).unwrap(), 1);
        write_progress(&file, &data, 5).unwrap();
        assert_eq!(read_progress(&file, true).unwrap(), 5);
        write_progress(&file, &data, 7).unwrap();
        assert_eq!(read_progress(&file, true).unwrap(), 7);
        assert!(write_progress(&data.join("roman.progress"), &data, 3).is_err());
        assert_eq!(fs::read_dir(data).unwrap().count(), 0);
        fs::write(&file, b"S2P1\xff\xff").unwrap();
        assert!(read_progress(&file, true).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
