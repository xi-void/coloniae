//! Native campaign host. Never write the DOS directory or schedule sound as gameplay.
use settlers2_rs::logistics::campaign::{Campaign, ResultState};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
pub fn state_dir() -> Option<PathBuf> {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/state")))
        .map(|p| p.join("settlers2-rs"))
}
fn profile(world: bool) -> io::Result<PathBuf> {
    Ok(state_dir()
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
pub fn record(c: &Campaign, root: &Path) -> io::Result<()> {
    if c.result() != ResultState::Victory {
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
    let dir = settlers2_rs::sim::replay::save::state_directory(path.parent().unwrap(), root)?;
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
    #[test]
    fn roman_victories_persist_separately_and_preserve_legacy_unlocks() {
        let dir = env::temp_dir().join(format!("settlers2-roman-{}", std::process::id()));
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
        let dir = env::temp_dir().join(format!("settlers2-progress-{}", std::process::id()));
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
