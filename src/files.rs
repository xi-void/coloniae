//! Native file UI. Host-only state is deliberately outside Replay.
mod metadata;
mod preview;
use coloniae::assets::Map;
use coloniae::render::{FileAction, FileDialog, FileMode, SLOT_COUNT};
use coloniae::render::{FileEntry, Interval, AUTO_SLOT, ENTRY_COUNT};
use coloniae::sim::replay::{
    save::{Save, Scenario},
    Replay,
};
use metadata::Info;
use minifb::Key;
#[cfg(test)]
use std::env;
use std::io;
use std::path::{Path, PathBuf};

pub struct Files {
    dir: Option<PathBuf>,
    root: PathBuf,
    map: String,
    current_map: PathBuf,
    clock: AutoClock,
    saved_at: u64,
    numbers: [u64; ENTRY_COUNT],
    count: u64,
    picture: Option<(PathBuf, u32)>,
}

pub enum ResultAction {
    Stay,
    Close,
    Saved,
    Load(PathBuf, Box<Save>),
}

// cntrl.autoTicks is measured in completed TRANS ticks. No host duration
// or save setting belongs to the deterministic Replay.
#[derive(Default)]
struct AutoClock {
    interval: Interval,
    elapsed: u32,
}

impl AutoClock {
    fn reset(&mut self, interval: Interval) {
        self.interval = interval;
        self.elapsed = 0;
    }

    fn advance(&mut self) -> bool {
        if self.interval == Interval::Off {
            return false;
        }
        self.elapsed += 1;
        if self.elapsed == u32::from(self.interval.minutes()) * 60 * 8 {
            self.elapsed = 0;
            return true;
        }
        false
    }
}

pub fn key_action(k: Key, dialog: &mut FileDialog) -> Option<FileAction> {
    match k {
        Key::Enter | Key::NumPadEnter => return dialog.focused().map(FileAction::Use),
        Key::Escape => return Some(FileAction::Cancel),
        Key::Up | Key::Down => dialog.navigate(k == Key::Up),
        _ => {
            let digits = [
                Key::Key1,
                Key::Key2,
                Key::Key3,
                Key::Key4,
                Key::Key5,
                Key::Key6,
                Key::Key7,
                Key::Key8,
                Key::Key9,
                Key::Key0,
            ];
            dialog.select(digits.iter().position(|&n| n == k)?);
        }
    }
    None
}

fn description(number: u64, title: &[u8], tick: u64) -> Vec<u8> {
    let minutes = (tick >> 3) / 60;
    let mut label = format!("#{number}: '").into_bytes();
    label.extend_from_slice(title);
    label.extend_from_slice(format!("'-{}:{:02}", minutes / 60, minutes % 60).as_bytes());
    label
}

// The same canonical bytes identify the slot in its metadata, picture
// and the load browser, including earlier formats after decoding.
pub fn fingerprint(save: &Save) -> io::Result<u32> {
    Ok(crc32fast::hash(&save.encode()?))
}

pub fn startup(
    path: &Path,
    root: &Path,
    override_map: Option<PathBuf>,
) -> Result<(Save, PathBuf), Box<dyn std::error::Error>> {
    let save = Save::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let map = resolve(&save, root, override_map)?;
    Ok((save, map))
}

pub fn resolve(
    save: &Save,
    root: &Path,
    override_map: Option<PathBuf>,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let map = if let Some(key) = save.native_key() {
        key.map_path(save.map())?
    } else if let Some(specified) = override_map {
        specified
    } else {
        let map = root.join(save.map());
        let target = map
            .canonicalize()
            .map_err(|e| format!("missing map {} ({e}), supply --map FILE", map.display()))?;
        if !target.starts_with(root.canonicalize()?) {
            return Err("save map points outside installation, specify --map explicitly".into());
        }
        target
    };
    Ok(map)
}

impl Files {
    pub fn new(root: &Path, map: &Path, interactive: bool) -> Self {
        // Viewers and diagnostic runs never inspect the player's save files.
        if !interactive {
            return Self::in_dir(root, map, None);
        }
        let dir = crate::user_data::state_dir().map(|p| p.join("saves"));
        Self::in_dir(root, map, dir)
    }

