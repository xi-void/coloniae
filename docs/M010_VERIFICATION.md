# M010 verification · 2026-12-24

The release enters the German title and main menu with no arguments.
The [startup source map](M010_STARTUP.md) separates capture evidence,
reconstructed behavior and native decisions. See [starting a game](../README.md#starting-a-game)
for player controls and [D48–D50](DEVIATIONS.md) for deliberate differences.

The [Roman selection follow-up](M010_ROMAN_VERIFICATION.md) supersedes
the chapter II discrepancy and gives the current executable checksum and
test totals. The original measurements below describe the earlier build.

## Release and checks

Debian 13.8 x86_64, Intel Core i5-6300U, Rust and Cargo 1.100.1.
The native X11 checks used isolated Xvfb displays, xdotool, temporary
XDG profiles and the installed German Gold V1.51 data. No DOS process
is required for the native executable.

| Check | Result |
|---|---|
| `cargo fmt --check` | Passed |
| `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo test --locked` | 136 passed, 44 opt-in tests skipped |
| `cargo test --release --locked -- --include-ignored --nocapture` | 180 passed, including 133 library, 26 binary, 20 installation and one routing integration test |
| `cargo test --release --all-targets --locked -- --include-ignored --nocapture` | 180 passed, example harnesses also built |
| `cargo build --release` | Passed, native x86-64 ELF at `target/release/settlers2-rs` |
| Release SHA-256 | `aedadb6b2e5f3b76f69602d194ad70c1ff5e58fce40998ec463bc8dc1660bbd7` |

## Interactive exit check

1. Started with no arguments and no `S2_DATA` override. Advanced the
   title, tried resume with no valid save, attempted a deliberately
   damaged second slot and cancelled. The slot stayed byte-identical.
2. Chose **Freies Spiel**, the scenario, **Neue** map 2, **Ok** and
   **Spiel starten**. KARTE02 opened at 1024 × 768 with tick zero.
   Paused, saved at tick 15, returned to main, then opened it through
   **Spiel laden** and **Letztes Spiel fortsetzen** in succession.
   Both restored tick 15. Escape returned to the menu each time.
3. Entered Roman I through chapter selection, dismissed the diary,
   returned to main, chose 800 × 600, started World I on EUROPE and
   returned to **Programm verlassen**. Both campaigns began at tick zero.
4. With a temporary profile unlocking two chapters, selecting the locked
   third row stayed on the chapter screen. Started Roman II on MISS201,
   saved at tick 6, opened World II on AFRICA, returned to load and
   selected the save by keyboard. Roman II resumed at tick 6.
5. The old-map picker let us select AKARTE08. Launch rejected the known
   shifted layers. In the same process, selected KARTE01 and saved by
   mouse in a 640 × 480 game window. The old file remained untouched.
6. Checked `--viewer`, an explicit map, `--inspect`, `--play`, both direct
   campaign modes and incompatible mode rejection. Repeated the M009
   native road checks, including zero-step cancellation, a completed
   connection, recruitment and cancelling a four-step campaign draft.

The headless menu test compares full starting checkpoints and subsequent
steps with the matching direct session setup for KARTE01, Roman I and
World I. It checks ticks 0, 1 and 64 and restores native snapshots. Low
and high stock survive a load against a fresh normal-stock baseline.
Additional tests cover bounded PBM input, sorted headers, disabled clicks,
drag-off, back navigation, every World region, launch failure, modal
dismissal, victory pages, stock selection, loading art and banner bounds.
Victory presentation was exercised with explicit host outcomes. A complete
campaign playthrough and DOS victory capture remain outstanding.

## DOS comparison

The two runs used 640 × 480. Compare decoded RGB values before rescaling,
with the native hand at (0, 0). DOS pointer positions differed on several
pages. Comparisons exclude only the described regions. The installed
`installed_menu_matches_dos_regions` test checks independent RGB digests
from DOS. No original screenshots or pixel data are stored here.

| Screen | Observation |
|---|---|
| Title | All 307,200 pixels matched, including the hand |
| Main | 2,771 pixels differed, all inside the two deliberately disabled Intro and Credits buttons |
| Roman and World | Zero differences outside the two cursor positions on each screen |
| Chapter selection | Zero differences outside the cursor positions and chapter II row. The first build incorrectly disabled II on a fresh native profile. Corrected in the follow-up |
| Map picker | All 59,214 pixels in the 213 × 278 dialog matched. Outside it only the hand positions differed |
| Free play | First player and controls use the installed artwork. Opponents, disabled rules and DOS memory figures account for visible differences |
| Options and resolution | Different selected size and host information. No DOS memory estimate |
| Load window | The native profile held different entries. The old DOS slots were never imported |

Physical display scaling, precise fade and loading timing, all held and
drag states, and full SWD coverage remain unverified. The host scales the
game surface at smaller resolutions. Free play remains one settlement.
The [open playtest reports](KNOWN_ISSUES.md) are unchanged.

## Headless checks

Run the [README verification commands](../README.md#verify) with
`S2_DATA` pointing at the German installation. The baseline, routing,
replay, viewport, delivery, timber, economy and campaign examples completed.
All 19 campaign starts ran for 160 ticks. The extended Roman II run
(`S2_SESSION=2 S2_SESSION_TICKS=100000`) reached 100,000 ticks with
27 ready sites, 50 workers and zero rejected sites. Median and p95 step
times were 6.45 and 23.71 microseconds. The economy example reported
2.08 and 7.79 microseconds. These are observations under shared host load,
without a performance threshold.

The clustered cancellation test and the extended linked-mill soak both
passed. At seed 1234 over 100,000 ticks the latter observed 1,213 peak
workers, 1,104 staffed roads, 1,160 deliveries, 418 stored flour, 20
snapshots and zero wares stalled at the 2,400-tick threshold. Median,
p95 and p99 tick times were 0.397, 1.442 and 2.861 ms. Route samples
measured 0.669, 1.068 and 1.247 ms. Peak resident memory was 12,660 KiB.

A separate output-copy check initially closed the inspection stream early
with `head`, triggering a broken pipe in the existing CLI print path.
With full output redirected, both executables completed `--inspect 33 38`
and their reports matched byte for byte.

## Provenance and boundaries

Reviewed the unstaged file list and source changes. The 108 project
files outside Git and build outputs were ordinary text. No embedded assets,
credentials, private saves, capture files, source copies or generated
archives were found. Exact-file and normalized four-line source checks
covered the local reconstruction, s25client, libsiedler2 and installation.
The long numeric lists flagged for review were existing icon and text
identifiers. The checks cannot establish license clearance. Publication
remains disabled. The preceding roadmap and convention edits stay in
the working tree. No Git integration or M011 work was performed.
