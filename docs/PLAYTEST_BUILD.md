# Building Public Playtest 1

Proposed tag `v0.1.0-playtest.1` for `xi-void/coloniae`. Run these commands
from the repository root or the extracted source directory. Use a clean
`dist` directory per build. Packaging reads the working tree, including
uncommitted source. It never tags, publishes or modifies the Git index.

The [release copy](PLAYTEST_RELEASE.md), [player information](../packaging/PLAYTEST.txt)
and [known issues](../packaging/KNOWN-ISSUES.txt) accompany a local review
candidate. Build public artifacts from a clean release commit. The full project
contains additional development reports and optional art omitted from the
source snapshot.

## Linux and Debian cross-build

Use Debian x86_64, Python 3.11 or later, rustup with Rust documentation,
a native C compiler and the GNU MinGW-w64 cross-compiler. Dependency
download requires network access on the first run. For Debian 13, the
system packages for a build machine include

```sh
sudo apt-get install -qq build-essential pkg-config python3 ca-certificates \
  gcc-mingw-w64-x86-64-posix binutils-mingw-w64-x86-64
rustup toolchain install 1.100.1 --profile default --component rust-docs
export RUSTUP_TOOLCHAIN=1.100.1
rustup target add x86_64-pc-windows-gnu
export CARGO_BUILD_JOBS=2
python3 packaging/package.py all
(cd dist && sha256sum --quiet -c SHA256SUMS)
```

The individual steps, with a separate Linux target directory as used for
the local candidate, are

```sh
CARGO_TARGET_DIR="$PWD/target/playtest-linux" python3 packaging/package.py linux
python3 packaging/package.py windows
python3 packaging/package.py source
(cd dist && sha256sum --quiet -c SHA256SUMS)
```

The packager runs these locked builds. For development either binary can
also be built alone, without packaging.

```sh
cargo build -q --release --locked --bin coloniae
cargo build -q --release --locked --bin coloniae --target x86_64-pc-windows-gnu
```

Leave custom Rust flags unset. Check local Cargo config for CPU overrides.
Use the default feature set and Gold presentation. No `target-cpu=native`,
forest experiment or bundled visual pack. The version comes from Cargo.
Archive order, metadata and timestamps are normalized. Different toolchains,
paths, linkers and build hosts can still produce different binaries.

