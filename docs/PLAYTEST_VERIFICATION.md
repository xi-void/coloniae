# Public Playtest 1 release review

1 January 2027 · `xi-void/coloniae` · proposed tag `v0.1.0-playtest.1`

**Release preparation only.** Linux and Windows GNU candidates passed
the checks below. The experimental Windows build was tested with Wine.
Native Windows 10 and 11 testing is a public playtest objective. The
milestone is based on `bcbbb16`. Build and verify fresh release archives
from the chosen commit before tagging or publishing.

[Complete English release text and German announcement](PLAYTEST_RELEASE.md) ·
[Build instructions and acceptance checklist](PLAYTEST_BUILD.md) ·
[Feedback guide](../packaging/PLAYTEST.txt) ·
[Public issues](../packaging/KNOWN-ISSUES.txt)

## Release preparation review

1 January 2027 · The maintainer confirmed the team generated all three
Military Academy sprites for Coloniae II using ChatGPT image generation
and authorized their inclusion in this release. The [artwork notice](../packaging/notices/Academy.txt)
identifies each source PNG and its role. The historical [development
record](M016_6_VERIFICATION.md) describes the HTML handoff.

The [distribution review](PLAYTEST_BUILD.md#distribution-review) found
no conflicting terms for the planned packages. Target-filtered Cargo
metadata identified 55 Linux and 49 Windows GNU registry packages, 59
distinct versions across both sets. The audit checked their license
expressions and notices, including the winapi-rs headers for the GNU
import package. Downloads of all 94 registry entries matched Cargo.lock.
The SDL2 source archive and Windows ZIP matched the upstream SHA-256
digests. The notices match the SDL release text and the Debian MinGW-w64
12.0.0-5 copyright file apart from whitespace normalization.

The updated packager includes the Academy notice and a source index.
The release archive name in that index is reserved for publication.
The source archive contains both crates, all three original PNG inputs
and the build scripts. External dependencies use pinned registry sources.
Keep the optional Cozy pack outside these archives. Review its provenance
separately before packaging it.

The preparation check reran formatting, Clippy with warnings denied,
Windows GNU all-target compilation and five named cases for portable map
IDs, preferences, shortcuts, Alt+Enter and campaign progress. All passed.
Packaging in a temporary directory produced 137 Linux, 124 Windows and
313 source entries. Archive checks covered SHA-256, file lists, source
identity, Linux execute permission, PE imports, license notices and source
URLs. Both executables and SDL2 matched the earlier tested bytes. These
temporary checks leave the initial local candidates untouched.

The remaining release step is a separate decision to build, verify and
publish from a specific commit. Physical Windows testing, the isolated
Linux loading report, long games and campaign completion remain open.
Neither the Wine checks nor the Linux samples establish full compatibility.

## Scope and evidence

- The [M016.8d review](M016_8D_VERIFICATION.md) records better long-run
  territorial retention and fewer losses to stones, mixed shorter results
  and continuing losses of generals. The tool supply follow-up and initial
  HQ road grid are included. No new planning, production or battle changes
  were made. Overseas expansion and sustained AI performance remain open.
- [M020.1](M020_1_VERIFICATION.md) added the shared browser, TOML books,
  unlocks and v22 continuation. Only Tyrannus I has a playable external
  chapter. Save formats and simulation ticks are unchanged. Existing Academy
  rules and continuous supply remain in force. Gold is the default.
- The [workspace](../Cargo.toml) and [presentation crate](../host/gl/src/lib.rs)
  isolate Linux X11, MIT-SHM, rustix and EGL behind target selection.
  Windows uses minifb's Win32 client and the existing logical image and
  CPU scaler. No X11, rustix or Wayland dependency appeared in the Windows
  Cargo tree. No simulation parallelism, new hardware requirement or
  host CPU tuning was introduced.
- Win32 keeps the window and repaint buffer alive across message pumps.
  Alt+Enter uses the containing monitor and restores placement. Input
  handles Alt, wheel units, client coordinates, right capture and recentering.
  The host clears held inputs on lost focus. A mismatched virtual Wine
  monitor reported a 1024×768 display while the X11 root was 2200×1300.
  Client dimensions could grow past 10,000 pixels during fullscreen.
  Bounding the backing store and input viewport to reported desktop or
  monitor dimensions controlled allocation in that case. The large
  mismatched outer window remains a Wine caveat. Matching displays
  restored normally. Test mixed DPI and monitor transitions on Windows.
- Windows uses local app data, wide Win32 calls, a native folder dialog,
  a remembered validated path, and optional DLLs beside the executable.
  Randomized Free Play obtains its single host seed from the system
  before replay. Map IDs now use forward slashes. External book map
  filenames reject colons to avoid Windows drive and stream syntax.
  Rename any such Linux-only inputs before starting a new campaign.
  Changing a manifest invalidates its old fingerprint.
- The [storage adapter](../src/storage.rs) retains private Unix creation
  and directory sync. Windows uses inherited ACLs and flushes file contents.
  Power-loss durability, concurrent pack directory replacement and remote
  filesystems were outside the checks. Use trusted local packs.
  See [host deviations](DEVIATIONS.md#playtest-1-host-support).

## Initial candidate artifacts

These measurements predate the final notices and source index. Use them
only for the original candidate. The archives were packaged twice and
the two manifests matched. This checks local repackaging with the same
build inputs. A fresh compiler or linker can give different hashes.

| Archive | Bytes | SHA-256 |
| --- | ---: | --- |
| `coloniae-0.1.0-playtest.1-linux-x86_64.tar.gz` | 4,055,151 | `2f3242d62883ce26628c0804d1022926c0b0bf16b88050b22d3e706e05e4515f` |
| `coloniae-0.1.0-playtest.1-windows-x86_64.zip` | 5,550,518 | `86bb32adf7c5167c82099ba47e672d9d76fc4be6154462e3c820008998c34767` |
| `coloniae-0.1.0-playtest.1-source.tar.gz` | 1,285,985 | `1f090e0a89b1fd3d10148a2c860014c70d2c6f1345b63ae41db6fe8313cecda1` |

Both binary archives contain the GPL, per-target licenses and dependency
index, two quick starts, known issues and the playtest guide. The Linux
archive includes the optional desktop entry. Windows includes the
unmodified SDL2 x64 runtime and upstream README. The index covers 55 Linux
and 49 Windows Cargo packages including build and test dependencies.
The three archives contained 135 Linux, 122 Windows and 311 source files.
Inspection checked regular entries, safe relative paths, case collisions,
the binary file lists, source contents against the working tree and the
absence of game data, saves, visual packs and private fixtures. The only
source image inputs are the three Academy PNGs.

The Linux executable is 11,114,224 bytes. On Debian 13, `ldd` resolved
the GNU loader, libc, libm and libgcc_s. The highest referenced glibc
version was 2.35. X11 and Xcursor are runtime-loaded. The Windows executable
is 14,630,596 bytes. MinGW objdump reported the **Windows GUI** subsystem
and Windows system imports. SDL2.dll is 1,586,176 bytes and also imports
system DLLs. Neither PE required a MinGW, GCC or pthread DLL. Compiler
diagnostic strings contain local Cargo and rustup paths. These are not
runtime dependencies. Consider remapping build paths before public builds.

## Packaged workflows

ThinkPad X270, Debian 13 x86_64, Rust 1.100.1, MinGW-w64 GCC 14.2 POSIX,
Wine 10.0. All runs used separate profiles, private displays and copies
of the installed Gold editions. The process working directory was outside
both the checkout and extraction. Executables and SDL2 in the original
candidate archives were compared byte for byte with the tested files after guide
edits. All 656 files in the two disposable installations retained the
same SHA-256 and file count. No personal save or settings directory was
used for writes.

| Workflow | Native Linux | GNU executable under Wine |
| --- | --- | --- |
| First launch | Missing Gold diagnostic, German and English home directory discovery, data override | Native picker selected a German path with spaces and umlauts, validated and remembered it. Restart skipped the picker. The development probe also rejected a wrong folder. Missing explicit path gave bilingual guidance. |
| GOG | English home directory and Free Play on MAP01 | English automatic discovery in the common GOG folder and Free Play on MAP01. A simulated registry value selected German data. Verified priority of --data over S2_DATA over discovery. |
| Ordinary German menus | Free Play with computer opponents on KARTE01, Roman I, World I and external Die Schuhe | Same four launches, including the unified campaign menu and local external book |
| Session changes | Return to menu, start another map, save and load at tick 26, restart and Continue | Return to menu, start another map, save and load at tick 3, restart and Continue. An overwrite at tick 36 preserved a previous copy. |
| Display and input | All seven logical sizes, right drag, pause, keyboard shortcuts, resize, Alt+Enter, minimize, activate and restore | All seven logical sizes with a 1024×768 virtual monitor. Larger images scaled to fit. Right drag, pause, shortcuts, resize, Alt+Enter, minimize and restore worked. |
| Audio | SDL dummy output produced nonzero samples. Silent mode and an invalid driver both allowed gameplay. | SDL dummy output produced nonzero samples. Silent mode worked. An isolated executable opened the transferred save without SDL2.dll and reported the retry. |
| External visuals | An added local visuals/cozy beside the extracted binary opened the Cozy menu with explicit opt-in | The same executable-relative lookup worked with the separate local pack |
| Profiles | Linux migration cases passed, including imported replay continuation | Per-user config, remembered directory, slots, sidecars and campaign book discovery observed. Native desktop log redirection and ACLs still need real-machine checks. |

The Linux Free Play save crossed to Windows at tick 26. Wine resumed,
advanced and saved it at tick 36. Linux reopened that file at tick 36.
A separate Wine Die Schuhe save opened on Linux at tick 3 with identical
book and map inputs. These were lone .s2rs transfers with Unicode filenames.
A deterministic MISS200 check also compared every byte with a shared tick-48
checkpoint. Both targets matched direct and restored play to tick 176 and
printed archive CRC32 `f5b36d3b`. Six additional manual and autosave
checksums agreed at ticks 481, 7681, 14881 twice, 14883 and 14884. The
last was `51d955e7`. These cases do not establish all-map determinism or
revalidate every historical save version.

## Windowed Linux loading report

**No persistent loading picture observed.** The X11 check used Xvfb with
Openbox at 2200×1300. A missing input method on this private server
initially prevented window creation. Setting `XMODIFIERS=@im=none` for the
test session fixed setup. Both MIT-SHM and forced OpenGL on llvmpipe
showed the settlement or diary at 1920×1080 without toggling fullscreen.

A second display used headless Weston 14, rootful XWayland 24.1.6 and
Openbox at 2200×1300. Launch the packaged program from another folder
with a disposable German profile and these settings, once per backend.

```sh
S2_TIMING=1 S2_PRESENT=gl "$exe" --silent --windowed --resolution 1920x1080
S2_TIMING=1 S2_PRESENT=cpu "$exe" --silent --windowed --resolution 1920x1080
```

From the title choose Free Play, leave the default opponents on Der Ring,
start, return with Alt+Q, then start Roman I, World I and Free Play again.
Check each frame before touching fullscreen. All eight presentations showed
the correct map or diary. Logs confirmed Mesa Intel HD Graphics 520 or
MIT-SHM. In short three-second samples the Intel run showed 44–60 fps
and CPU 39–53 fps with 7.96–7.99 ticks/s and zero reported debt across
the runs. This is a startup observation on a headless compositor. There
was no controlled before-and-after measurement, long economy soak or
physical desktop comparison. No speculative change was made to the Linux
loading path. Keep collecting display, edition, map and Alt+Enter reports.

## Reproduction and limits

Use the [Debian toolchain setup](PLAYTEST_BUILD.md#linux-and-debian-cross-build)
and [native Windows recipe](PLAYTEST_BUILD.md#native-windows-build).
From a fresh checkout with those tools on PATH and Rust 1.100.1 selected,
the local packaging commands are

```sh
CARGO_TARGET_DIR="$PWD/target/playtest-linux" python3 packaging/package.py linux
python3 packaging/package.py windows
python3 packaging/package.py source
(cd dist && sha256sum --quiet -c SHA256SUMS)
```

The local Windows invocation used `--sdl` with a previously downloaded
copy of the pinned upstream ZIP. Both paths check the same digest. The
cross compiler and display tools were unpacked into scratch space. CI
uses native runners and must be reviewed separately.

On this Debian 13 host the native compiler, Python and rustup were already
available. To reproduce the temporary cross-compiler setup without root,
run the following in the same shell **before** the packaging commands.
The directory can be removed after building.

```sh
rustup target add x86_64-pc-windows-gnu
tools=$(mktemp -d)
(
  set -e
  cd "$tools"
  apt-get -qq download binutils-mingw-w64-x86-64 gcc-mingw-w64-x86-64-posix \
    gcc-mingw-w64-x86-64-posix-runtime mingw-w64-common mingw-w64-x86-64-dev
  for file in ./*.deb
  do
    dpkg-deb -x "$file" sys
  done
  ln -s x86_64-w64-mingw32-gcc-posix sys/usr/bin/x86_64-w64-mingw32-gcc
)
export PATH="$tools/sys/usr/bin:$PATH"
export LD_LIBRARY_PATH="$tools/sys/usr/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
```

Formatting, locked Clippy with warnings denied, Windows GNU all-target
checking, both locked release builds, manifest verification, and
`git diff --check` passed. Both targets passed `cargo check -q --offline
--locked --bin coloniae` in the extracted source tree using a fresh
target directory, cached dependencies and the GNU target flag for Windows.
No full test suite was run. In a disposable environment
as described in the build guide, the selected Linux cases were

```sh
cargo test -q --locked --bin coloniae --test playtest --test migration --test installation \
  portable_playtest_checkpoint -- --include-ignored --test-threads=1 --nocapture \
  alt_enter_is_a_single_host_event_and_does_not_confirm_dialogs \
  shortcuts_capture_modifiers_and_leave_plain_controls_alone \
  resolved_map_keeps_its_relative_identity_when_saving_again \
  preferences_round_trip_and_bad_files_are_preserved \
  manual_slots_and_repeating_autosaves_are_independent_and_resume_exactly \
  music_is_independent_of_speed_pause_save_and_replay \
  native_campaign_progression_persists_across_book_updates \
  imported_snapshot_keeps_its_checksum_and_replay_continuation \
  help_and_invalid_arguments_leave_legacy_data_alone installed_maps_and_terrain_pages
cargo test -q --locked --bin coloniae playtest_map_names_are_portable_across_native_separators
S2_DATA="$ENGLISH_COPY" cargo test -q --locked --test installation \
  installed_maps_and_terrain_pages -- --ignored --nocapture
```

All 13 selected Linux executions passed. The map check resolved ten
Roman and nine World mission files per edition. It rendered 48 German
and 49 English maps, with the expected shifted German AKARTE08 rejection.
Wine passed the named shortcut, Alt+Enter, preferences, portable name,
Windows wheel, manual and autosave, campaign progress and checkpoint
cases. The checkpoint also ran via Cargo with a Wine target runner.

A developer piping multiline `--inspect` output into an early-closing
consumer can trigger Rust's broken-pipe diagnostic. Capture the full
output before filtering. This was separate from normal graphical startup.
Still open are real sound, optional Windows FluidSynth, physical displays
and mixed DPI, native Windows, a real Galaxy installation, complete
campaign and maritime playthroughs, a broader historical save matrix,
long economy performance and publication of verified release artifacts.
