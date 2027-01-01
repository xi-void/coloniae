//! Exercise real startup in subprocesses so tests never change the runner's
//! HOME, XDG variables, game files or desktop. No installation is required.
#![cfg(target_os = "linux")]
use std::{
    env, fs,
    os::unix::{fs::symlink, net::UnixListener},
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, UNIX_EPOCH},
};

struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        let path = env::temp_dir().join(format!("coloniae-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        fs::create_dir(path.join("game")).unwrap();
        Self(path)
    }

    fn command(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_coloniae"));
        cmd.env_clear()
            .current_dir(&self.0)
            .env("HOME", &self.0)
            .env("S2_DATA", self.0.join("game"))
            .arg("--silent");
        cmd
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn put(path: &Path, contents: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn expect_error(cmd: &mut Command, expected: &str) {
    let output = cmd.output().unwrap();
    assert!(!output.status.success());
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(message.contains(expected), "{message}");
}

#[test]
fn help_and_invalid_arguments_leave_legacy_data_alone() {
    let home = Home::new("help");
    put(&home.0.join(".config/settlers2-rs/config.toml"), b"");
    let help = home.command().arg("--help").output().unwrap();
    assert!(help.status.success());
    let text = String::from_utf8(help.stdout).unwrap();
    assert!(text.contains("Coloniae II — Vexilla · Viae · Vici"));
    assert!(text.contains("coloniae [--visual-profile"));
    let version = home.command().arg("--version").output().unwrap();
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8(version.stderr)
            .unwrap()
            .contains("forest-wildlife v3 enabled"),
        cfg!(feature = "forest-wildlife")
    );
    assert_eq!(
        String::from_utf8(version.stdout).unwrap().trim(),
        format!(
            "coloniae {} (Coloniae II — Vexilla · Viae · Vici)",
            env!("CARGO_PKG_VERSION")
        )
    );
    expect_error(home.command().arg("--oops"), "coloniae: unknown argument");
    assert!(!home.0.join(".config/coloniae").exists());
}

#[test]
fn first_continue_reads_migrated_progress_and_config_uses_home_fallback() {
    let home = Home::new("continue");
    let config = home.0.join(".config");
    let state = home.0.join(".local/state");
    put(
        &config.join("settlers2-rs/config.toml"),
        b"[audio]\nmusic_volume = 5\n",
    );
    // A malformed record proves the very first continue read reached the
    // migrated profile before trying to open game assets.
    put(&state.join("settlers2-rs/roman.progress"), b"broken");
    expect_error(
        home.command()
            .env("XDG_CONFIG_HOME", "relative")
            .env("XDG_STATE_HOME", "")
            .args(["--campaign", "continue"]),
        "coloniae: invalid campaign progress",
    );
    let new = config.join("coloniae/config.toml");
    assert_eq!(fs::read(&new).unwrap(), b"[audio]\nmusic_volume = 5\n");
    fs::write(&new, b"[audio]\nmusic_volume = 200\n").unwrap();
    expect_error(
        home.command().args(["--inspect", "1", "1"]),
        "volumes must be 0..127",
    );
    assert_eq!(
        fs::read(config.join("settlers2-rs/config.toml")).unwrap(),
        b"[audio]\nmusic_volume = 5\n"
    );
}

#[test]
fn xdg_merge_preserves_nested_files_times_and_every_existing_destination() {
    let home = Home::new("xdg");
    let old = home.0.join("state/settlers2-rs");
    let new = home.0.join("state/coloniae");
    let files = [
        "saves/slot-1.s2rs",
        "saves/slot-1.s2rs.info",
        "saves/slot-1.s2rs.preview",
        "saves/slot-1.previous.s2rs",
        "saves/slot-1.previous.s2rs.info",
        "saves/autosave.s2rs",
        "saves/autosave.s2rs.info",
        "saves/autosave.s2rs.preview",
        "roman.progress",
        "roman.completed",
        "world.progress",
        "world.completed",
        "cozy-favourites.txt",
        "mods/local/extra.bin",
    ];
    let time = UNIX_EPOCH + Duration::from_secs(12345);
    for name in files {
        put(&old.join(name), name.as_bytes());
        fs::File::open(old.join(name))
            .unwrap()
            .set_modified(time)
            .unwrap();
    }
    put(&old.join("saves/slot-2.s2rs"), b"legacy");
    put(&new.join("saves/slot-2.s2rs"), b"newer");
    put(&home.0.join("cfg/settlers2-rs/config.toml"), b"");
    put(&home.0.join("cfg/coloniae/config.toml"), b"[display]\n");
    put(
        &home.0.join("data/settlers2-rs/visuals/cozy/pack.toml"),
        b"pack",
    );
    put(&home.0.join("data/settlers2-rs/review/archive"), b"local");
    put(&home.0.join(".config/settlers2-rs/untouched"), b"unused");
    let launch = || {
        // A synthetic opaque payload reaches the existing decoder intact.
        expect_error(
            home.command()
                .env("XDG_CONFIG_HOME", home.0.join("cfg"))
                .env("XDG_STATE_HOME", home.0.join("state"))
                .env("XDG_DATA_HOME", home.0.join("data"))
                .arg("--load")
                .arg(new.join("saves/slot-1.s2rs")),
            "missing S2RS save header",
        );
    };
    launch();
    for name in files {
        assert_eq!(fs::read(old.join(name)).unwrap(), name.as_bytes());
        assert_eq!(fs::read(new.join(name)).unwrap(), name.as_bytes());
        assert_eq!(
            fs::metadata(new.join(name)).unwrap().modified().unwrap(),
            time
        );
    }
    assert_eq!(fs::read(new.join("saves/slot-2.s2rs")).unwrap(), b"newer");
    assert_eq!(
        fs::read(home.0.join("cfg/coloniae/config.toml")).unwrap(),
        b"[display]\n"
    );
    assert_eq!(
        fs::read(home.0.join("data/coloniae/visuals/cozy/pack.toml")).unwrap(),
        b"pack"
    );
    assert!(!home.0.join("data/coloniae/review").exists());
    assert!(!home.0.join(".config/coloniae").exists());
    fs::remove_file(new.join("cozy-favourites.txt")).unwrap();
    fs::write(new.join("world.completed"), b"later").unwrap();
    launch();
    assert!(!new.join("cozy-favourites.txt").exists());
    assert_eq!(fs::read(new.join("world.completed")).unwrap(), b"later");
    assert_eq!(
        fs::read(old.join("world.completed")).unwrap(),
        b"world.completed"
    );
}

#[test]
fn migration_ignores_links_and_special_files_and_protects_the_installation() {
    let home = Home::new("links");
    let old = home.0.join(".local/state/settlers2-rs");
    let new = home.0.join(".local/state/coloniae");
    let game = home.0.join("game");
    put(&old.join("mods/file"), b"mod");
    put(&old.join("world.progress"), b"broken");
    symlink(&game, old.join("external")).unwrap();
    let _socket = UnixListener::bind(old.join("socket")).unwrap();
    fs::create_dir(&new).unwrap();
    symlink(&game, new.join("mods")).unwrap();
    put(&game.join("settlers2-rs/slot"), b"original");
    expect_error(
        home.command()
            .env("XDG_STATE_HOME", &game)
            .args(["--world-campaign", "continue"]),
        "inside the game installation",
    );
    assert!(!game.join("coloniae").exists());
    expect_error(
        home.command().args(["--world-campaign", "continue"]),
        "invalid campaign progress",
    );
    assert!(!game.join("file").exists());
    assert!(!new.join("external").exists());
    assert!(!new.join("socket").exists());
    assert_eq!(fs::read(old.join("mods/file")).unwrap(), b"mod");
}

#[test]
#[ignore = "requires German Gold game files"]
fn imported_snapshot_keeps_its_checksum_and_replay_continuation() {
    use coloniae::{
        assets::Map,
        logistics::{GoldStart, Stock},
        sim::replay::{
            save::{Save, Scenario},
            Replay,
        },
        world::WorldRules,
    };
    let home = Home::new("replay");
    let game = PathBuf::from(env::var_os("S2_DATA").unwrap())
        .canonicalize()
        .unwrap();
    let name = "DATA/MAPS/MISS200.WLD";
    let rules = WorldRules::load(&game).unwrap();
    let mut map = Map::load(&game.join(name)).unwrap();
    let stock = GoldStart::load(&game, Stock::Normal).unwrap();
    let mut live =
        Replay::with_hq(&mut map.world, &rules, map.start.unwrap(), stock, 1234).unwrap();
    live.initialize_reserve();
    live.step();
    let slot = "saves/slot-1.s2rs";
    let old = home.0.join(".local/state/settlers2-rs").join(slot);
    let new = home.0.join(".local/state/coloniae").join(slot);
    let snapshot = Save::capture(&live, name, Scenario::Settlement).unwrap();
    let checksum = snapshot.write(&old, &game).unwrap();
    let result = home
        .command()
        .arg("--data")
        .arg(&game)
        .args(["--inspect", "33", "38"])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let bytes = fs::read(&new).unwrap();
    assert_eq!(bytes, fs::read(old).unwrap());
    assert_eq!(&bytes[..8], b"S2RSAVE\0");
    assert_eq!(&bytes[14..18], &checksum.to_le_bytes());
    let mut restored = Save::read(&new).unwrap().resume(&live).unwrap();
    assert!(restored.checkpoint() == live.checkpoint());
    for _ in 0..128 {
        assert_eq!(restored.step(), live.step());
    }
    assert!(restored.checkpoint() == live.checkpoint());
}
