# Moving to Coloniae II

*Vexilla · Viae · Vici*

Coloniae II is an independent native Rust strategy game engine compatible
with The Settlers II Gold Edition. Keep your checkout, installation and
external resources where they are. Build and launch from the repository root.

```sh
cargo build --release --locked
./target/release/coloniae
```

## Linux player files

Windows uses a fresh [local profile](PLAYER_GUIDE.md#files-and-recovery). Copy native saves and the matching external books manually when switching systems.

The first launch copies files from each old directory into its new sibling.
An absolute XDG variable selects the parent of **both** directories. An
empty or relative value falls back to the corresponding location under
`HOME`. Without an absolute base the engine skips that location.

| Base variable | Default old directory | Default new directory |
| --- | --- | --- |
| `XDG_CONFIG_HOME` | `~/.config/settlers2-rs/` | `~/.config/coloniae/` |
| `XDG_STATE_HOME` | `~/.local/state/settlers2-rs/` | `~/.local/state/coloniae/` |
| `XDG_DATA_HOME` | `~/.local/share/settlers2-rs/` | `~/.local/share/coloniae/` |

- Settings stay in `config.toml`. State includes Roman and World unlocks
  and victories, Cozy favourites, numbered slots, autosaves, backups,
  metadata and previews. Nested player files, including mods and visual
  packs, keep their relative paths. The developer archive at the top-level
  `review/` under the data directory stays where it is.
- Existing destination entries win regardless of timestamp. Each new file
  is a separate copy with the original modification time. The importer
  skips symbolic links and special files. It never removes the old tree.
- The importer publishes complete files without replacement. If an I/O
  error interrupts the import, resolve the reported problem and relaunch.
  Each successfully imported root gets a `.coloniae-imported` marker.
  Later launches leave that tree alone, including files you have since
  deleted. Changes made with the old executable stay in the old tree.
- Keep using the same `S2_*` environment variables, `--data`, `--map`,
  `--load` and `--visual-pack` paths. The importer does not rewrite paths
  inside files, select a visual profile or install mods. Gold remains the
  default. Select [Cozy](PLAYER_GUIDE.md#cozy) explicitly.

If an existing slot prevented a copy, open the legacy save directly.
For example, with the default state directory, run

```sh
./target/release/coloniae --load "$HOME/.local/state/settlers2-rs/saves/slot-1.s2rs"
```

The [native format](NATIVE_SAVES.md) still uses `.s2rs`, the eight-byte
`S2RSAVE\0` magic, versions 1–18 and the same checksums. Migration does
not parse the payload. On load the engine performs its usual map,
installation, version and integrity checks.

## Desktop integration

The Linux executable and X11 window class are both `coloniae`. The
[desktop entry](../packaging/coloniae.desktop) is optional. For a local
launcher, make the built executable available as `coloniae` on the desktop
session's `PATH` and place the entry under
`${XDG_DATA_HOME:-$HOME/.local/share}/applications/`. A symlink to the
release executable keeps the development layout for Cozy. The build
installs nothing in your home directory.

## Repository rename

On 29 December 2026, the existing GitHub repository was renamed in place
from `xi-void/settlers2-rs` to [xi-void/coloniae](https://github.com/xi-void/coloniae).
Repository ID `1509354022`, public visibility, collaborator roles and
branch protection were unchanged. The issue lists were empty before and
after. The complete remote ref list matched, with `HEAD` pointing to
`main` at `a4c30132706d01a3ac3c05086ff1af5167ebacc2`.

For another existing checkout using HTTPS, inspect the configured
URLs and update `origin` directly. Verify the new endpoint without redirects.

```sh
git remote -v
git remote set-url origin https://github.com/xi-void/coloniae.git
git remote -v
git -c http.followRedirects=false ls-remote --symref origin
```

If the checkout uses SSH, retain SSH with
`git@github.com:xi-void/coloniae.git`. A separately configured push URL
needs its own `git remote set-url --push origin` update. Check local
launchers and automation for executable names. Leave the local directory,
Git history, workspace and trust settings intact. Both Cargo packages
remain GPL-3.0-only with publishing disabled.

## Verification

Run `cargo test --locked --test migration` without game files. The tests
launch subprocesses with isolated home and XDG directories. With
`S2_DATA` set to the German Gold installation, add
`-- --include-ignored` to check a real MISS200 snapshot, its checksum
and 128 ticks of replay after import.

For native checks, follow [the installation guide](TESTING.md#installation-checks).
Use disposable copies of the old directories, run the launcher twice and
compare each imported file with the source. Open the same saves in both
builds against the same installation and compare the reported map and tick.

Dated verification reports keep the executable names associated with
their original builds and hashes. Use `target/release/coloniae` and
`--bin coloniae` for current runs. Recorded private fixture paths and
third-party titles still identify the originals.

### Local verification on 29 December 2026

Debian x86-64, Rust 1.100.1, starting at `a4c3013`. Both packages retained
GPL-3.0-only and `publish = false`. All 94 third-party lockfile entries
matched. The checkout, index and working edits were unchanged by the
remote update. Both fetch and push used the same HTTPS URL. There was
no explicit push URL.

- `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`,
  the corresponding workspace checks and `desktop-file-validate packaging/coloniae.desktop`
  passed. `cargo test --locked` passed 533 tests with 207 opt-in tests.
  All five tests in `cargo test --locked --test migration -- --include-ignored`
  passed with German Gold.
- With both Gold installations and a SoundFont available,
  `cargo test --release --locked -- --include-ignored --nocapture`
  reported 740 passes and zero failures. Nine of the 14
  [private save fixtures](TESTING.md#optional-audio-and-save-fixtures)
  matched. Checks that need `S2_SOLDIER_SAVE`, `S2_DISPATCH_SAVE`,
  `S2_TRADE_SAVE`, `S2_ARCHIPELAGO_SAVE` or `S2_DIRECT_SAVE` returned
  early because those fixtures were unavailable.
- `cargo build --release --locked` produced `target/release/coloniae`,
  10,378,928 bytes, SHA-256
  `2bb9d35c46a07e2174b3579c664e1527b151ee8e2eaadd9bf3d9b019464e9578`.
  `--inspect 33 38` on German MISS200 matched the earlier executable.
- Two launches with disposable copies of the old XDG trees preserved
  the bytes and modification times of one settings file and 44 state
  files. Each imported file had its own inode. The original profiles
  remained in place.
- In a temporary profile, an unreadable mod stopped the import before
  completion. Restoring read access and relaunching with `--inspect 33 38`
  copied the missing file and kept an older destination file intact.
  A user-executable helper and a non-UTF-8 filename carried over. Six
  simultaneous launches imported 96 files of 64 KiB each with matching
  contents and no temporary files left behind.
- On Xvfb with server reset disabled, `--load` restored ten numbered
  slots and ten previous copies at the same maps and ticks as the old
  executable. The sample covered v1, v8, v9, v11, v12, v14, v15 and v18.
  A separate headless comparison resumed each file in both engines,
  acknowledged any open diary at the next tick and re-encoded at offsets
  0, 1 and 128. All 60 pairs matched byte for byte. Each decoded
  checkpoint matched its live replay.
- The release `baseline`, `routing` and `replay` examples ran headlessly.
  MISS200 repeated 1,163,520 ticks and 3,490,560 commands with seed 1234.
  With the imported Roman IV two-route save as `S2_MARITIME_SAVE`,
  `S2_MARITIME_TICKS=100000 target/release/examples/maritime` advanced
  from tick 36,363 to 136,363. All 21 restores matched continuous play.
- The Gold launcher opened Roman I and returned to the menu. The Gold
  load dialog and Cozy Continue both restored Roman IV at tick 135,823.
  A first launch with `--campaign continue` selected Roman V from migrated
  unlocks. In German and English Roman I, dismissing the diary, showing
  building sites, pausing and using **Ctrl+S** and **Ctrl+O** restored
  tick 25 with pause intact. Both saves had CRC32 `0f052d53`.
- X11 reported the new title and `coloniae` class. With matching settings
  the 640 × 480 Gold title screen had zero changed pixels. In German
  and English Cozy frames at five seconds, changes were confined to the
  heading at 640 × 480 and 1280 × 720. These were native comparisons on a
  virtual display. No DOS or physical monitor comparison was performed.
- With `S2_PRESENT=gl S2_GL_VERIFY=1`, the release `gl_pixels` test on
  Xvfb and Mesa llvmpipe found zero differences from the CPU reference at
  533 × 333, 971 × 797 and 1920 × 1080.
