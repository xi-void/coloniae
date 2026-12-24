# M012 · Warehouse dispatch and interface audit

The two specialist buttons belong to the selected flag. A player can
request a scout or geologist while a carrier is leaving HQ. The order and
the worker's physical departure are separate events.

## What changed

| Evidence | Availability and response |
|---|---|
| German Gold reconstruction, high confidence | `game/actwin.cpp` lines 383–410 and 650–656 test own land, an existing flag and `NoReadyStore`. In `game/sites.cpp` lines 842–854 a store under construction qualifies, a finished one does not. `ACTIVITYWIN::Command` lines 1105–1116 and 1150–1152 submit a figure request at the flag and close the window. |
| DOS observation | The [Roman I session](M012_VERIFICATION.md#direct-comparison-and-input) showed road construction at HQ and both specialists at an ordinary connected flag. The precise conditions above come from the handlers. The session alone does not establish a rule for every congestion level. |
| RttR, secondary | At the [reviewed revision](RTTR_COMPARISON.md#scope-and-provenance), `libs/s25main/ingameWindows/iwAction.cpp` lines 232–271 and 695–706 offer both orders on ordinary and water flags, omit them at HQ and storehouses, and close on accepted `CallSpecialist`. RttR uses its own icon indexes and translated labels. |
| Earlier M012 | `Menu::activity` called a hiring check while creating the buttons. A busy exit produced a disabled action carrying “Lagerausgang besetzt”. A disconnected flag or missing equipment could replace the tip too. These reasons came from the Rust implementation. |
| Corrected M012 | `Logistics::can_expedition` checks structural eligibility. `Menu::activity` creates the two ordinary Gold controls at qualifying flags. `Interface::input` returns the matching order once on release. The simulation resolves the request, including any wait for a busy exit. The menu cannot consume a worker, a tool or a ware slot. |

Gold's `ORDERS::NewFigure` in `game/orders.cpp` lines 112–140 records the
job, flag, owner, request state and target kind. `ORDERS::DoFigure` lines
472–554 searches for a source later. If no source is found and no harbor
wait applies, a flag specialist request can lapse. A visible button never
guarantees a recruit. The native equivalents are `expedition` and
`dispatch_field_orders` in `src/logistics/campaign/field.rs`.

## Why the message appeared in capitals

The earlier `paint/windows.rs` passed an internal reason to `Desk::label`
with the small-font option forced. That selects `InterfaceArt::numbers`,
the original `font09`. Comparing the glyph records directly in the German
`DATA/RESOURCE.IDX` and `.DAT` showed that **all 26 ASCII upper/lower
letter pairs share identical images in font09**. All 26 pairs differ in
both `font11` and `font14`. No case conversion or RttR font was involved.
The corrected button type cannot carry an error string.

* `game/fontset.cpp` line 14, `game/font.cpp` lines 115–138 and 286–294,
  and `game/textout.cpp` lines 38–58 and 166–194 establish the font order,
  byte lookup, advance and zero default extra spacing. Each installed font
  has 115 populated glyphs. The measured normal font height is 11 pixels.
  In that font the advances for space, E, e, ü, ä and ö are 4, 9, 8, 8, 8
  and 7 pixels. The three umlauts use DOS bytes 81, 84 and 94 in hex.
* `game/controls.cpp` lines 985–1011 and 1446–1454 select the normal
  font and color 1 for a grey text panel. The font only switches to 09
  on overflow when fitting is allowed. The glyph renderer remaps the
  three foreground shades to the selected ramp and retains the other
  pixels from the asset. This path adds no offset shadow pass.
* In the 202 × 138 flag window, `ACTIVITYWIN::Fit` places the 180 × 14
  tip line at (11,107). `ONGAME.GER` entries 254 and 255 are **Gelehrten
  rufen** and **Erkunder aussenden**. At 107 and 141 pixels they both
  fit. Integer centering with Gold's one-pixel vertical adjustment places
  the two text origins at (47,109) and (30,109), relative to the window.
  The buttons use `io002` and `io078`.

## Control and window checks

* **Input and feedback.** `game/actwin.cpp` lines 675–700 and 890–957
  select the first eligible action once and restore the old pointer on
  close. `game/controls.cpp` lines 179–258 and 288–313 and
  `game/desktop.cpp` lines 1107–1148 use the registered tip on entry,
  clear it on exit or a captured release and suppress a disabled click.
  Native controls shade disabled icons and keep the installed tip.
  `game/sfx.cpp` lines 228–241 and `include/sound.hpp` line 20 identify
  the ordinary left-press click, cue 61. No specialist-specific rejection
  sound or alternative cursor was found in these handlers.
* **HQ, warehouse and harbor.** `game/bldwin.cpp` lines 350–402, 663–700,
  715–746 and 911–970 define the inventory rows, local admission controls
  and reserve view. Counts use font11 and ramps 1 and 136. The store tip
  uses a fixed normal font even on overflow. Reserve buttons now use
  rank names starting at `NAMES.GER` entry 142. Held/wanted counts use
  font11 aligned to the right at x=109. The three storage controls are
  disabled on the reserve page. The harbor uses entry 535 instead of the
  invented free-ship message. Gold disables an ordered expedition
  (`bldwin.cpp` lines 647–652 and 1051). The native naval model still
  requires a free ship before starting. This remains a separate limitation.
* **Buildings and demolition.** `BLDPIC::Draw`, `BLDWIN::Setup` and
  `DESTROYWIN::Setup` use the installed house name, construction caption
  505, unoccupied caption 544 and icon controls. HQ has no demolition
  button. The [construction window correction](M012_CONSTRUCTION_WINDOWS.md)
  removed the hover overlay and restored closure at completion. Restrictions protecting active
  assignments remain subject to the [recovery audit](M012_RECOVERY.md).
* **Military and transport.** `game/priowin.cpp` lines 189–198 and
  319–348 use seven pairs of buttons and bars without numbers.
  `game/actwin.cpp` lines 518–607, 752–767 and 966–982 use message
  265 when there are no attackers, otherwise a large-font strength
  fraction. The corrected direct page heights are 128 and 178 pixels.
  The attack count now shares the installed font14 with startup.
  Gold also broadcasts tips between registered windows. Native coverage
  of overlapping windows and transport group tips remains incomplete.
* **Status.** The flag menu never prints logistics errors. The host
  title, terminal, native save diagnostics and optional debug overlay
  remain separate presentation surfaces. A fully matched DOS capture
  of every disabled, pressed and overlapping state is outstanding.

## Reproducible checks

With `S2_DATA` set to the external installation, run

```sh
cargo test --locked --lib render::interface:: -- --include-ignored --nocapture
cargo test --locked --test installation gold_dos_window_crops_match_native_rgb -- --ignored
```

The scoped run passed all 23 interface tests and the separate DOS window
crop regression. `busy_entrance_keeps_gold_specialist_tips_and_one_order_per_release`
opens a flag two steps east of HQ's entrance during a carrier departure.
It freezes the simulation while sampling the mouse, checks pointer focus,
dragging off a button, repeated presses and releases, menu closure, cursor
restoration and an unchanged checkpoint. Submitting both resulting
commands on one running tick then leads to two distinct professions
physically leaving HQ. Host pause policy remains separate.

The indexed tip crop at the first open door produced CRC32 `515198ca` for
both buttons before correction. It now produces `8841ab96` and `a4a2dbfc`
respectively. These are native regressions, independent of the existing
DOS RGB crop comparisons. The ordered mouse replay still matches 14
commands through tick 18,078. Additional assertions cover disconnected
flags, unfinished and completed depots, rank tips and disabled controls.
