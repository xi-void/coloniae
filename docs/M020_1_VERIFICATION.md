# M020.1 · Native campaign verification

The [campaign guide](NATIVE_CAMPAIGNS.md) describes the external files,
player controls, authoring examples and format limits. This milestone
brings forward only declarative campaigns. The regular Gold campaigns,
legacy RTX replacements and other milestones keep their original scope.

## Inputs and boundaries

- German Gold V1.51, read in place. See [handler evidence](ARCHAEOLOGY.md#m0201--native-campaigns-and-gold-boundaries).
- Supplied `tyrannus.toml` v1 and the adjacent 160 × 160 SWD from
  [Die Schuhe 1.1](RTTR_COMPARISON.md#m0201--die-schuhe). Compared both
  files byte for byte with their user-installed copies during initial
  integration. The later menu revision added nine placeholder declarations
  to both external manifests. Neither asset belongs in this repository.
  Only the tests select this book by name.
- Independent [TOML adapter](../src/assets/native.rs),
  [event scheduler](../src/logistics/campaign/native.rs) and
  [optional v22 wrapper](NATIVE_SAVES.md#native-campaigns-v22). The
  implementation uses the existing Rust dependencies and the ordinary
  8 Hz simulation. No general mod loader or terrain mutation is enabled.

## Targeted checks

With `S2_DATA` set to the German installation and a disposable XDG
profile containing the installed book, run from the project root.

```sh
cargo fmt -q --check
cargo clippy -q --locked --lib --bin coloniae --example validate_campaign -- -D warnings
cargo test -q --locked --lib --bin coloniae native_campaign_ -- --include-ignored \
  bounded_script_accepts_comments_but_rejects_bad_ids_and_broken_edges \
  all_roman_gate_graphs_fire_once_and_activate_their_map_object \
  world_checks_require_human_survival_and_follow_local_successor_masks \
  installed_menu_and_direct_launch_have_identical_first_tick_and_continuation \
  installed_menu_pages_unlocks_selection_modal_errors_and_return --test-threads=1
cargo run -q --locked --example validate_campaign -- "$XDG_DATA_HOME/coloniae/campaigns/tyrannus"
cargo build -q --locked --release --bin coloniae
```

Debug and test runs used `CARGO_PROFILE_DEV_DEBUG=0`,
`CARGO_PROFILE_TEST_DEBUG=0` and `CARGO_INCREMENTAL=0`.
Formatting and targeted Clippy passed. All nine selected library cases
and three executable cases passed. No full test suite was run.

- The original installed-menu case passed before the launcher change.
  Rechecked the Roman event graphs, World victory masks, RTX bounds,
  menu return and direct-start equivalence with the new paths present.
- The [author checks](../src/assets/native.rs) cover bad trigger fields,
  unknown wares, out-of-bounds coordinates, zero grants, duplicate IDs,
  absent victory, invalid players, paths, versions and ordered selection.
  The validator accepted the six-player SWD and the two-player guide
  example with a disposable copy of `KARTE01.WLD` (112 × 128).
  It rejected a symlinked map, reported the event with an unknown ware,
  and identified an out-of-range tile with its map dimensions.
- The [Die Schuhe case](../src/logistics/campaign/native/tests.rs)
  checked national groups and alliances, sight without ownership,
  claims before a sawmill, all thirteen entries, five complete grants,
  receipts and victory. The test injects ownership, completion, contact
  and loss facts. It does not claim a military playthrough.
- The synthetic cases exercised harbor completion after loss, objective
  blockers, defeat precedence, side-event arrival order, skipped
  objectives, a two-page entry, deferred delivery and a malformed queue.
  Resumed with outstanding debt and at ticks 1, 2, 20, 47, 51 and 70.
  Compared ordered command results, canonical save bytes and typed
  checkpoints through tick 90. The installed menu case continued 100 ticks
  from a fresh replacement at tick 48 with the English UI selected.
- Separate profile checks cover repeat victory, per-book isolation and
  refusal to write completion records under the original installation.

## Initial native player workflow (before menu consolidation)

The initial X11 check used the release executable with
`--windowed --resolution 640x480 --silent` in a disposable profile.
The former additional campaigns button opened the flat mission list.
Verified the German diary at tick zero and continued to the Roman HQ. F2 saved a slot at tick 36 and F1 restored that tick
without reopening the first entry. The first menu capture showed the
campaign row touching the logo. That version moved its first row to y=126.
Rechecked the final release with three rows across two independent books.
The first row cleared the logo. A disposable two-chapter WLD book used
explicit HQ positions and an elapsed-tick objective. The second row
was disabled until victory. The post office displayed a four-board
receipt and a victory notice was queued. Only the first mission's
completion marker appeared. The second chapter was still selectable
after restarting. Selected Die Schuhe again, saved at tick 8, restarted
and used **Letztes Spiel fortsetzen** to recover that tick and the
ordinary HQ view. Appending a comment to the disposable TOML then
produced `campaign mission mismatch` on load. The release build passed.
All captures and test slots stayed outside the tree.

## Unified campaign browser and progression

The Gold launcher now opens **Kampagnen** → **Die Rüstung des Tyrannus**
→ **I - Die Schuhe**. The first two campaign rows lead to the original
Roman setup and World atlas. Back and Escape return to the same campaign
list. The opt-in Cozy launcher retains its own built-in chapter view.

Use the same disposable profile, both installed languages and a fresh
private capture directory under the system temporary directory. The menu
tests write indexed desktop captures as RGB PPM files when requested.

```sh
export S2_UI_FRAMES="$(mktemp -d)"
cargo test -q --locked --lib --bin coloniae native_campaign_progression_ -- \
  --include-ignored native_campaign_completion_is_idempotent_and_isolated \
  installed_menu_campaign_progression_ \
  installed_menu_campaign_scrolling_and_roman_button_states \
  roman_victories_persist_separately_and_preserve_legacy_unlocks \
  native_progress_is_bounded_and_never_uses_installation --test-threads=1
```

Six progression checks passed. The two menu checks cover the ten
numbered Tyrannus rows in German and English, ignored clicks on II–X,
keyboard selection, scroll boundaries and return paths. With identical
captions and unlocks, the ten custom rows matched the Roman rows pixel
for pixel at rest, on hover, while pressed and over a disabled row.
The four host checks cover separate completion and access, repeated wins,
newly shipped content, gaps, reordering, campaign isolation and the
original Roman and World progress files. The update test uses disposable
declarations and victory markers. It does not simulate a conquest.

The earlier menu pass used the following focused selection with a
separate capture directory.

```sh
export S2_UI_FRAMES="$(mktemp -d)"
cargo test -q --locked --lib installed_menu_campaign_ -- --include-ignored \
  campaign_menu_numerals installed_menu_matches_dos_regions \
  installed_menu_pages_unlocks_selection_modal_errors_and_return \
  installed_menu_roman_keyboard_respects_selection_and_locked_gaps \
  menus_and_picking_follow_the_same_order cozy_launcher_actions_and_uninterrupted_scene \
  --test-threads=1
```

Eight checks passed before adding the placeholder declarations. The
original DOS region checks for Roman setup, all ten Roman chapters and
the World map still matched. The changed main menu uses a pre-change
native reference for the 640 × 140 logo and background strip. Comparing
the German Roman setup and chapter screenshots before and after menu
consolidation found differences only within the moving hand cursor.
The new lists share the chapter rectangle at (170,125), the 25-pixel
row spacing, dark green texture and disabled palette. All captures stay
outside the source tree.

The final X11 screenshots used the executable from
`cargo build -q --locked --release --bin coloniae` with
`--windowed --resolution 640x480 --silent`. A fresh profile showed
all ten Tyrannus rows. Repeated Down kept focus on I. Escape returned
to the browser, then both original pickers opened normally. A second
disposable profile contained a four-mission example and only the
first victory marker. The launcher wrote the second unlock, displayed
I and II as selectable and kept III and IV dimmed. No user victory
markers or save slots were altered.

## Open checks

A natural five-opponent conquest and five harbor completions on the SWD,
long-running balance, interactive Cozy and audio comparisons, and
independent walkthroughs of the original campaigns remain open. No DOS
comparison exists for the added native campaign interface. The old
[known issues](KNOWN_ISSUES.md) still apply.