    fn in_dir(root: &Path, map: &Path, dir: Option<PathBuf>) -> Self {
        // A load resolves the map to an absolute path. Keep its installation
        // directory components even with a relative or symlinked --data root.
        let resolved;
        let root = if map.is_absolute() && !map.starts_with(root) {
            resolved = root.canonicalize().ok();
            resolved.as_deref().unwrap_or(root)
        } else {
            root
        };
        let name = map
            .strip_prefix(root)
            .ok()
            .filter(|p| {
                p.components()
                    .all(|c| matches!(c, std::path::Component::Normal(_)))
            })
            .unwrap_or_else(|| Path::new(map.file_name().unwrap_or_default()));
        let mut files = Self {
            root: root.into(),
            // Gold map IDs always use slashes, including after a Windows
            // directory listing or a canonicalized reload.
            map: name
                .iter()
                .map(|p| p.to_string_lossy())
                .collect::<Vec<_>>()
                .join("/"),
            current_map: map.into(),
            dir,
            clock: AutoClock::default(),
            saved_at: 0,
            numbers: [0; ENTRY_COUNT],
            count: 0,
            picture: None,
        };
        if files.dir.is_some() {
            files.index();
        }
        files
    }

    pub fn external_map(&self, save: &Save) -> Option<PathBuf> {
        (self.map == save.map() && !self.current_map.starts_with(&self.root))
            .then(|| self.current_map.clone())
    }

    // Existing v1 slots predate the Gold-style running number. Give those
    // files a stable order by modification time, breaking ties by slot.
    fn index(&mut self) {
        let mut unnumbered = Vec::new();
        for i in 0..ENTRY_COUNT {
            let Ok(path) = self.path(i) else { continue };
            let Ok(save) = Save::read(&path) else {
                continue;
            };
            if let Some(info) = Info::read(&path, &save) {
                self.numbers[i] = info.number;
                self.count = self.count.max(info.number);
            } else {
                unnumbered.push((path.metadata().and_then(|m| m.modified()).ok(), i));
            }
        }
        unnumbered.sort_unstable();
        let mut n = 0;
        for (_, i) in unnumbered {
            n += 1;
            while self.numbers.contains(&n) {
                n += 1;
            }
            self.numbers[i] = n;
            self.count = self.count.max(n);
        }
    }

    pub fn newest_matching(&self, mut compatible: impl FnMut(&Path) -> bool) -> Option<usize> {
        let mut slots = std::array::from_fn::<_, ENTRY_COUNT, _>(|i| i);
        slots.sort_by_key(|&i| std::cmp::Reverse(self.numbers[i]));
        slots
            .into_iter()
            .find(|&i| self.numbers[i] != 0 && self.path(i).is_ok_and(|p| compatible(&p)))
    }

    pub fn newest(&self) -> Option<usize> {
        self.numbers.iter().position(|&n| n > 0 && n == self.count)
    }

    pub fn path(&self, i: usize) -> io::Result<PathBuf> {
        let dir = self
            .dir
            .as_ref()
            .ok_or_else(|| io::Error::other("set XDG_STATE_HOME or HOME"))?;
        match i {
            0..SLOT_COUNT => Ok(dir.join(format!("slot-{}.s2rs", i + 1))),
            AUTO_SLOT => Ok(dir.join("autosave.s2rs")),
            _ => Err(io::Error::other("invalid save slot")),
        }
    }

    fn title(&self, save: &Save) -> Vec<u8> {
        let name = Path::new(save.map());
        let installed = || {
            let path = self.root.join(name).canonicalize().ok()?;
            path.starts_with(self.root.canonicalize().ok()?)
                .then_some(path)
        };
        let path = if let Some(key) = save.native_key() {
            key.map_path(save.map()).ok()
        } else if save.map() == self.map {
            Some(self.current_map.clone())
        } else {
            installed()
        };
        path.and_then(|p| Map::read_title(&p).ok())
            .unwrap_or_else(|| {
                name.file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .bytes()
                    .take(20)
                    .collect()
            })
    }

