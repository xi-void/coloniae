//! Host storage only. Import opaque files before reading preferences, campaign
//! progress or save slots. Never decode or reserialize a save during migration.
use coloniae::sim::replay::save::state_directory;
use rustix::{
    fs::{
        mkdirat, openat, renameat_with, statat, unlinkat, AtFlags, Dir, FileType, Mode, OFlags,
        RenameFlags, CWD,
    },
    io::Errno,
};
use std::{
    env,
    ffi::CStr,
    fs::{self, File},
    io,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

const APP: &str = env!("CARGO_PKG_NAME");
const LEGACY: &str = "settlers2-rs";
const COMPLETE: &str = ".coloniae-imported";

fn directory(key: &str, fallback: &str) -> Option<PathBuf> {
    let absolute = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    absolute(key)
        .or_else(|| absolute("HOME").map(|home| home.join(fallback)))
        .map(|base| base.join(APP))
}

pub fn config_dir() -> Option<PathBuf> {
    directory("XDG_CONFIG_HOME", ".config")
}

pub fn state_dir() -> Option<PathBuf> {
    directory("XDG_STATE_HOME", ".local/state")
}

pub fn migrate(installation: &Path) -> io::Result<()> {
    let data = directory("XDG_DATA_HOME", ".local/share");
    for target in [config_dir(), state_dir(), data.clone()]
        .into_iter()
        .flatten()
    {
        let skip_review = data.as_ref() == Some(&target);
        import(&target, installation, skip_review).map_err(|e| {
            io::Error::new(
                e.kind(),
                format!(
                    "cannot migrate {} to {}: {e}",
                    target.with_file_name(LEGACY).display(),
                    target.display()
                ),
            )
        })?;
    }
    Ok(())
}

const READ: OFlags = OFlags::RDONLY
    .union(OFlags::CLOEXEC)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::NONBLOCK);

fn import(target: &Path, installation: &Path, skip_review: bool) -> io::Result<()> {
    let source = target.with_file_name(LEGACY);
    match fs::symlink_metadata(&source) {
        Ok(m) if m.is_dir() => {}
        Ok(_) => return Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    }
    if let Ok(meta) = fs::symlink_metadata(target) {
        if !meta.is_dir() {
            return Err(io::Error::other("expected a real directory"));
        }
        if fs::symlink_metadata(target.join(COMPLETE)).is_ok_and(|m| m.is_file()) {
            return Ok(());
        }
    }
    // Historical developer galleries can be gigabytes. Leave them in place
    // even when a player also keeps mods or visual packs in the data root.
    if skip_review && fs::read_dir(&source)?.all(|e| e.is_ok_and(|e| e.file_name() == "review")) {
        return Ok(());
    }
    let from = File::from(openat(
        CWD,
        &source,
        READ | OFlags::DIRECTORY,
        Mode::empty(),
    )?);
    let directory = state_directory(target, installation)?;
    if installation.canonicalize()?.starts_with(&directory) {
        return Err(io::Error::other(
            "migration would enter the game installation",
        ));
    }
    let to = File::from(openat(
        CWD,
        target,
        READ | OFlags::DIRECTORY,
        Mode::empty(),
    )?);
    merge(&from, &to, skip_review)?;
    // Mark only a complete tree. Interrupted imports can retry, while files
    // deliberately removed by the player after migration stay removed.
    match openat(
        &to,
        COMPLETE,
        OFlags::CREATE | OFlags::EXCL | OFlags::WRONLY,
        Mode::RUSR | Mode::WUSR,
    ) {
        Ok(_) | Err(Errno::EXIST) => to.sync_all(),
        Err(e) => Err(e.into()),
    }
}

fn kind(dir: &File, name: &CStr) -> io::Result<Option<FileType>> {
    match statat(dir, name, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat) => Ok(Some(FileType::from_raw_mode(stat.st_mode))),
        Err(Errno::NOENT) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

// Resolve one component at a time under open directory descriptors. Neither
// a legacy link nor an existing destination link may redirect a copy.
fn merge(from: &File, to: &File, skip_review: bool) -> io::Result<()> {
    for entry in Dir::read_from(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if matches!(name.to_bytes(), b"." | b"..")
            || (skip_review && name == c"review")
            || name.to_bytes() == COMPLETE.as_bytes()
        {
            continue;
        }
        match (kind(from, name)?, kind(to, name)?) {
            (Some(FileType::Directory), None | Some(FileType::Directory)) => {
                match mkdirat(to, name, Mode::RWXU) {
                    Ok(()) | Err(Errno::EXIST) => {}
                    Err(e) => return Err(e.into()),
                }
                let child = |dir: &File| {
                    openat(dir, name, READ | OFlags::DIRECTORY, Mode::empty()).map(File::from)
                };
                merge(&child(from)?, &child(to)?, false)?;
            }
            (Some(FileType::RegularFile), None) => copy_file(from, to, name)?,
            _ => {} // Destination wins every conflict. Skip links and special files.
        }
    }
    to.sync_all()
}

fn copy_file(from: &File, to: &File, name: &CStr) -> io::Result<()> {
    let mut input = File::from(openat(from, name, READ, Mode::empty())?);
    let meta = input.metadata()?;
    if !meta.is_file() {
        return Err(io::Error::other("source changed during migration"));
    }
    // Keep user-executable mod helpers runnable without granting access to
    // other accounts or inheriting special permission bits.
    let permissions = Mode::from_raw_mode(meta.permissions().mode());
    let mode = Mode::RUSR | Mode::WUSR | (permissions & Mode::XUSR);
    let mut id = 0;
    let (temp, mut output) = loop {
        let temp = format!(".import-{}-{id}.tmp", std::process::id());
        let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC;
        match openat(to, &temp, flags, mode) {
            Ok(fd) => break (temp, File::from(fd)),
            Err(Errno::EXIST) => id += 1,
            Err(e) => return Err(e.into()),
        }
    };
    let result = (|| {
        if io::copy(&mut input, &mut output)? != meta.len()
            || input.metadata()?.modified()? != meta.modified()?
        {
            return Err(io::Error::other("source changed during migration"));
        }
        // The Cozy browser sorts by save time. Copying must not reorder slots.
        output.set_modified(meta.modified()?)?;
        output.sync_all()?;
        // Never replace a file created by another instance during the copy.
        match renameat_with(to, &temp, to, name, RenameFlags::NOREPLACE) {
            Ok(()) => return Ok(()),
            Err(Errno::EXIST) => {}
            Err(e) => return Err(e.into()),
        }
        unlinkat(to, &temp, AtFlags::empty())?;
        Ok(())
    })();
    if result.is_err() {
        let _ = unlinkat(to, &temp, AtFlags::empty());
    }
    result
}
