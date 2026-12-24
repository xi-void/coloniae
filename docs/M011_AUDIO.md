# M011 · Options and native audio

[Verification and measurements](M011_VERIFICATION.md) distinguish source evidence,
German DOS observations, automated checks and listening acceptance.

## Using audio on Debian

Install `libsdl2-2.0-0` for output. The Rust FM core builds with Cargo.
FluidSynth uses the optional `libfluidsynth3` ABI. For development, check
`pkg-config --modversion fluidsynth sdl2` with `pkg-config`,
`libfluidsynth-dev` and `libsdl2-dev` installed. Neither the FluidSynth
executable nor QSynth needs to run. No driver from the installation executes.

F12 or **M → Optionsfenster** opens the German controls in a settlement.
The bird toggles effects. The adjacent button stops music or starts MIDI 1.
Arrow buttons change the two levels independently by eight on a 0–127 scale.
F11 opens the 14-track MIDI window. Click a number to play it from the
beginning or use Stop. F10 shows Gold's no-disc panel. F8 and F9 open the
installation's key list and README. Scroll with arrows or Page Up and Page
Down. These are historical texts and include DOS-only functions.
Right-click inside a window to close it. Esc closes the top window first.
Alt+Q or the bottom red button opens the original end-game confirmation. Confirm
to return to the launcher, cancel to stay, or open Save. Exit the application
from the main menu. P remains the player pause. Shift+F8 through Shift+F11
retain the provisional campaign orders.

Preferences live in `$XDG_CONFIG_HOME/settlers2-rs/config.toml`, falling back
to `~/.config/settlers2-rs/config.toml`. A level or display change creates
the file. To edit it yourself, an audio section alone suffices. For example,

```toml
[audio]
midi_backend = "opl2"
music_enabled = true
effects_enabled = true
music_volume = 90
effects_volume = 75
track = 1
```

For the locally tested alternative, replace the section with

```toml
[audio]
midi_backend = "fluidsynth"
soundfont = "~/.config/dosbox/soundfonts/SC-55.sf2"
gain = 0.35
reverb = false
chorus = false
```

Use a regular external SF2 file. An absolute path or a leading `~/` works.
A blank path requests Debian's system `default-GM.sf2`. An explicit path
is never substituted with another bank. Missing libraries or invalid
files produce diagnostics on stderr. FM falls back to the other FM mode
then FluidSynth. Failed FluidSynth tries OPL2 then OPL3. With no renderer,
effects remain available. Use `midi_backend = "none"` for effects alone,
or `--silent` to skip audio output entirely. No network lookup occurs.

In a settlement, **Shift+F12** reloads the audio section, including backend,
track and bank. This explicit operation resets playback. Prepare the replacement
outside the callback and swap under the SDL device lock. Loading a large
bank can briefly stall the host UI. The old renderer keeps playing until
replacement. Avoid editing while also changing settings in the game.
The writer serializes known preferences, including display resolution, to
a private temporary file, syncs and renames it. Comments are lost on rewrite.
An unreadable, invalid or unknown-field file is protected from automatic
writes until a successful reload. Nothing is stored in a native snapshot.

## Evidence and design

### Resource to sample clock

- `game/main.cpp:220–258,351`, `display.cpp:628–674` and
  `music.cpp:315,445,546–579,619–705,1017–1055` establish startup,
  the GTL prefix, Miles driver selection, MIDI replacement, sequence
  zero and indefinite sequence repeat. `gamefile.cpp:458` restarts music
  after load. The local `DRIVERS/MDI.INI` selects `SBLASTER.MDI` at 220h.
  DOSBox Staging has `sbtype=sb16`, `oplmode=auto`, `mididevice=port`,
  `soundfont=default.sf2` and GUS off. This is compatible with FM playback
  through the game's Sound Blaster driver. It does not establish a particular
  physical chip, external MIDI receiver or an active SC-55.
- All 14 installed `DATA/SOUNDDAT/SNG/SNG_####.DAT` files are XMIDI.
  The input is a stream of musical events with patch references. No OPL
  register log or recorded soundtrack is needed. The parser in
  `src/audio/xmi.rs` bounds IFF chunk sizes, odd padding and sequence
  indexing. FORM/XDIR contains little-endian INFO, CAT/XMID holds FORM/XMID
  sequences and EVNT. TIMB names required patches. The installed banks fit
  in memory, so loading individual timbres on demand is unnecessary.
  An optional absolute `music_file` replaces the first play slot with an
  authorized external XMIDI file. `sequence` is its zero-based index.
