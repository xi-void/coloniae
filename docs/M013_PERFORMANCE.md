# M013 · Frame pacing and software pointer

**25 December 2026.** ThinkPad X270, Core i5-6300U, Intel HD 520,
16 GB RAM, Debian 13, XFCE on X11. The internal eDP display stayed at
1920 × 1080, 60 Hz. All fullscreen measurements below use 854 × 480
sharp unless stated otherwise. The game retains the original six
software hands. The only GPU work is scaling and presenting the completed
logical image. No hand, map marker or interface layer moves to the host.

The [physical XFCE results](#xfce-results) compare all 150 runs.
The [input traces](#motion-and-input-processing) separate handler delay from
window readback. The [Intel hand test](#roman-iii-on-the-physical-desktop)
compares both updated paths on the same display.

## What delayed the hand

**Verified native behavior.** The previous game loop read minifb's
stored mouse position. The X11 implementation of minifb 0.28.0
(`src/os/posix/x11.rs:576–605,933–1001`) copies the client image,
calls XPutImage and XFlush, then queries the pointer and drains the
pending event count. Its public wrapper (`src/lib.rs:438–449` and
`src/rate.rs:29–41`) subsequently sleeps for the remainder of the
60 Hz interval. A move arriving just after the query can miss the
next hand draw, even while the simulation is stopped.

An ordinary move is a latest-position query, so intermediate positions
coalesce. There is no ordinary motion backlog to replay. Key and button
events are processed separately. On a successful passive right-button
grab, `src/pointer.rs` drains ordered press, motion and release events,
including the sequence boundaries around edge warps. This is necessary
for the original anchored drag. With an implicit grab a short click
between samples can still be missed. The Gold [mouse handlers](ARCHAEOLOGY.md#input-and-host-pacing)
use independent callbacks and a saved cursor background.

**Inference from the measurements.** Time spent getting a full image
to X11, the sample before the sleep and variable host scheduling all
contribute to delay. The cursor was already redrawn independently of
the 8 Hz simulation. An expensive individual simulation step can still
postpone the draw. The GL adapter requests interval zero. The driver
or compositor can still block. None of the paths guarantees tear-free
scanout. Client times include blocking in X11 and time the scheduler
takes the process off CPU.

## Release profiling before changes

The baseline was the existing dispatch build, SHA-256
`bc62d2174eea709ffe27cbedeeaf582e8f2a0cd5c1af6a093d4598b8d52fc4fb`.
I used a private release build with nested monotonic timers around
the operations below. Values are mean microseconds per displayed frame
at 8× over 120 frames, including frames with zero calls. A parent
includes its children, and the many short timers add overhead. These
are cost estimates for locating work. The comparative matrix uses
separate builds without these inner timers.

| Operation and scope | Scene | µs/frame |
|---|---|---:|
| Terrain projection, exposed strips, raster and shading | Continuous pan | 1,438 |
| Repaint terrain at fixed view after warm-up | Medium | 0 |
| Terrain copy and road pass including lookups | Medium / grid | 1,256 / 2,786 |
| Building site drawing / worker drawing | Medium | 94 / 71 |
| Ordinary sprite runs including shadow runs | Medium | 828 |
| Shadow blits, subset of sprite runs | Medium | 182 |
| Player-color blits | Three AIs | 160 |
| Border pass including early outs | Three AIs | 71 |
| Exploration checks in Campaign::seen | Roman I / three AIs | 249 / 52 |
| Aid::at with construction help enabled | Medium | 951 |
| Building label pass with both lines / with neither | Medium | 178 / 33 |
| Interface drawing with two overlapping windows / closed | Medium | 1,390 / 138 |
| Palette rotation / expansion to RGB | Medium | 0.74 / 488 |
| Actor grouping including off-screen actors | Medium / grid | 15 / 460 |
| Network::search including 130 calls across the sample | Grid | 608 |
| Computer::think / occupation reinforcement pass | Three AIs | 16 / 3.6 |

The grid profile overlapped background compilation. Its timings have
higher uncertainty. The road search timer covers the search entry point.
Freight can also call the underlying traversal directly. The separate
headless routing and economic tests exercise ware demand, road changes,
traffic and save continuation. An exploratory Roman II sample during
the approach at tick 49,576 averaged 17.6 µs per frame in reinforcement
scheduling. Advancing to tick 49,846 put the three pairs in combat
for the final matrix. No movement, road search, economic or military
policy was changed in response to these timings.

## Changes and limits

* **Input and pacing.** With OpenGL or shared images, sleep only for the
  remaining part of 1/60 s, then call minifb update before reading input.
  No spin or second rate limiter. The launcher applies the sampled input
  before drawing. In play, query the latest free pointer just before
  painting the hand, after map and window work. This additional query
  never consumes events, changes a click target or advances the simulation.
  Held buttons, wait and drag use the recorded UI position. The existing
  warps, press/release rules, marker painting, software hand images and
  hotspots are unchanged. Selection and hover can trail the last visual
  sample until the next input pass.
* **OpenGL.** Upload 1,639,680 bytes per frame at 854 × 480, about
  94 MiB/s at 60 FPS. Transfer the existing little-endian RGB words as
  BGRA without conversion in the client. A single triangle covers the
  client. The shader reverses the GL y origin, paints black margins and
  uses integer `(2 * p + 1) * source / (2 * extent)` separately per axis.
  `texelFetch` with mip level zero, nearest sampling, no blending, no
  sRGB transform and disabled dithering preserve RGB. Alpha is opaque.
  No fences, explicit finish or pixel readbacks in play. EGL takes the
  existing window ID. Minifb still handles the window and input. Reuse
  texture storage across frames with `glTexSubImage2D`. The client drops
  the context before closing the window and falls through to the CPU
  scaler on setup, GL error or swap failure.
* **Shared images.** A full physical frame is 8,294,400 bytes. XPutImage
  moves about 475 MiB/s at 60 FPS before extra copies. The compatible
  local path uses x11rb MIT-SHM 1.2 with a read-only server attachment
  to an anonymous Linux file. Rustix creates the descriptor and bytemuck
  borrows the RGB bytes without an unsafe cast. The server still receives
  a complete image request for exposure recovery. A checked request
  fences the next write. XPutImage remains the fallback for incompatible
  visual formats, missing descriptor support or transfer errors.
* **CPU scaling.** Compare complete logical RGB rows after all palette,
  UI and hand changes. Resample changed rows with the existing pixel
  center transform. Combine adjacent physical rows into writes. A
  viewport change invalidates all rows and black bars, including the
  return from an unscaled window. Panning usually changes most rows.
  Exact 1:1 uses the logical frame directly. No opaque-region guesses
  or tolerance threshold decide whether to reuse pixels.
* **World.** The terrain cache already limited panning work to exposed
  strips and the installed sprite runs were already decoded at startup.
  A second indexed layer retains roads and stones using exact visible
  inputs. A live frame with the same tick, camera, label switches, aid
  and draft visibility can also reuse the object layer and audio cues.
  Interpolated military movement additionally checks the substep. Loading
  creates a new renderer. The separate snapshot draw always repaints
  objects. The UI, hands, selection, windows and palette remain live
  while paused. A window can cover animated objects, so the renderer
  never infers a pause from an open window.
* **Work that remains.** Redrawing the world groups all workers and
  animals by node, including off-screen actors. Objects are drawn in the
  viewport with the existing margins. There is no new full-map pass
  per frame. The actor maps still allocate on world changes. Hidden
  diagnostic building scans and formatting now run only for visible
  diagnostics. The 6 ms pump checks its budget after every completed
  tick and returns all untouched ticks to the accumulator. One tick,
  a synchronous file operation, an X11 round trip or host preemption
  can exceed a refresh period. Simulation, saves and audio receive the
  original sequence of completed steps.

## Repeating the workload

Use the [installation variables](../README.md#verify) and an isolated
copy of the Roman II dispatch save. The opt-in test opens a real X11
window. For an isolated display start Xvfb on a free display number and
export its DISPLAY in the benchmark shell. For example, run the server
in another terminal with `Xvfb :318 -screen 0 1920x1080x24 -nolisten tcp -noreset`.

```sh
export DISPLAY=:318 XMODIFIERS=@im=none S2_TIMING=1 S2_FRAMES=120
cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
```

The test emits whitespace-delimited FRAME records. Omit S2_CASES for
all ten or select comma-separated names. Without S2_FRAMES the opt-in
test returns before opening a window. Each speed starts from the same
verified checkpoint. The benchmark includes real map composition, UI
input, the accumulator, simulation steps, scaling, the window server
and frame limiting. The standalone host checks below additionally cover
the late pointer query, launcher, file host and title. The timing runs
use silent playback to avoid changing the desktop's audio output.

| Case | Workload |
|---|---|
| fresh | Roman I, diary continued, HQ at tick 30 |
| medium | AKARTE07 normal stock, tick 30,000, 28 workers |
| large | 24 × 24 synthetic mill grid, tick 40,000, 1,058 workers, actual production and road service |
| ai | Der Ring, tick 15,000, three computer economies with 40, 41 and 37 workers |
| combat | Three simultaneous strongest-first Roman II sorties, 450 steps to active defenders, camera (33,27) |
| build | 76 queued player commands for 12 sites, 13 roads and priorities at tick one. Paused keeps the orders queued |
| pan | Medium economy moving seven logical pixels per frame |
| windows | Medium with overlapping centered goods and main windows |
| aid | Medium with construction helper enabled |
| labels | Medium with building names and productivity enabled |

At each speed allow 12 warm-up frames, then time 120 frames. FPS is
frames over elapsed wall time. The 1% low is the reciprocal of the
mean of the two longest frame durations. Percentiles use the nearest
rank. Tick samples are individual completed steps. Zero tick times at
pause mean there were no steps. Debt is the maximum whole ticks still
due after a pump, excluding the retained fraction. CPU is game thread
runtime from Linux schedstat divided by elapsed time, with 100% equal
to one logical CPU. RSS is process VmRSS in KiB at sample end, including
the test harness and reused heap. Server and compositor memory and CPU
are separate. The shared file can retain another 7.91 MiB at 1080p.
The old submit column includes minifb polling and limiter sleep. In
GL and shared mode that wait precedes input and is included in frame timing.
GL scale time is zero on the host. Its submit column includes the texture
upload, draw submission and swap call. It cannot measure GPU completion.
Compare the whole frame and CPU columns when judging the improvement.

## Pixel and driver verification

On the X270, `xrandr --current` showed eDP-1 at 1920 × 1080, 60.00 Hz.
`glxinfo -B` reported direct rendering and acceleration, Mesa 25.0.7,
Intel 0x1916. The game's own context on DISPLAY=:0.0 reported
`Mesa Intel(R) HD Graphics 520 (SKL GT2)` with automatic selection.
On Xvfb automatic selection used shared images. Forcing GL there
reported llvmpipe. That software driver reached only 2 FPS at the
end of one smoke run concurrent with compilation. It is excluded
from automatic selection.

```sh
S2_GL_VERIFY=1 S2_TIMING=1 cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
```

Keep the client visible and unobscured. The opt-in check compares the
server window with CPU output on an asymmetric RGB pattern and gray
ramp. It uses the same window and texture across mode changes. The test
allows two swaps for a resize to settle and reads back the X11 client
after 50 ms. It checks every RGB byte, including black margins, and
ignores unused X11 padding. This checks steady output after a resize,
not the intermediate resize frames or panel color management.

| Server and GL renderer | 533 × 333 | 971 × 797 | 1920 × 1080 fullscreen |
|---|---:|---:|---:|
| XFCE, Intel HD 520 | 18/18 exact | 18/18 exact | 18/18 exact |
| Xvfb, forced llvmpipe | 18/18 exact | 18/18 exact | 18/18 exact |

Each column covers the six logical resolutions in sharp, integer and
stretch modes. The separate [launcher check](M013_VERIFICATION.md#native-smoke-and-controls)
compares an actual menu and hand across the three upload paths.

**Hardware activity.** A separate run used the actual release executable
with `--silent --resolution 854x480 --fullscreen --scaling sharp` and
the Roman III copy at tick 8,201. X11 reported the focused fullscreen
state at +0,+0. For the same game descriptor on `/dev/dri/card0`,
`/proc/<pid>/fdinfo` reported i915 at 0000:00:02.0. Its
`drm-engine-render` increased from 76,101,455 to 394,875,571 ns over
approximately five seconds. Duplicate descriptors were not summed.
During this run both test profiles were still compiling. The two
three-second host reports showed 35 and 38 FPS, 7.98 and 7.95 ticks
per second and zero outstanding whole steps. Hardware presentation
cannot hide CPU starvation.

## Motion and input processing

A private external Xlib probe moved the pointer on an isolated Xvfb
server. It never moved the physical desktop pointer. Load the Roman III
copy at tick 8,201, use 854 × 480 sharp fullscreen and start at 1×.
Advance with V to 2×, 4× and 8× and finally pause with P. At each speed
alternate between (773,380) and (1211,380) 50 times. Calibrate a 46 × 46
patch around each position with and without the hand. Before each move
wait `7000 + 331 * ((7 * i) % 53)` µs. Time from just before XWarpPointer
until the client image contains more than 55% of the calibrated hand
pixels. Poll at intervals of at least 1.2 ms. All 250 moves per run
were detected within 500 ms. Moving background pixels, server load,
readback and scheduling affect the measurement.

The two readback columns use the **ordinary release executables** on
Xvfb. The two processing columns use separate optimized builds logging
the first matching logical coordinate at the input handler. Both pairs
used the old XPutImage and new MIT-SHM paths respectively. Times are
median / p95 in milliseconds. These runs happened sequentially on a
busy desktop, so they include different amounts of scheduler interference.

| Speed | Input before | Input after | Window RGB before | Window RGB after |
|---|---:|---:|---:|---:|
| Paused | 11.45 / 24.36 | 8.19 / 16.39 | 40.15 / 77.14 | 15.65 / 24.25 |
| 1× | 14.86 / 31.77 | 9.49 / 16.39 | 44.33 / 59.34 | 15.50 / 36.63 |
| 2× | 16.96 / 90.39 | 8.47 / 17.32 | 52.39 / 111.22 | 16.31 / 28.87 |
| 4× | 12.09 / 34.39 | 8.95 / 24.97 | 60.61 / 183.44 | 20.21 / 34.87 |
| 8× | 12.51 / 28.31 | 9.48 / 28.64 | 38.85 / 86.48 | 26.64 / 37.32 |
| Pooled | 13.93 / 33.45 | 9.03 / 18.24 | 45.70 / 112.79 | 18.40 / 34.64 |

Input p99 / maximum fell from 90.39 / 102.39 to 33.97 / 55.26 ms.
Window p99 / maximum fell from 183.44 / 225.59 to 51.05 / 61.13 ms.
The additional visual sample saw 46 of the 250 motions before their
first matching input pass. Counting the first observation by either
sample gave 6.57 / 14.45 / 21.50 / 31.14 ms at median / p95 / p99 /
maximum. A new position first seen by the visual sample cannot move
a pending click. At pause the two traces retained one and two due
ticks respectively, as designed. These observations measure software
input and server-visible pixels. Neither the HID device nor panel
scanout was timed.

### Allocations

A disposable main-thread counter intercepted malloc, calloc and realloc
in equivalent one- and four-second Roman III launches. Subtract the
shorter run to reduce startup bias, then divide by the additional frame
count. The XPutImage trace added 27,757 calls and 2,509,474 requested
bytes over 138 frames. The shared-image trace added 35,427 calls and
3,176,170 bytes over 174 frames. About 201 and 204 calls, or 18.2 kB
per frame in either case, include X11, tracing and tick allocations.
This is an estimate, with different tick-to-frame ratios. It provides
no evidence of an overall allocation reduction. Most of the million
calls in a short session occurred during loading. There was no
full-frame allocation per redraw. Reuse targets the measured costs of
drawing and moving image data. Allocator counts omit server memory,
shared storage and driver-internal allocations.

## XFCE results

**[All 150 cases as CSV](M013_FRAME_TIMES.csv).** All three runs used
the physical desktop, the same ten scenarios and pause, 1×, 2×, 4× and
8×. Each had 6,000 timed frames. The original host used minifb. The
updated build ran first with MIT-SHM, then with the Intel adapter.
All 150 client checks reported 1920 × 1080 and all ten GL setups
reported HD 520. No concurrent builds or synthetic desktop input.
Use the normal XFCE DISPLAY for these commands, with the installation
and dispatch copy set as above.

```sh
S2_TIMING=1 S2_PRESENT=cpu S2_FRAMES=120 cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
S2_TIMING=1 S2_PRESENT=gl S2_FRAMES=120 cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
```

Check the reported device. The GL diagnostic still permits fallback.
The original comparison used an external copy of the pre-change tree
with the same benchmark adapted to its existing draw, pump and
minifb calls. The new host cannot reproduce that old version by
selecting CPU mode. CSV speed 0 means paused. Take the median across
the 50 rows for each version, giving each workload and speed equal weight.
The maximums and counts below use all cases.

| Metric | Original | Updated CPU | Intel OpenGL |
|---|---:|---:|---:|
| Average FPS | 34.17 | 57.00 | 58.27 |
| 1% low FPS | 17.00 | 22.54 | 27.23 |
| Median frame, ms | 27.76 | 16.83 | 16.75 |
| p95 frame, ms | 43.19 | 27.02 | 23.51 |
| p99 frame, ms | 51.75 | 39.62 | 34.00 |
| Worst single frame, ms | 128.78 | 92.21 | 84.46 |
| Game thread, % of one logical CPU | 53.15 | 22.75 | 20.20 |
| Process resident memory, MiB | 110.8 | 111.8 | 177.8 |
| Median draw, ms | 3.333 | 1.466 | 1.433 |
| Median CPU scale, ms | 2.131 | 0.685 | 0 |
| Median submit call, ms | 20.404 | 3.355 | 0.865 |
| Longest simulation tick, ms | 39.69 | 18.00 | 24.08 |
| Peak whole ticks due | 0 | 1 | 2 |
| Cases averaging at least 58 FPS | 0 | 14 | 29 |

Each cell below shows **original / updated CPU / OpenGL** at 8×.

| Scene | FPS | 1% low FPS | p95 frame, ms | Game thread, % |
|---|---:|---:|---:|---:|
| Roman I | 36.14 / 58.05 / 57.74 | 14.19 / 26.22 / 27.88 | 40.327 / 22.868 / 24.319 | 51 / 45.7 / 20.7 |
| Medium | 38.71 / 53.44 / 58.39 | 16.95 / 20.57 / 27.85 | 40.241 / 35.229 / 24.662 | 55.5 / 51.6 / 22 |
| 1,058 workers | 32.92 / 58.85 / 55.91 | 17.65 / 36.65 / 16.9 | 39.98 / 24.984 / 21.987 | 61 / 46.6 / 32.3 |
| Three AIs | 37.3 / 54.06 / 56.5 | 26.63 / 17.83 / 26.55 | 35.576 / 26.675 / 28.944 | 59.5 / 59.5 / 30.5 |
| Three duels | 31.87 / 57.24 / 56.27 | 10.39 / 21.96 / 18.8 | 64.416 / 25.065 / 27.638 | 50.8 / 54.1 / 34.5 |
| 76 orders | 34.56 / 55.56 / 56.58 | 15.74 / 24.97 / 24.56 | 53.644 / 24.829 / 24.756 | 50.7 / 42.7 / 23.1 |
| Scrolling | 40.41 / 52.4 / 55.34 | 21.3 / 22.72 / 18.23 | 31.687 / 29.774 / 27.908 | 60.2 / 62.8 / 34.1 |
| Two windows | 36.42 / 57.88 / 56.68 | 17.67 / 21.66 / 23.52 | 35.596 / 21.987 / 24.802 | 56.9 / 44.9 / 33.4 |
| Build aid | 30.77 / 57.49 / 57.84 | 8.94 / 22.52 / 30.62 | 55.793 / 23.266 / 25.828 | 49.2 / 46.6 / 30.6 |
| Names and status | 38.09 / 54 / 58.26 | 20.74 / 25.56 / 27.7 | 33.961 / 30.141 / 24.02 | 55.6 / 48.1 / 26.9 |

**Interpretation.** The original submission call alone frequently
exceeded the 16.67 ms budget. In the paused medium economy, with no
simulation steps, that call had a median of 24.81 ms. Its p95 frame
duration fell from 64.23 to 20.92 ms with the CPU changes. The
updated CPU path still scaled and moved most of the physical image
during pans. At 8×, CPU scaling and submission took respective medians
of 2.61 and 7.19 ms in that case. The GL submission median was 0.86 ms.

On this machine GL improved mean FPS in 40 of 50 matched cases and p95
in 38. At 8× the median game-thread share fell from 47.35% with the
updated CPU path to 30.55% with GL. Automatic selection favors GL for
this reason. The cost was about 66 MiB more process RSS. On static
frames, partial CPU updates sometimes cost less than a full logical
texture upload. The 1× pan case was slower on GL, with an 84.46 ms
outlier even though no step took more than 0.08 ms. At 8× in the large
economy, GL improved p95 but the worst two frames brought the 1% low
down to 16.9 FPS. A 24.08 ms individual step and up to two ticks of debt
occurred in that run. The only other nonzero peaks were one tick in
8× combat on each updated path. Unprocessed debt remains in the pacer.

The trials ran in sequence under variable desktop load. Each row is
a short sample. Slower runs advance more ticks during 120 frames.
Checkpoints, seed, camera path and orders are controlled, while the
sequence of displayed ticks and palette phases depends on elapsed time.
The 76 orders all ran at every active speed. The frame comparison
above measures client cadence. It cannot count compositor drops or
establish constant 60 FPS. The pixel test holds inputs fixed separately.

### Roman III on the physical desktop

Separate six-second optimized host traces loaded the same Roman III
copy at 1×. X11 reported the focused fullscreen window at (0,0) in each
run. No desktop events were injected. Exclude the first ten frames.

| Host interval, median / p95 in ms | Original | Updated CPU | Intel OpenGL |
|---|---:|---:|---:|
| Frame start to frame start | 32.20 / 49.56 | 16.79 / 19.49 | 16.78 / 25.31 |
| Scale and submit including any internal wait | 25.69 / 40.92 | 2.66 / 9.60 | 0.78 / 2.96 |

To separate sampling from submission on the Intel device, a disposable
host build also alternated a synthetic free hand between logical
(344,169) and (538,169) every 64.7 ms. It retained the real pointer
queries, substituting only the coordinates inside the test process.
Use time since entering the play loop, select position by interval
parity and log the first matching handler sample, late sample and
return from presenting that hand. Measure each against the interval
start. Both paths observed all 100 transitions at intervals 16–115
and finished at tick 8,264. No physical input devices were controlled.

| Delay, median / p95 / p99 / maximum in ms | Updated CPU | Intel OpenGL |
|---|---:|---:|
| Input handler | 9.48 / 24.08 / 37.95 / 63.83 | 9.25 / 16.61 / 24.16 / 32.86 |
| Free hand sample | 8.47 / 19.64 / 32.44 / 43.17 | 8.53 / 18.09 / 24.77 / 38.30 |
| Return from presentation | 14.64 / 37.59 / 46.04 / 46.99 | 9.60 / 23.21 / 30.12 / 42.48 |

The handler and late sample can first see the change in different
frames. The GPU gain here is mainly after the sample. The GL swap can
return before GPU completion. The CPU path waits for the server to
finish reading the shared image. Neither time is a measurement of
when the user sees the hand. Over the complete eight-second diagnostic
launches including setup, GNU time reported 34% and 32% process CPU
and maximum resident sizes of 108,896 and 176,104 KiB respectively.

### Slow combat ticks

Starting at the Roman II dispatch save, repeat the three strongest-first
orders above and step to 50,116 without rendering. Over 15 fresh
resumptions, measure each step after 49,846 with both a monotonic wall
clock and the Linux thread CPU clock. Read the human barracks count
outside the timer. The three highest median costs occurred on the three
ownership transfers, every time at the same tick.

| Tick | Barracks after transfer | Median thread CPU, ms | Median wall, ms | Maximum wall, ms |
|---|---:|---:|---:|---:|
| 49,938 | 3 | 12.534 | 12.868 | 19.792 |
| 49,970 | 4 | 11.693 | 11.883 | 24.243 |
| 50,003 | 5 | 12.788 | 13.090 | 36.282 |

This establishes repeatable simulation cost even without X11. The
first two transfers are within the updated 8× frame runs. The slower
original frame run also reached the third. The matrix recorded maxima
without per-tick IDs, so the exact cause of its largest individual
sample remains uncertain. In `campaign/army.rs`, `conquer` transfers
the post and updates occupancy. `Campaign::advance` then calls `borders`
in `campaign/territory.rs`. When the influence sources change, that
pass revisits all their influence regions, resolves ties against prior
owners, checks exposed sites and updates claims for every participant.
The timing covers the complete tick. It does not isolate a particular
function within the transfer. No capture, movement or claim rules
were changed to reduce these spikes.