    pub fn entry(&self, i: usize) -> FileEntry {
        match self.path(i).and_then(|path| Save::read(&path)) {
            Ok(s) => FileEntry::Saved(description(self.numbers[i], &self.title(&s), s.tick())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => FileEntry::Empty,
            Err(_) => FileEntry::Damaged,
        }
    }

    pub fn open(&self, mode: FileMode) -> FileDialog {
        FileDialog::new(
            mode,
            std::array::from_fn(|i| self.entry(i)),
            self.clock.interval,
        )
    }

    // Called after the autosave check, once per completed tick. A failed
    // write or an interval change cannot restart the reminder clock.
    pub fn reminder(&self, tick: u64) -> Option<coloniae::logistics::Manage> {
        let hour = match tick.checked_sub(self.saved_at)? {
            14_400 => false,
            28_800 => true,
            _ => return None,
        };
        Some(coloniae::logistics::Manage::RemindSave { hour })
    }

    pub fn restore_interval(&mut self, path: &Path, snapshot: &Save) {
        self.saved_at = snapshot.tick();
        self.clock
            .reset(Info::read(path, snapshot).map_or(Interval::Off, |i| i.interval));
    }

    fn save(&mut self, i: usize, run: &mut Replay<'_>, economy: bool) -> io::Result<()> {
        let path = self.path(i)?;
        let scenario = if economy {
            Scenario::Economy
        } else {
            Scenario::Settlement
        };
        let map = self.map.clone();
        run.save_slot(&map, scenario, |snapshot, run| {
            // Preflight before touching either the slot or its recovery copy.
            let bytes = snapshot.encode()?;
            Save::decode(&bytes)?.resume(run)?;
            let info = Info {
                number: self.count + 1,
                interval: self.clock.interval,
                fingerprint: crc32fast::hash(&bytes),
            };
            match std::fs::symlink_metadata(&path) {
                Ok(meta) if !meta.is_file() => {
                    return Err(io::Error::other("refusing non-regular save target"))
                }
                Ok(_) => {
                    // Gold overwrites on release. Keep one previous manual save,
                    // and never replace damaged or incompatible files blindly.
                    let old = Save::read(&path)?;
                    let previous = Info::read(&path, &old);
                    if i == AUTO_SLOT {
                        if previous.is_none() {
                            return Err(io::Error::other(
                                "unrecognized autosave, move it to a backup first",
                            ));
                        }
                    } else {
                        let backup = path.with_extension("previous.s2rs");
                        old.write(&backup, &self.root)?;
                        if let Some(previous) = previous {
                            previous.write(&backup)?;
                        }
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
            let sum = snapshot.write(&path, &self.root)?;
            self.saved_at = snapshot.tick();
            self.clock.elapsed = 0;
            self.count = info.number;
            self.numbers[i] = info.number;
            println!(
                "Saved {} tick={} CRC32={sum:08x} #{}",
                path.display(),
                snapshot.tick(),
                info.number
            );
            if let Err(e) = info.write(&path) {
                eprintln!("Snapshot saved but slot metadata was not saved: {e}");
            } else {
                self.picture = Some((path, info.fingerprint));
            }
            Ok(())
        })
    }

    // The host calls this exactly once after each completed logical step.
    pub fn after_tick(&mut self, run: &mut Replay<'_>, economy: bool) -> io::Result<bool> {
        if !self.clock.advance() {
            return Ok(false);
        }
        self.save(AUTO_SLOT, run, economy)?;
        Ok(true)
    }

    pub fn action(
        &mut self,
        dialog: &mut FileDialog,
        action: FileAction,
        run: &mut Replay<'_>,
        economy: bool,
    ) -> io::Result<ResultAction> {
        let i = match action {
            FileAction::Cancel => return Ok(ResultAction::Close),
            FileAction::SetInterval(rate) if dialog.mode == FileMode::Save => {
                self.clock.reset(rate);
                dialog.interval = rate;
                dialog.message.clear();
                return Ok(ResultAction::Stay);
            }
            FileAction::Use(i) if dialog.enabled(i) => i,
            _ => return Ok(ResultAction::Stay),
        };
        match dialog.mode {
            FileMode::Save => {
                self.save(i, run, economy)?;
                Ok(ResultAction::Saved)
            }
            FileMode::Load => {
                let path = self.path(i)?;
                let save = Save::read(&path)?;
                Ok(ResultAction::Load(path, Box::new(save)))
            }
        }
    }
}

pub fn message(error: &io::Error) -> String {
    let e = error.to_string();
    if e.contains("version") {
        "save.version"
    } else if e.contains("map mismatch") {
        "save.map"
    } else if e.contains("installation") {
        "save.installation"
    } else if error.kind() == io::ErrorKind::NotFound {
        "save.missing"
    } else if error.kind() == io::ErrorKind::InvalidData {
        "save.invalid"
    } else {
        "save.io"
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn resolved_map_keeps_its_relative_identity_when_saving_again() {
        let root = Path::new(".");
        let map = root.canonicalize().unwrap().join("DATA/MAPS/MISS203.WLD");
        let files = Files::in_dir(root, &map, None);
        assert_eq!(files.map, "DATA/MAPS/MISS203.WLD");
        assert!(files.current_map.starts_with(files.root));
    }

    #[test]
    fn playtest_map_names_are_portable_across_native_separators() {
        let root = Path::new("Über die Hügel");
        let map = root.join("WORLDS").join("König und Königin.SWD");
        let files = Files::in_dir(root, &map, None);
        assert_eq!(files.map, "WORLDS/König und Königin.SWD");
        assert_eq!(root.join(files.map), map);
    }

    #[test]
    fn unsaved_time_uses_game_ticks_and_is_independent_of_autosave_preferences() {
        use coloniae::logistics::Manage;
        let mut f = Files::in_dir(Path::new("root"), Path::new("map.wld"), None);
        f.saved_at = 111;
        f.clock.reset(Interval::Minutes15);
        let events: Vec<_> = (0..60_000)
            .filter_map(|t| f.reminder(t).map(|m| (t, m)))
            .collect();
        assert_eq!(
            events,
            vec![
                (14_511, Manage::RemindSave { hour: false }),
                (28_911, Manage::RemindSave { hour: true })
            ]
        );
    }

    #[test]
    fn labels_use_the_write_number_gold_glyphs_and_whole_simulated_minutes() {
        let title = b"A\x81";
        assert_eq!(description(8, title, 479), b"#8: 'A\x81'-0:00");
        assert_eq!(description(19, title, 480), b"#19: 'A\x81'-0:01");
        assert_eq!(
            description(123, title, 8 * 60 * 60 * 25 + 8 * 60 * 7),
            b"#123: 'A\x81'-25:07"
        );
    }

    #[test]
    fn selection_is_explicit_and_load_navigation_skips_empty_rows() {
        let mut d = FileDialog::new(FileMode::Save, Default::default(), Interval::Off);
        assert_eq!(key_action(Key::Enter, &mut d), None);
        key_action(Key::Key0, &mut d);
        assert_eq!(key_action(Key::Enter, &mut d), Some(FileAction::Use(9)));
        key_action(Key::Down, &mut d);
        assert_eq!(d.focused(), Some(0));
        d.entries[5] = FileEntry::Saved(vec![]);
        d.entries[AUTO_SLOT] = FileEntry::Saved(vec![]);
        let mut d = FileDialog::new(FileMode::Load, d.entries, Interval::Off);
        key_action(Key::Up, &mut d);
        assert_eq!(
            key_action(Key::Enter, &mut d),
            Some(FileAction::Use(AUTO_SLOT))
        );
        key_action(Key::Down, &mut d);
        assert_eq!(d.focused(), Some(5));
        key_action(Key::Key1, &mut d);
        assert_eq!(key_action(Key::Enter, &mut d), None);
        assert_eq!(key_action(Key::Escape, &mut d), Some(FileAction::Cancel));
    }

    #[test]
    fn selecting_an_interval_restarts_the_gold_game_tick_counter() {
        let mut clock = AutoClock::default();
        for _ in 0..60000 {
            assert!(!clock.advance());
        }
        for (rate, ticks) in Interval::ALL[1..].iter().zip([7200, 14400, 28800, 57600]) {
            clock.reset(*rate);
            for _ in 1..ticks {
                assert!(!clock.advance());
            }
            clock.reset(*rate);
            for i in 1..=ticks * 2 {
                assert_eq!(clock.advance(), i % ticks == 0);
            }
        }
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn manual_slots_and_repeating_autosaves_are_independent_and_resume_exactly() {
        use coloniae::{
            logistics::{schedule_economy, GoldStart, Stock},
            world::WorldRules,
        };
        let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
        let economy_map = crate::economy_path(&root);
        let path = root.join(economy_map);
        let mut map = Map::load(&path).unwrap();
        let rules = WorldRules::load(&root).unwrap();
        let mut run = Replay::with_hq(
            &mut map.world,
            &rules,
            map.start.unwrap(),
            GoldStart::load(&root, Stock::Normal).unwrap(),
            1234,
        )
        .unwrap();
        schedule_economy(&mut run).unwrap();
        let mut live = Save::capture(&run, economy_map, Scenario::Economy)
            .unwrap()
            .resume(&run)
            .unwrap();
        let dir = env::temp_dir().join(format!(
            "coloniae-gold-files-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let session = || Files::in_dir(&root, &path, Some(dir.clone()));
        let mut f = session();
        let mut d = f.open(FileMode::Save);
        let manual = f.path(9).unwrap();
        let auto = f.path(AUTO_SLOT).unwrap();
        assert!(matches!(
            f.action(&mut d, FileAction::Use(AUTO_SLOT), &mut run, true)
                .unwrap(),
            ResultAction::Stay
        ));
        assert!(!auto.exists());
        f.action(
            &mut d,
            FileAction::SetInterval(Interval::Minutes15),
            &mut run,
            true,
        )
        .unwrap();
        for _ in 0..481 {
            assert_eq!(run.step(), live.step());
            assert!(!f.after_tick(&mut run, true).unwrap());
        }
        f.action(&mut d, FileAction::Use(9), &mut run, true)
            .unwrap();
        let first = fs::read(&manual).unwrap();
        let pictured = f.browse().pop().unwrap().fingerprint;
        assert_eq!(pictured, Some(crc32fast::hash(&first)));
        // A missing metadata file must not lose the identity of a legacy slot.
        let other = f.path(0).unwrap();
        fs::write(&other, &first).unwrap();
        assert_eq!(f.browse()[0].fingerprint, pictured);
        fs::remove_file(other).unwrap();
        assert_eq!(f.saved_at, 481);
        assert_eq!(f.clock.elapsed, 0);
        assert_eq!(
            f.entry(9),
            FileEntry::Saved(description(1, &Map::read_title(&path).unwrap(), 481))
        );
        for i in 1..=14400 {
            assert_eq!(run.step(), live.step());
            assert_eq!(f.after_tick(&mut run, true).unwrap(), i % 7200 == 0);
            if i % 7200 == 0 {
                assert_eq!(Save::read(&auto).unwrap().tick(), 481 + i);
                assert_eq!(f.saved_at, 481 + i);
                assert_eq!(
                    Save::read(&auto)
                        .unwrap()
                        .resume(&run)
                        .unwrap()
                        .checkpoint(),
                    live.checkpoint()
                );
                assert_eq!(fs::read(&manual).unwrap(), first);
            }
        }
        let mut f = session();
        assert_eq!(f.count, 3);
        assert_eq!(f.clock.interval, Interval::Off);
        let mut load = f.open(FileMode::Load);
        let before = run.checkpoint();
        let ResultAction::Load(path, save) = f
            .action(&mut load, FileAction::Use(AUTO_SLOT), &mut run, true)
            .unwrap()
        else {
            panic!("missing load request")
        };
        assert_eq!(save.scenario(), Scenario::Economy);
        assert_ne!(Some(fingerprint(&save).unwrap()), pictured);
        f.restore_interval(&path, &save);
        run = save.resume(&run).unwrap();
        assert_eq!(before, run.checkpoint());
        assert_eq!(f.saved_at, run.simulation().ticks());
        assert_eq!(f.clock.interval, Interval::Minutes15);
        assert_eq!(f.clock.elapsed, 0);
        let mut d = f.open(FileMode::Save);
        f.action(&mut d, FileAction::Use(9), &mut run, true)
            .unwrap();
        assert_eq!(
            fs::read(manual.with_extension("previous.s2rs")).unwrap(),
            first
        );
        assert_eq!(f.numbers[9], 4);
        assert_eq!(f.newest(), Some(9));
        let menu = Files::in_dir(&root, Path::new(""), f.dir.clone());
        assert_eq!(menu.newest(), Some(9));
        assert_eq!(menu.path(menu.newest().unwrap()).unwrap(), manual);
        assert_eq!(run.step(), live.step());
        assert_eq!(run.checkpoint(), live.checkpoint());
        let good = Save::read(&manual).unwrap();
        fs::write(manual.with_extension("s2rs.info"), b"broken").unwrap();
        f.restore_interval(&manual, &good);
        assert_eq!(f.clock.interval, Interval::Off);
        assert_eq!(
            Save::read(&manual).unwrap().encode().unwrap(),
            good.encode().unwrap()
        );
        let before = run.checkpoint();
        fs::write(&manual, b"damaged").unwrap();
        assert!(f
            .action(&mut load, FileAction::Use(9), &mut run, true)
            .is_err());
        assert!(f
            .action(&mut d, FileAction::Use(9), &mut run, true)
            .is_err());
        assert_eq!(fs::read(&manual).unwrap(), b"damaged");
        let backup = manual.with_extension("previous.s2rs");
        assert_eq!(fs::read(&backup).unwrap(), first);
        // A valid but unrelated manual snapshot at the auto path must
        // survive even if the previous autosave's record is still present.
        fs::copy(&backup, &auto).unwrap();
        assert!(Info::read(&auto, &Save::read(&auto).unwrap()).is_none());
        f.clock.reset(Interval::Minutes15);
        f.clock.elapsed = 7199;
        assert!(f.after_tick(&mut run, true).is_err());
        assert_eq!(fs::read(&auto).unwrap(), first);
        fs::remove_file(auto.with_extension("s2rs.info")).unwrap();
        assert!(f.save(AUTO_SLOT, &mut run, true).is_err());
        assert_eq!(fs::read(&auto).unwrap(), first);
        fs::write(&auto, b"damaged").unwrap();
        f.clock.reset(Interval::Minutes15);
        f.clock.elapsed = 7199;
        assert!(f.after_tick(&mut run, true).is_err());
        assert_eq!(fs::read(&auto).unwrap(), b"damaged");
        assert_eq!(before, run.checkpoint());
        // A cancelled or failed save must leave the live notice, the
        // reminder clock and unrelated mail intact. A successful manual
        // slot or autosave must remove it from both copies immediately.
        use coloniae::{
            logistics::Manage,
            sim::replay::{Command, Stamp},
        };
        for (index, hour) in [(0, false), (AUTO_SLOT, true)] {
            if index == AUTO_SLOT {
                fs::remove_file(&auto).unwrap();
            }
            let now = run.simulation().ticks();
            let stamp = Stamp {
                tick: now + 1,
                sequence: 99,
            };
            // The economy can already have unread production letters.
            // Mark just those read so that fresh() isolates the new reminder.
            let prior = run.logistics().unwrap().mailbox().serial();
            run.schedule(
                Stamp {
                    sequence: 98,
                    ..stamp
                },
                Command::Manage(Manage::ReadMail(prior)),
            )
            .unwrap();
            run.schedule(stamp, Command::Manage(Manage::RemindSave { hour }))
                .unwrap();
            run.step();
            assert!(run.logistics().unwrap().mailbox().fresh());
            let due = f.saved_at;
            let with_notice = run.checkpoint();
            f.action(&mut d, FileAction::Cancel, &mut run, true)
                .unwrap();
            assert!(f.save(9, &mut run, true).is_err());
            assert_eq!(f.saved_at, due);
            assert!(run.checkpoint() == with_notice);
            if index == AUTO_SLOT {
                f.clock.reset(Interval::Minutes15);
                f.clock.elapsed = 7199;
                assert!(f.after_tick(&mut run, true).unwrap());
            } else {
                f.action(&mut d, FileAction::Use(index), &mut run, true)
                    .unwrap();
            }
            assert_eq!(f.saved_at, now + 1);
            assert!(!run.logistics().unwrap().mailbox().fresh());
            let loaded = Save::read(&f.path(index).unwrap())
                .unwrap()
                .resume(&run)
                .unwrap();
            assert!(loaded.checkpoint() == run.checkpoint());
            assert!(f.reminder(now + 14400).is_none());
            assert!(f.reminder(now + 14401).is_some());
        }
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn continue_skips_incompatible_newer_saves_and_empty_slots() {
    let mut f = Files::in_dir(Path::new(""), Path::new(""), None);
    f.dir = Some(PathBuf::from("slots"));
    assert_eq!(f.newest_matching(|_| true), None);
    f.numbers[1] = 5;
    f.numbers[4] = 2;
    f.numbers[AUTO_SLOT] = 6;
    assert_eq!(f.newest_matching(|_| true), Some(AUTO_SLOT));
    assert_eq!(
        f.newest_matching(|p| p != f.path(AUTO_SLOT).unwrap()),
        Some(1)
    );
    assert_eq!(f.newest_matching(|_| false), None);
}