- [Miles XMIDI specification](https://github.com/Mindwerks/wildmidi/blob/master/docs/formats/XMIFileFormat-AIL.txt)
  describes additive delay bytes, duration VLQs, tempo and extended
  controllers. `libsiedler2/src/XMIDI_TrackConverter.cpp` is secondary
  evidence on conversion. The native clock reads intervals directly.
  At 48 kHz one 120 Hz interval lasts 400 stereo frames. Tempo metadata
  changes the beat grid without changing the interval rate. At equal
  times the clock releases due notes then visits file events in order.
  Overlapping durations for a key defer its final release until the last
  expires. Voice retriggering remains renderer-specific.
- CC116 marks FOR, with zero indefinite and positive counts giving total
  passes. CC117 below 64 breaks and other values repeat the innermost
  region. Instrument, controller and outstanding duration state persist
  across NEXT. Four nesting levels and 256 pending durations are bounded.
  A backward jump needs positive elapsed time. All fourteen songs have
  an opening marker. Twelve have a matching NEXT. For 7 and 14 the end
  marker restarts the entire sequence, clearing voices, loops and tempo.
  Their exact DOS restart sound still needs comparison. Track 1's loop
  skips its 72-interval introduction on every repeat.
- The player handles pitch, channel controls, patch changes, CC114 bank
  selection and duration notes. Branch IDs, host triggers, SysEx payloads,
  beat callbacks and bespoke hardware effects are outside the verified
  subset. Unsupported event forms reject the track. The reader limits
  input to 1 MiB and one hour of source intervals. Use trusted local files.

### Choosing a renderer

The local paired Miles `SETT_SND.AD` and `SETT_SND.OPL` files compare equal
byte for byte. Each has 181 indexed two-operator instruments. The
[Global Timbre Library layout](https://moddingwiki.shikadi.net/wiki/Global_Timbre_Library)
and [Miles AD/OPL field description](https://michidk.github.io/redguard-preservation/formats/OPL.html)
agree with the six-byte little-endian index, two-byte terminator and
14-byte records. The native reader validates offsets, sizes, bounds
and duplicate IDs. Bank 0 has 128 melodic programs. Channel 10 uses the
53 percussion keys of bank 127, with the timbre's fixed note.

| Candidate | Integration and trade-offs |
|---|---|
| [oplon 1.0.0](https://docs.rs/oplon/1.0.0/oplon/) | Selected MIT Rust chip core. Streaming output, resampling, no extra runtime dependencies or bundled MIDI bank. Native code supplies events, instruments and voice allocation. |
| [nuked-opl3 0.1.0](https://docs.rs/nuked-opl3/0.1.0/nuked_opl3/) | Rust register emulator, LGPL-2.1-or-later. Would need mapping and a redistribution and relinking review. |
| [opl-audio 0.1.0](https://docs.rs/opl-audio/0.1.0/opl_audio/) | MIT or Apache-2.0. Includes MIDI dynamics and drums, but its public song rendering interface is a poor fit for indefinite callback streaming. |
| [FluidSynth](https://www.fluidsynth.org/wiki/api/audio-rendering/) | Optional dynamically loaded library, direct event and stereo rendering API. Avoids a second output device or per-track process. [FluidLite bindings](https://docs.rs/fluidlite/latest/fluidlite/) target another library. |

`opl2` is the default for this driver profile. Nine mono voices feed both
output channels. `opl3` provides eighteen voices and quantized left, center
and right pan. Both use the installed two-operator registers, including
feedback, waveform and envelope. Drum notes use regular voices. Selection
prefers retriggering the same key, then silent slots, release tails, pedal
holds and the oldest held voice. Velocity, CC7 and CC11 adjust attenuation,
CC64 controls sustain and pitch bend assumes two semitones. These are
engineering approximations. The exact SBLASTER.MDI allocation, loudness,
pitch tables, controller ranges and percussion behavior remain uncertain.
Unmeasured candidate cores have no claimed performance ranking.

FluidSynth renders interleaved S16 using `fluid_synth_write_s16`. The GM
percussion channel already has a bank offset, so Miles bank 127 there
selects base percussion. Gain accepts 0–10. Start low. An SC-55-style
SoundFont approximates that instrument family. GS hardware behavior,
effects and every variation bank are unverified. Keep the module resident
for process-wide GObject registrations. Drop each synth and settings
object when replaced or shut down.

### Output and effects

One [SDL2 output device](https://wiki.libsdl.org/SDL2/SDL_OpenAudioDevice)
requests 512 stereo frames at a time. The callback owns the mixer. Atomic
settings and a 64-bit pending cue mask coalesce requests without a gameplay
lock. Only explicit replacement uses
[SDL_LockAudioDevice](https://wiki.libsdl.org/SDL2/SDL_LockAudioDevice).
No Rust file I/O, process creation or growing queues occur in the callback.
A stopped or unavailable device is retried at five-second intervals.
`S2_AUDIO_STATS=1` prints frame, callback and effect counters on close.
A callback over budget is a scheduling warning. Only output-server
measurements can establish reported stream errors.

`game/sfx.cpp:18–123` identifies the Gold SOUND metadata and archive offset.
The reader checks the local `S2.EXE` records at 0x1ca0d0 and
`DATA/SOUNDDAT/SOUND.LST` slot 50 + effect ID. Eight voices mix cached
unsigned PCM with independent presentation jitter. Interface and mailbox
cues can displace work sounds. The same effect is suppressed during its
first 50 ms. The mixer uses nearest-sample rate conversion and saturating
addition. No queued backlog survives fast-forward.

`game/anims.cpp:136–168` invokes OP_SOUND for visible work. This gives
a visibility gate. There is no verified radial falloff in that call.
The renderer emits short-lived node, sound and phase observations for
visible work, including builder, axe and saw poses. Cosmetic fields are
excluded from the serialized rules fingerprint. Military cues use visible
battle changes and messages use campaign signals. These are approximate
attribution points. A skipped pose can be silent at high speed. Ambient
animal, rowing and creaking coverage and per-cue DOS parity remain open.

### Distribution boundary

This project supplies independent code only. Keep the game, MIDI files,
patches, SoundFonts, saves and captures outside source control. The chip
core's MIT notice must accompany distribution. Review the installed
FluidSynth LGPL and SDL2 zlib notices and all Cargo notices before any
distribution. The SoundFont has its own terms. No redistribution rights
are inferred from local access. No public release is authorized.
