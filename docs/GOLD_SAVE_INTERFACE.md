# German Gold save and load windows · 2026-12-24

This follow-up to the [native saves milestone](NATIVE_SAVES_VERIFICATION.md)
changes the desktop, presentation and autosave scheduling. The [v1 codec
and recovery contract](NATIVE_SAVES.md) still govern every snapshot.
See the [player guide](../README.md#save-and-load) for controls and paths.

**Releasing over the same row saves or loads immediately.** The number
beside a description is the running write number. The ten manual slots
share that counter with a separate autosave, visible only in Load. New
games start with *Aus*. Choosing an interval takes effect even if the
window is subsequently closed with *Abbruch!*.

## Evidence and implementation

The references below are relative to the reconstructed Blue Byte source
tree. Where they agree with German Gold 1.51 on this installation, confidence
is high. The executable tested had SHA-256
`9af818e837b1b34db72fe2e055e54f111a5258465d347915835488ad73051392`.

| Evidence | Finding and native mapping |
| --- | --- |
| `game/gamemenu.cpp:862–916,955–1015`, `game/desktop.cpp:1096–1100` | `SAVEWIN::Open` centers a normal frame. Save is 250 × 340, Load 250 × 320. In `src/render/interface/files.rs` each row is 218 × 20 at (16, 22 + 22i). Save has ten buttons. Load has eleven positions, with bare, inactive text for unused slots. |
| `include/gametext.hpp`, installed `DATA/TXT/ONGAME.GER` | Use IDs 194/195 for the titles, 316 for an empty row and 217 for *Abbruch!* at (20, 255) or (20, 275), 210 × 20. The caption at (25, 280) and five 40 × 20 choices from (25, 300) use 555–560. |
| `game/frame.cpp:42–140,176–235`, `game/controls.cpp:155–267,430–455,504–526,1062–1085,1448,2357–2477` | Tile the normal frame and `patter01`. Use the grey bevel, `rahm_00`, `back_01` at rest and `back_00` on hover. Apply the highlight lookup four times inside the two-pixel inset of the active interval before drawing text. Use integer centering, the normal font, vertical offset +1 and palettes 1 and 3. See `src/render/interface/paint.rs`. |
| `game/desk.cpp:466–477,535–620`, `game/controls.cpp:749–780`, `game/desktop.cpp:633–640,1403–1418` | F2 and F1 open mutually exclusive windows while running. Keep the pointer in place. Use the resting and pressed hands and center the 32 × 32 wait hand for manual I/O. Escape, Alt+W and right press inside close the window. The top corners close or roll up the frame. |
| `game/gamemenu.cpp:1094–1104`, `game/gamefile.cpp:708–725`, `game/controls.cpp:3627–3636` | `SAVEDIR::Add` increments the global count. Use the WLD title bytes and elapsed hours and two-digit minutes. Whole minutes are `(tick >> 3) / 60`. `Map::read_title` keeps the 20-byte field's Gold character codes. `src/files.rs` falls back to the file stem if the title is unavailable. |
| `include/gamemenu.hpp:8–26`, `game/setupmenu.cpp:670–672,701–703,730–732` | The DOS file numbers are 900–910. The last, zero-based index 10, is reserved for automatic writes. There is no rotation through manual entries. |

### Clock and replacement rules

`game/gamemenu.cpp:997–1015,1125–1136` selects an interval and advances
`AutoTick`. The four little-endian values at file offset `0x1ccca0` in
this executable match 7,200, 14,400, 28,800 and 57,600 ticks. At 8 Hz
these are 15, 30, 60 and 120 **simulated minutes**. At a sustained 16×,
15 minutes take 56.25 seconds of unpaused host time. The interval follows
completed simulation work even when the host falls behind.

`game/gamefile.cpp:234–249,379–385,459,670–691` and
`game/trans.cpp:1104–1107,1178–1180` establish the pause gate, per-step
call, saved setting and counter resets. Selecting even the current button,
saving or loading starts a full interval. Closing the window alone does
not reset the counter. This timing is established by code and executable
data. The DOS run did not time the four full periods.

The native host runs the check after every completed logical step. A due
save goes through the same encode, decode, resume preflight and atomic
writer as manual saves. It leaves the player in control, without opening
a window, moving the cursor, ending a road draft or spending an RNG draw.
The load list refreshes if it is open. An automatic write error is reported
and retried at the next interval. Existing manual saves never serve as
fallback targets.

## Direct observations and visual checks

The supplied enlarged JPEG guided inspection. For exact measurements
DOSBox 0.74-3 ran a private disposable copy of the German installation
in Xvfb with software surface output, no scaler, no aspect stretch and
55,000 fixed cycles. The original installation stayed read-only. Save
directory changes were confined to the copy.

- Opening F2 during play left the game running. F2 did not open when
  already paused. The pointer stayed at its previous position.
- Holding a row showed the depressed state. Releasing elsewhere cancelled
  the action. Releasing over the first occupied row wrote immediately.
  The directory count advanced from 9 to 10 and that entry changed from
  number 3 to 10 without a text field or a confirmation question.
- Right-click closed the window. Rolling it up retained a 32-pixel frame.
  The Down key scrolled the map. Enter alone did not choose a save.

A private comparison harness supplied the same three occupied descriptions
from the local DOS directory to the native renderer. This isolated drawing
from the two save formats. Actual native play builds labels from native
snapshots and map headers. No DOS directory parser or personal save text
is needed in the project.

| DOS capture and native window region | Unequal RGB pixels |
| --- | ---: |
| 1024 × 768 Save at (387, 214) | 0 / 85,000 |
| 1024 × 768 Load at (387, 224) | 0 / 80,000 |
| 640 × 480 Save at (195, 70), idle, hover on row four, held row four, 15 minutes selected | 0 / 85,000 in each of four checks |
| 640 × 480 Load at (195, 80) | 0 / 80,000 |

The 640 × 480 comparisons use the centered, unscaled portion of the
1024 × 768 native framebuffer. At 1024 × 768 both window origins match
directly. The comparison covers the entire windows, including pointer
pixels where present. It does not cover the surrounding terrain.
`tests/installation.rs` repeats the checks with MISS200, normal stock,
seed 1234, camera (33, 39) and palette step 3. Its fixed hashes omit
only the band at relative rows 22–87 containing the three private labels.
Separate tests cover description formatting and the installed map title.

A second comparison used screenshots from the actual release executable
with native files and no substituted descriptions. Excluding only whole
22-pixel bands where the two save lists differed, the 1024 × 768 DOS
and X11 captures matched on all 68,500 comparable pixels in a fresh Save
window, 58,000 in Load with a tenth-row save and 52,500 in Load with both
the tenth-row save and the autosave.

## Differences and limits

- **Keyboard and pause.** The native desktop reserves arrows, digits and
  Enter for explicit keyboard selection. Enter starts with no target. The
  DOS window passed arrows through to scrolling. Ctrl+S and Ctrl+O allow
  paused access. The native window captures other gameplay input and
  preserves pause and speed across loading. Gold clears pause in
  `LoadCntrl`. Press P to pause or resume with a file window open.
- **Recovery.** Gold registers a row before disk success is known. The
  native host advances the number on successful write and keeps one
  previous manual snapshot. It refuses to replace unreadable slots or
  an autosave missing a matching record. A missing companion can disable
  autosaving but cannot prevent restoration. The v1 format has no title
  field. A changed or unavailable map can therefore change the label.
  A legacy slot without metadata receives a provisional write number.
- **Timing.** Gold checks before the repopulation stage and stops a road
  draft on save. The native capture includes the whole tick and preserves
  the draft. The host writes synchronously. A slow disk can delay repaint
  while elapsed time accumulates. No logical steps are discarded. The
  wait cursor only appears for manual transactions. There is no automatic
  wait cursor or post-office message.
- **Coverage.** Title dragging, folded controls, wait-hand timing, unusually
  long descriptions, keyboard focus and native error messages have no
  full DOS pixel comparison. The X11 backend samples left-button state
  each redraw, so a press and release entirely between frames can be
  missed. [M014](M014_MARITIME_VERIFICATION.md) now prepares another
  validated world in play. A rejected transfer leaves the dialog on
  the original session. DOS saves and split-screen sessions are outside v1.

## Repeating verification

Use the original installation read-only. Point `XDG_STATE_HOME` at a
private scratch directory for the manual smoke test.

```sh
export S2_DATA=/home/anon/Games/siedler2
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release
cargo test --release --locked -- --include-ignored --nocapture
cargo test --release --all-targets --locked -- --include-ignored --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib linked_mills -- --ignored --nocapture
for example in timber delivery baseline replay routing viewport economy
do
    cargo run --release --locked --example "$example"
done
```

For the window check, launch `target/release/settlers2-rs --play`. Press
F2, choose 15 minutes, pause and click the tenth row. Check that empty
load rows do nothing, right-click dismisses and pause is unchanged.
Resume, change speed, overwrite the tenth row with **0** and **Enter**,
compare its recovery file to the first write and load it with F1. Exercise
roll-up, cancellation and Alt+W. Restart from the manual save with
`--load`, verify the interval, accelerate to 16×, pause and resume. Wait
for the automatic save, pause, then load row eleven with Ctrl+O. Compare
the restored tick to the saved tick plus 7,200 and the manual file to its
unchanged bytes.

## Verification results

Debian 13, x86-64, Intel Core i5-6300U. The native ELF executable is
`target/release/settlers2-rs`, 2,856,128 bytes, SHA-256
`0f13ff63bef31e99d3f3168d6e55b481dd64000f4f5e8647d43b5d11bc66459e`.
It requires the separately installed Gold data.

| Check | Result |
| --- | --- |
| Formatting, locked strict Clippy for all targets, release build | Passed |
| Default locked tests | 111 passed, 32 opt-in |
| Release tests with all opt-in checks enabled, repeated with all targets | 143 passed in each run, zero failures or skips. Includes 105 library, 18 executable, 19 installation and one routing test |
| Seven release examples | All completed |
| Native X11 smoke under Xvfb with temporary state directory | Passed. The tenth slot retained the previous bytes. After restart the autosave landed at tick 7,248 from tick 48. Loading row eleven restored tick 7,248, 16× and pause. The manual slot stayed byte-identical. |

The economy test runs two simulations in lockstep. After a manual save
at tick 481, the automatic snapshots at 7,681 and 14,881 both resumed
to the uninterrupted checkpoint. The next step and ordered results also
matched after loading. The test checks a missing companion, a valid
snapshot with a mismatched companion, corrupt files and failed replacement.
Unit tests exercise all four periods twice, off, reselection, focus,
release cancellation, rolling, dragging and right dismissal. The existing
25 playback and reload combinations still pass.

The 100,000-tick linked-mills run with seed 1234 passed 20 in-memory
snapshot round trips. It reached 1,213 workers, 1,104 staffed roads and
1,160 deliveries. No job met the 2,400-tick stall threshold at the end.
The last snapshot used 385,565 bytes and took 18.924 ms to capture,
encode, decode and resume. Median and 95th-percentile step costs were
0.673 and 3.002 ms, and route costs were 1.074 and 2.751 ms. The test
process reported 11,868 KiB peak resident memory. Elapsed test time was
115.86 seconds with other work running. These figures describe one run
and exclude disk I/O from the snapshot measurement.

The previous verification manifest agrees byte for byte for
`src/sim/replay/save.rs`, `Cargo.toml` and `Cargo.lock`. The source
and documentation scan covered 87 files outside build and version control
directories. It found no bundled game data, saves, screenshots, secret
patterns, whole-file reference matches or matching four-line source
excerpts. The two long ID lists in the interface reader refer to installed
icons and labels. These checks do not establish licensing clearance.

All 321 reference source checksums matched the earlier manifest. Of 364
installed files, only `DATA/RESOURCE.IDX` differed from the earlier
03:35 inventory. Its modification time was 11:32, before the 11:35
comparison setup. No installed file had a later change or modification
time than that setup. The original DOS saves matched the older manifest.
The disposable DOS working copy was removed. All local comparisons and
measurements used private fixtures outside the project.
