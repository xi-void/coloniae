# M014 · Manual ships and one-off freight

26 December 2026 · [Player guide](M013_TRADE_ROUTES.md#one-off-transport) ·
[Save v14](NATIVE_SAVES.md#manual-vessels-v14) ·
[Route manager](M014_MARITIME_VERIFICATION.md) ·
[Capacity and evidence](M013_TRADE_EVIDENCE.md)

**Later review.** This report preserves the initial manual build and
measurements. The [warehouse and harbor follow-up](M014_REPLENISHMENT.md)
covers the revised controls, freight fixes and release. The harbor is
now 167×442. Both shipping actions are on the individual vessel.

## Scope

The starting point is `5098a62488dd15cbcf59490353c6aab2da098480`.
The German game supplies the 40-place hold, stock and profession
pictures, ship register artwork and interaction conventions. Manual
custody, the compact ship window and the one-off workflow are authorized
extensions. The image comparison is against the native desktop. There
is no corresponding manual freight window to compare in DOS.

Tests read copies of Roman IV, **Auf hoher See**, from outside the
checkout. The three-service input at tick 316,234 has SHA-256
`7bb1addb4d5f56d4210ee1237ec992f0406293e2b410c0bcf55b59b40b3bc5c1`.
It has five ports and four ships, with two assigned to service 2.
No private slots, original resources or captures belong in the repository.

## Campaign exercise

The installed mouse test opens the third ship by clicking its position,
cycles away and back, leaves route 2 and changes the ship name.
It opens the source harbor at (8,36), renames it **Südhafen** and uses
the manager for the receiving names, including a reset. It calls the
ship with **Waren verschiffen**. The fixture starts without tools at
the quay. Ordinary headquarters export commands send axes and builders
over the existing roads. The test waits for physical arrival.

The ship carries 20 stones, two axes and two builders. Both inventory
pages contribute to one proposed manifest. Before committing, the
encoded save still equals the docked snapshot. **Ladung behalten**
leaves 24 units at (39,35) aboard. The player discharges ten stones,
one axe and one builder. Automatic discharge delivers the remaining
12 at (40,46). The ship returns empty to (8,36) and rejoins route 2.
All three plans remain unchanged and each still has an assignment
at every arrival. The comparison resumes from encoded bytes at each
departure and during longer voyages. It compares command outcomes
and full checkpoints at matching ticks, including inventory, worker
and freight identities, reservations, movement and simulation RNG.

At every supported resolution the mouse test opens the individual ship
window, selects 40 stones, clears the selection, fills the hold in the
draft, cancels and cancels a destination choice. It compares the final
checkpoint against the untouched docked state. The route workflow also
runs at each resolution. The compact window is 360×424. The 167×470
harbor fits the 480-pixel desktop.

## Focused simulation regressions

* The mixed fixture carries 12 boards, eight stones, five beer, six
  bread, three pickaxes, two geologists and two builders. A further
  three items fail atomically. Two ore fill the final places.
  The fixture splits deliveries, reassigns only after unloading and
  checks conservation. The queued initial call already selects v14.
* Other tests reject a duplicate entry, unreachable port, reserved ware,
  expedition material, protected builder and expedition ship. They
  interrupt a voyage, redirect, cancel, demolish a destination and test
  refused automatic and manual admission. The retained load remains
  available for a later order. Reloading the last import on a sea
  without services exercises history cleanup.
* The naming test demolishes a named harbor, rejects renaming the
  missing port and reinstates a completed harbor at its chart site.
  Resetting the name mid-voyage preserves the course. Reconstruction
  uses the completed-depot fixture and omits the construction interval.

## Reproduction

Use the [installation variables](../README.md#verify) and isolated
copies. The installed workflow expects the specific v13 campaign state
above in S2_DIRECT_SAVE. S2_ROUTE_FRAMES is an optional empty private
directory under the system temporary directory. The captures use
native BGRA pixels at each logical resolution. For the frame matrix
set both S2_DOCK_SAVE and S2_PAN_SAVE to the same v14 copy with a
manually controlled idle ship at a completed harbor.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
cargo test --release --locked -- --include-ignored --nocapture
S2_ROUTE_FRAMES="$(mktemp -d)" cargo test --release --locked --lib one_off_on_three -- --ignored --nocapture
S2_MARITIME_SOAK=1 cargo test --release --locked --lib trade::cycles -- --nocapture
for size in 854x480 800x600 1920x1080
do
  S2_BENCH_SIZE="$size" S2_CASES=campaign-pan,ship-pan,load-pan,course-pan S2_RATES=1,2,4,8,16 S2_FRAMES=180 \
    cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
done
```

## Release and native input

The release executable from `cargo build --release --locked` has SHA-256
`0d751fe242088c9a66784f830c84d6f003643ccda4ba7a73da0217d1dd3d58d8`.
Formatting, strict Clippy and the regular suite passed. The regular count
was 322 library, 30 application and one routing test.

The physical smoke check used the X270, Mesa Intel HD 520, XFCE X11 and
854×480 sharp fullscreen. It ran the release game with silent audio,
isolated state and configuration directories, and a disposable v14
snapshot of the vessel docked at tick 317,730. That copy came from the
first campaign run, before the second and third harbor renames.
Its SHA-256 was
`8119d666f122d2f8a2722ad6049c8a950c024390fe04e3465aaff5ee854befd8`.

Window-directed X11 pointer and keyboard input used **M**, the register,
two next-ship clicks and **Ladung**. The player name field accepted
Minerva 2, Backspace and 3. **Schiff beladen** took ten stones and an axe.
The destination chart selected (39,35) with **Ladung behalten**. Ctrl+S
saved slot 5 at tick 317,942 while the ship was underway. Ctrl+O loaded
Roman III at 8,201, then the new v14 Roman IV slot at 317,942. Reopening
the third ship showed **Minerva 3**, 11/40, both sprites and quantities,
the original target and the retention policy. The screenshots and
scratch slots remain outside the repository. This test exercises OS
input independently of the installed in-process mouse test.

## Installation and continuation results

The release run including ignored checks reported 403 library, 51
application, 28 installation and one routing pass. Two unrelated Roman II
fortress tests returned early because the optional private tick 24,570
save was unavailable. The new installed campaign test ran in full.
The source had 42 stones, two axes and 11 builders at tick 317,730.
The ship rejoined the second service at tick 319,316. All 19 new logical
frames compared byte for byte between debug and release. A separate
`S2_GL_VERIFY=1` run passed RGB, indexed and palette checks on the Intel
presenter at 533×333, 971×797 and 1920×1080.

The baseline and routing examples completed. Three synthetic 100,000-tick
checks passed with `S2_MARITIME_SOAK=1`. The cyclic case delivered 5,200
each of boards, ore and fish, 574 coal and 720 stones. The sustained
service recorded 9,600 ore, 4,080 coal and 480 boards. The inland order
case exercised all five tracked states with two vessels active.

The `maritime` example started from the same private v14 docked snapshot
as the X11 check and ran from tick 317,730 to 417,730. Continuous and
restored runs matched through 21 checkpoint restores. Services 1, 2 and
3 made 95, 125 and 163 observed departures respectively, of which 47,
68 and 109 carried cargo. The largest observed hold was five. The manual
vessel stayed dedicated while the other three worked. This exercises
continued scheduling and custody alongside manual control. The separate
mixed manifest fixture exercises all 40 places.

```sh
S2_GL_VERIFY=1 S2_TIMING=1 cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
S2_MARITIME_SOAK=1 cargo test --release --locked --lib sustained_iron_ore_route -- --nocapture
S2_MARITIME_SOAK=1 cargo test --release --locked --lib inland_orders_cross -- --nocapture
S2_MARITIME_SAVE="$S2_DOCK_SAVE" S2_MARITIME_TICKS=100000 cargo run --release --locked --example maritime
```

## Physical X11 results

The ThinkPad X270 used Debian 13, XFCE on X11, Core i5-6300U, Intel HD
520, 16 GB RAM and a 1920×1080 display. Each run starts from the same
v14 snapshot at tick 317,730. The camera pans seven pixels per frame.
The comparison covers the landscape alone, the dedicated ship window,
its loading page and its open destination chart before picking a target.
The presenter uses sharp fullscreen. Each sample warms up for 12 frames,
then measures 180. The compiler and stress tests had finished.

Times are wall milliseconds. Frame time includes pacing and presentation.
Tick times measure simulation steps. Debt gives peak and final whole ticks
due after pumping. RSS is resident process memory at the end of each
case. The process is reused for all cases at a given resolution. The 1×
samples contain few simulation ticks. The table describes this scene and
host load, with no universal performance guarantee.

Across the 60 samples all final debt readings were zero. Peak debt
reached four ticks at 854×480. That resolution measured 54.10–58.93
FPS and 177.2–182.0 MiB RSS. The full-HD ship window at 2× produced
the slowest sample, 41.10 FPS with 44.765 ms p95 frame time. A longer
360-frame repeat of just the two 1920×1080 cases at 2× measured 54.46
FPS closed and 57.14 open, with p95 frame times of 26.811 and 25.142
ms and zero debt throughout. The initial result remains in the table.
Frame pacing varied and the measurements do not establish a consistent
penalty or a fixed 60 FPS.

| Logical size | View | Rate | FPS | Frame p50 / p95 / p99 / max | Ticks | Tick p50 / p95 / max | Debt | RSS MiB | Draw p50 |
| --- | --- | ---: | ---: | --- | ---: | --- | --- | ---: | ---: |
| 854×480 | Closed | 1× | 58.19 | 16.676 / 25.947 / 36.604 / 39.804 | 24 | 0.3353 / 1.3785 / 2.2341 | 0 / 0 | 177.2 | 4.560 |
| 854×480 | Ship | 1× | 56.91 | 16.678 / 26.566 / 43.072 / 45.952 | 25 | 0.3369 / 1.2684 / 2.6618 | 0 / 0 | 182.0 | 3.974 |
| 854×480 | Load | 1× | 58.93 | 16.752 / 20.793 / 29.416 / 30.443 | 24 | 0.2835 / 1.4477 / 1.7694 | 0 / 0 | 182.0 | 4.208 |
| 854×480 | Chart | 1× | 55.76 | 17.049 / 34.191 / 44.581 / 47.233 | 25 | 0.2867 / 1.3996 / 2.1921 | 0 / 0 | 182.0 | 4.668 |
| 854×480 | Closed | 2× | 56.61 | 16.874 / 29.017 / 40.801 / 41.016 | 50 | 0.3651 / 2.0143 / 4.9632 | 0 / 0 | 179.1 | 4.663 |
| 854×480 | Ship | 2× | 58.27 | 16.915 / 25.758 / 36.620 / 37.793 | 49 | 0.3225 / 1.8855 / 2.8036 | 0 / 0 | 182.0 | 5.296 |
| 854×480 | Load | 2× | 57.09 | 16.791 / 27.666 / 37.085 / 40.825 | 50 | 0.3157 / 1.7794 / 2.3842 | 0 / 0 | 182.0 | 4.606 |
| 854×480 | Chart | 2× | 54.29 | 16.865 / 32.818 / 45.224 / 50.459 | 52 | 0.3875 / 2.0064 / 7.0891 | 0 / 0 | 182.0 | 4.823 |
| 854×480 | Closed | 4× | 57.59 | 16.800 / 23.670 / 41.580 / 43.142 | 99 | 0.3263 / 1.0204 / 6.2326 | 0 / 0 | 180.8 | 4.332 |
| 854×480 | Ship | 4× | 56.43 | 16.898 / 27.891 / 38.448 / 41.126 | 101 | 0.2939 / 1.7903 / 4.5433 | 0 / 0 | 182.0 | 3.842 |
| 854×480 | Load | 4× | 55.69 | 16.748 / 32.704 / 48.664 / 58.704 | 103 | 0.3513 / 2.0946 / 8.7269 | 0 / 0 | 182.0 | 3.949 |
| 854×480 | Chart | 4× | 55.87 | 16.934 / 29.650 / 41.916 / 43.063 | 102 | 0.3465 / 2.5859 / 6.0467 | 1 / 0 | 182.0 | 4.818 |
| 854×480 | Closed | 8× | 58.57 | 16.840 / 21.745 / 36.541 / 41.263 | 196 | 0.3423 / 1.5474 / 3.6252 | 0 / 0 | 180.9 | 4.997 |
| 854×480 | Ship | 8× | 56.41 | 16.733 / 30.213 / 40.928 / 43.218 | 203 | 0.3246 / 1.4838 / 3.3254 | 0 / 0 | 182.0 | 4.203 |
| 854×480 | Load | 8× | 54.10 | 16.723 / 35.949 / 45.379 / 61.203 | 212 | 0.3006 / 2.2470 / 6.3010 | 2 / 0 | 182.0 | 4.228 |
| 854×480 | Chart | 8× | 55.52 | 16.497 / 32.487 / 46.158 / 62.143 | 207 | 0.3810 / 1.8261 / 5.3018 | 0 / 0 | 182.0 | 5.906 |
| 854×480 | Closed | 16× | 57.41 | 16.541 / 24.414 / 41.127 / 52.916 | 399 | 0.3223 / 1.5999 / 7.8600 | 4 / 0 | 180.9 | 4.171 |
| 854×480 | Ship | 16× | 55.81 | 16.880 / 28.857 / 52.538 / 56.857 | 412 | 0.3223 / 2.2864 / 7.9686 | 3 / 0 | 182.0 | 4.752 |
| 854×480 | Load | 16× | 54.92 | 16.757 / 32.641 / 48.532 / 56.052 | 418 | 0.3301 / 1.7152 / 8.7473 | 4 / 0 | 182.0 | 4.736 |
| 854×480 | Chart | 16× | 55.68 | 16.804 / 31.905 / 43.990 / 51.382 | 413 | 0.2537 / 1.6846 / 4.3678 | 2 / 0 | 182.0 | 4.316 |
| 800×600 | Closed | 1× | 57.41 | 16.785 / 22.965 / 39.983 / 43.747 | 25 | 0.2578 / 0.7875 / 2.0616 | 0 / 0 | 177.6 | 3.326 |
| 800×600 | Ship | 1× | 55.65 | 16.829 / 33.684 / 37.348 / 41.623 | 25 | 0.4652 / 1.2030 / 1.7056 | 0 / 0 | 182.6 | 4.783 |
| 800×600 | Load | 1× | 55.32 | 16.824 / 30.566 / 51.840 / 53.120 | 25 | 0.2953 / 2.2840 / 2.9652 | 0 / 0 | 182.6 | 5.023 |
| 800×600 | Chart | 1× | 56.64 | 16.603 / 26.185 / 45.994 / 50.732 | 25 | 0.4699 / 1.2671 / 2.7168 | 0 / 0 | 182.6 | 6.037 |
| 800×600 | Closed | 2× | 56.38 | 16.845 / 28.064 / 39.519 / 53.683 | 51 | 0.3619 / 2.0785 / 2.7902 | 0 / 0 | 180.6 | 4.740 |
| 800×600 | Ship | 2× | 56.81 | 16.815 / 30.019 / 39.854 / 42.296 | 50 | 0.3492 / 1.9201 / 2.7966 | 0 / 0 | 182.6 | 3.639 |
| 800×600 | Load | 2× | 57.00 | 16.854 / 24.492 / 40.248 / 40.552 | 50 | 0.3263 / 1.8791 / 4.8404 | 0 / 0 | 182.6 | 4.295 |
| 800×600 | Chart | 2× | 55.42 | 16.784 / 33.422 / 44.657 / 46.178 | 51 | 0.3621 / 1.9182 / 3.9430 | 0 / 0 | 182.6 | 5.149 |
| 800×600 | Closed | 4× | 54.98 | 16.750 / 32.014 / 51.170 / 52.144 | 104 | 0.3663 / 2.7874 / 5.8464 | 0 / 0 | 181.1 | 3.769 |
| 800×600 | Ship | 4× | 55.22 | 16.705 / 33.566 / 45.848 / 50.915 | 104 | 0.3567 / 2.8640 / 6.1051 | 0 / 0 | 182.6 | 4.385 |
| 800×600 | Load | 4× | 56.26 | 16.776 / 30.766 / 38.262 / 42.081 | 102 | 0.3185 / 1.5619 / 3.5922 | 0 / 0 | 182.6 | 3.709 |
| 800×600 | Chart | 4× | 57.06 | 16.722 / 23.846 / 40.546 / 41.621 | 100 | 0.3288 / 1.1896 / 3.4784 | 0 / 0 | 182.6 | 5.352 |
| 800×600 | Closed | 8× | 51.53 | 18.021 / 35.890 / 48.554 / 62.553 | 223 | 0.4999 / 2.2360 / 6.0106 | 0 / 0 | 181.6 | 7.049 |
| 800×600 | Ship | 8× | 55.77 | 16.674 / 24.825 / 55.186 / 67.132 | 206 | 0.2999 / 1.5463 / 7.1253 | 1 / 0 | 182.6 | 3.559 |
| 800×600 | Load | 8× | 57.46 | 16.810 / 23.605 / 38.309 / 58.141 | 200 | 0.2674 / 1.2980 / 3.3701 | 0 / 0 | 182.6 | 3.887 |
| 800×600 | Chart | 8× | 56.98 | 16.784 / 23.466 / 44.031 / 44.861 | 201 | 0.3473 / 1.2406 / 8.3874 | 0 / 0 | 182.6 | 4.470 |
| 800×600 | Closed | 16× | 57.46 | 16.994 / 28.192 / 34.850 / 35.388 | 400 | 0.3739 / 2.2098 / 6.3159 | 3 / 0 | 181.6 | 5.002 |
| 800×600 | Ship | 16× | 56.69 | 16.705 / 30.639 / 44.692 / 44.956 | 405 | 0.3121 / 1.4370 / 4.0564 | 3 / 0 | 182.6 | 3.896 |
| 800×600 | Load | 16× | 55.80 | 16.848 / 30.548 / 45.854 / 52.908 | 412 | 0.2850 / 1.5052 / 8.8547 | 2 / 0 | 182.6 | 3.524 |
| 800×600 | Chart | 16× | 57.80 | 16.757 / 22.911 / 41.571 / 46.797 | 397 | 0.2667 / 0.8663 / 3.9028 | 3 / 0 | 182.6 | 4.938 |
| 1920×1080 | Closed | 1× | 57.40 | 17.526 / 25.096 / 31.691 / 43.245 | 24 | 0.4061 / 1.7180 / 1.9595 | 0 / 0 | 183.7 | 10.637 |
| 1920×1080 | Ship | 1× | 50.15 | 18.618 / 33.218 / 48.321 / 54.364 | 28 | 0.5760 / 3.3139 / 5.1424 | 0 / 0 | 194.7 | 13.953 |
| 1920×1080 | Load | 1× | 55.74 | 17.431 / 25.299 / 39.113 / 56.207 | 25 | 0.4034 / 0.8016 / 0.8795 | 0 / 0 | 194.9 | 11.551 |
| 1920×1080 | Chart | 1× | 58.70 | 16.831 / 23.388 / 26.134 / 26.419 | 24 | 0.3582 / 0.6596 / 0.8626 | 0 / 0 | 194.9 | 11.436 |
| 1920×1080 | Closed | 2× | 53.19 | 18.550 / 26.067 / 32.926 / 47.901 | 54 | 0.4742 / 2.1748 / 3.4763 | 0 / 0 | 185.1 | 13.390 |
| 1920×1080 | Ship | 2× | 41.10 | 21.002 / 44.765 / 72.559 / 80.342 | 69 | 0.6138 / 2.9118 / 8.5835 | 0 / 0 | 194.7 | 16.361 |
| 1920×1080 | Load | 2× | 56.64 | 16.818 / 24.087 / 39.748 / 67.138 | 50 | 0.5394 / 1.2751 / 1.3846 | 0 / 0 | 194.9 | 10.666 |
| 1920×1080 | Chart | 2× | 59.12 | 16.685 / 23.197 / 28.131 / 43.008 | 48 | 0.3485 / 1.3306 / 2.0648 | 0 / 0 | 194.9 | 10.112 |
| 1920×1080 | Closed | 4× | 56.30 | 16.704 / 22.597 / 55.716 / 76.202 | 101 | 0.3340 / 1.0276 / 1.6397 | 0 / 0 | 193.7 | 9.364 |
| 1920×1080 | Ship | 4× | 50.76 | 19.236 / 31.979 / 43.774 / 48.425 | 113 | 0.4330 / 1.6798 / 6.1702 | 0 / 0 | 194.9 | 11.720 |
| 1920×1080 | Load | 4× | 57.96 | 16.776 / 24.396 / 27.411 / 53.457 | 99 | 0.3923 / 1.1236 / 1.8896 | 0 / 0 | 194.9 | 10.320 |
| 1920×1080 | Chart | 4× | 55.45 | 18.088 / 25.167 / 38.933 / 44.249 | 103 | 0.4262 / 1.0771 / 1.9473 | 0 / 0 | 194.9 | 12.156 |
| 1920×1080 | Closed | 8× | 57.34 | 17.438 / 24.271 / 27.797 / 29.961 | 200 | 0.4456 / 1.3212 / 4.3004 | 0 / 0 | 193.7 | 11.687 |
| 1920×1080 | Ship | 8× | 55.58 | 17.012 / 26.403 / 36.647 / 40.983 | 206 | 0.3916 / 1.4152 / 5.8366 | 0 / 0 | 194.9 | 10.184 |
| 1920×1080 | Load | 8× | 56.63 | 16.776 / 23.068 / 55.260 / 63.374 | 202 | 0.3143 / 1.1795 / 2.1591 | 0 / 0 | 194.9 | 9.285 |
| 1920×1080 | Chart | 8× | 55.24 | 17.590 / 25.552 / 32.739 / 57.958 | 207 | 0.4300 / 1.3188 / 3.0874 | 0 / 0 | 194.9 | 11.956 |
| 1920×1080 | Closed | 16× | 55.32 | 18.055 / 26.421 / 31.209 / 45.863 | 415 | 0.3774 / 1.2564 / 3.2380 | 2 / 0 | 193.7 | 11.956 |
| 1920×1080 | Ship | 16× | 51.69 | 17.747 / 30.603 / 47.599 / 83.585 | 444 | 0.3925 / 1.4509 / 5.4308 | 2 / 0 | 194.9 | 11.748 |
| 1920×1080 | Load | 16× | 58.87 | 16.802 / 22.538 / 25.463 / 51.288 | 390 | 0.2793 / 0.9093 / 2.5870 | 0 / 0 | 194.9 | 9.360 |
| 1920×1080 | Chart | 16× | 56.85 | 17.258 / 23.149 / 26.889 / 43.299 | 404 | 0.3206 / 1.0412 / 4.6561 | 0 / 0 | 194.9 | 11.154 |