Windows packaging accepts `--sdl /path/to/SDL2-2.32.10-win32-x64.zip` on
the `windows` and `all` commands. Otherwise it downloads the same
[SDL2 x64 release](https://github.com/libsdl-org/SDL/releases/tag/release-2.32.10).
The expected SHA-256 of the entire ZIP is
`6cf9706eefd0a4a06dc764007934d428afaf029fabdd408a9e646048c91e18fb`.
Only SDL2.dll and README-SDL.txt are extracted. Never use a DLL from a
game installation. Rust's std library copyright file comes from rust-docs.

## Native Windows build

Use a Windows x64 development machine with Visual Studio Build Tools
including the C++ desktop workload and Windows SDK, rustup and Python
3.11+. Open an x64 Developer PowerShell in the checkout. The release
script sets the MSVC static C runtime flag for this target only.

```powershell
rustup toolchain install 1.100.1-x86_64-pc-windows-msvc --profile default --component rust-docs
$env:RUSTUP_TOOLCHAIN = '1.100.1-x86_64-pc-windows-msvc'
$env:CARGO_BUILD_JOBS = '2'
py -3 packaging/package.py windows
Get-FileHash dist\*.zip -Algorithm SHA256
Expand-Archive (Get-Item dist\*.zip).FullName "$env:TEMP\coloniae-review"
$exe = (Get-ChildItem "$env:TEMP\coloniae-review" -Recurse -Filter coloniae.exe).FullName
dumpbin /dependents $exe
& $exe --version | Out-String
```

Inspect the imports of SDL2.dll as well. If packaging on multiple machines,
bring the three reviewed archives together in an empty directory and compute
a fresh manifest over those exact bytes. CI produces a checksum file per job.
The [manual workflow](../.github/workflows/playtest.yml) uses native Ubuntu
and Windows runners, stable Rust, read-only repository permissions and
temporary workflow artifacts. It has no release or push step. Check its
compiler, runtime imports and Linux glibc floor before substituting a CI build.
A worker running `--version` cannot validate gameplay.

## Runtime audit

- **Linux** needs the standard x86_64 GNU loader, libc, libm and libgcc_s,
  with X11 and Xcursor loaded at runtime. Use Debian packages `libc6`,
  `libgcc-s1`, `libx11-6` and `libxcursor1`. The local build references
  GLIBC_2.35. XWayland supplies X11 on a Wayland desktop. Optional EGL/GL,
  MIT-SHM, SDL2 (`libsdl2-2.0-0`) and FluidSynth (`libfluidsynth3`) depend
  on the host. The optional desktop entry expects `coloniae` on PATH.
- **Windows** uses minifb's Win32 client, CPU presentation, the installed
  Windows runtime and system DLLs. No X11, EGL, POSIX emulator or development
  kit is needed to play. The packaged SDL2 is loaded by absolute path beside
  the executable. Optional FluidSynth and SoundFonts are separate.
- **Paths** use `--data`, then `S2_DATA`. Windows next checks the remembered
  path, GOG registry game 1207658786 in both views and user/machine hives,
  then common GOG, Galaxy and Games directories. The desktop menu can open a
  bilingual folder picker. Diagnostic modes report errors directly. The
  picker checks the edition and menu resources before saving installation.txt.
  A console or redirected standard streams receive diagnostics. Otherwise
  look in `%LOCALAPPDATA%\coloniae\coloniae.log` after desktop startup.
  Keep Gold outside the writable profile. See [player paths](../README.md#save-and-load).
- **Optional packs** are local and trusted. For a pack you have permission to
  use, place `visuals/cozy` beside the executable and pass
  `--visual-profile cozy`. Alternatively add `--visual-pack DIR` pointing
  at the Cozy directory. Launch from a different working directory to test
  lookup. [Host differences](DEVIATIONS.md#playtest-1-host-support) include
  Windows reparse point checks and save durability.

## Targeted checks

Respect the repository's test limits. No full suites. Use the same
disposable Gold copy on both platforms. Keep personal profiles untouched.
Here is a Linux setup for a fresh test directory. Set GOLD_COPY to the
absolute path of the copy before running it.

```sh
export S2_DATA="${GOLD_COPY:?provide a disposable Gold copy}"
work=$(mktemp -d)
export XDG_CONFIG_HOME="$work/config" XDG_STATE_HOME="$work/state"
export XDG_DATA_HOME="$work/data" S2_PLAYTEST_DIR="$work/exchange"
mkdir -p "$S2_PLAYTEST_DIR" "$work/home"
cargo fmt -q --all --check
cargo clippy -q --all-targets --locked -- -D warnings
cargo check -q --all-targets --locked --target x86_64-pc-windows-gnu
cargo test -q --locked --bin coloniae playtest_map_names_are_portable_across_native_separators -- \
  preferences_round_trip_and_bad_files_are_preserved \
  alt_enter_is_a_single_host_event_and_does_not_confirm_dialogs
cargo test -q --locked --test installation installed_maps_and_terrain_pages -- --ignored
cargo test -q --locked --test playtest portable_playtest_checkpoint -- --ignored --nocapture
tar xzf dist/*linux*.tar.gz -C "$work"
(cd "$work" && HOME="$work/home" S2_TIMING=1 S2_PRESENT=cpu \
  ./coloniae-*-linux-x86_64/coloniae --windowed --resolution 1920x1080)
```

Repeat the menu launch with `S2_PRESENT=gl`. Record the actual backend
from stderr. Start Free Play, Roman and World I using the menus, return via
Alt+Q and start another game. Watch for a persistent loading image before
changing focus or fullscreen. Keep any captures private.

For the checkpoint comparison, copy the exchange directory including
`Grüße aus Rom.s2rs` to the second development machine, set S2_DATA
and S2_PLAYTEST_DIR there and run the same named test. It checks every
byte at tick 48, compares a direct run with resumed play for 128 ticks
and prints a tick-176 archive CRC32 for comparison. No exchange files
belong in a release. Also transfer real saves both ways with identical
editions and book files. Keep the matching map, config and progress distinct.

## Manual acceptance still required

1. On clean, standard-user Windows 10 and 11 systems extract the ZIP in
   Explorer. Double-click without development tools. Check first launch,
   cancellation, wrong and incomplete folders, both supported editions,
   real GOG discovery, non-ASCII names, remembered selection, error messages,
   diagnostic log and no console. Check permissions and SmartScreen.
2. Launch ordinary Free Play with opponents, Roman I, World I and an
   external book. Save, overwrite, recover a backup, load, restart,
   Continue and complete a mission. Verify progress after a restart.
   Include the transferred Linux saves.
3. Exercise zoom, cursor warping, dragging beyond the client, focus loss
   while holding a key or button, resizing, maximize, minimize, restore,
   Alt+Enter, multiple monitors and 100%, 125% and 150% scaling. Try
   640×480, 800×600, 1024×768, 854×480, 960×540, 1280×720 and 1920×1080.
4. Listen with real devices, mute, disconnect the output, test without
   SDL2 and compare equivalent saves. Check physical desktops with GL and XWayland,
   the reported windowed loading stall and sustained speed on the X270.
   Keep the [public feedback guide](../packaging/PLAYTEST.txt) nearby.

## Distribution review

The engine and presentation crate use GPL-3.0-only. The source archive
contains both crates, locales, embedded Academy inputs, lockfile, examples,
tests, packaging, notices and selected documentation. Under section 6(d)
of [LICENSE](../LICENSE), offer the matching source archive beside both
binaries at no charge. Keep access available while distributing the builds.
Use the named release source archive for this purpose. GitHub's automatic
repository snapshots have a different file list and can contain optional art.

Each package carries `SOURCES.txt` with the release source address and
direct download URLs and SHA-256 digests for every registry package in
Cargo.lock and the SDL2 source release. Cargo uses the registry or a
populated cache. Run `cargo fetch -q --locked` in the extracted source tree
to fetch the exact dependencies. Monitor the upstream links and provide
an accessible mirror if a source becomes unavailable.

- The [Academy notice](../packaging/notices/Academy.txt) records the
  project-generated artwork and inclusion authorization. The three
  editable PNGs in `src/assets` are the inputs used by the build. No
  HTML, external artwork service or original game palette is needed to compile.
- The Cozy pack is excluded, including its Nunito, Lora and Eczar files
  and their OFL notices. Its wider artwork provenance still needs review
  before separate distribution. There are no Gold files, decompiled sources,
  fan books, maps, music, SoundFonts, screenshots or saved games in the
  package inputs. Players supply their own licensed data.
- Each binary package includes `THIRD-PARTY.txt` and the target's
  license texts. The review found MIT, Apache-2.0, ISC and zlib terms
  or a choice including one of them. Preserve the additional Unicode
  terms for unicode-ident, the nested fontdue notices, winapi-rs developer
  attribution for GNU import libraries, and the Rust standard library
  notices. The index identifies the compiler and library source revision.
- The Windows ZIP includes unmodified SDL2 2.32.10 with its
  [zlib notice](https://www.libsdl.org/license.php) and upstream README.
  The GNU build uses [MinGW-w64](https://www.mingw-w64.org/support/)
  runtime components. Keep the matching Debian copyright file and
  `licenses/rust/licenses/GCC-exception-3.1.txt` alongside the GPL text.
  No compiler DLL, OS DLL, FluidSynth or SoundFont is bundled. Recheck
  imports and notices if the target, compiler or DLL changes.
