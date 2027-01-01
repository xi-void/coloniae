# Coloniae II

*Vexilla · Viae · Vici*

Build roads between flags, supply your mines and watch a settlement grow.
Coloniae II is an independent, single-player Rust engine for **The Settlers II
Gold Edition**. It is developed separately from Return to the Roots (RTTR).

**Public Playtest 1 · v0.1.0-playtest.1** is an experimental release candidate.
Windows still needs native playtesting. Back up your saves before upgrading.

## Start playing

Bring your own installed **German Gold 1.51** or **English GOG Gold 1.51**.
Keep `S2.EXE`, `DATA`, `GFX`, `DRIVERS` and `README.TXT` together.
The engine reads your files in place. No original game data is included.

Once available, choose the matching archive in
[GitHub Releases](https://github.com/xi-void/coloniae/releases).

- **Windows 10 or 11, x64** — Download the Windows ZIP. Right-click it,
  choose **Extract All**, open the extracted folder and double-click
  **coloniae.exe**. Keep `SDL2.dll` beside it. If prompted, select the
  folder containing `S2.EXE`. The game checks common GOG locations and
  remembers your selection. No administrator access or Rust installation is needed.
- **Linux x86_64** — Extract the Linux tar.gz. In the extracted folder run
  `./coloniae` on X11 or XWayland. This build needs glibc 2.35 or later.
  On Debian install `libx11-6 libxcursor1`
  and optionally `libsdl2-2.0-0` for sound. OpenGL is optional.
  The game checks `~/Games/siedler2` and `~/Games/settlers2` in order.
  Keep original filename case.

Use `--data "path to Gold"` for a different folder. It takes precedence over
`S2_DATA` and automatic discovery. Try `--silent` for audio problems.

[English quick start](packaging/QUICKSTART-EN.txt) ·
[Deutscher Schnellstart](packaging/SCHNELLSTART-DE.txt) ·
[Player guide](docs/PLAYER_GUIDE.md)

<a name="starting-a-game"></a>
## Your first settlement

Click the title, then choose **Campaigns → Roman campaign** and play chapter I.
Press **Enter** for the diary, **Space** for building sites and left-click
to build. Connect the flags to your HQ by road. Right-drag to pan, use the
wheel to zoom, **P** to pause and **V** to change speed. **Alt+Enter** switches
fullscreen. Pick a classic resolution in Options or use `--resolution 1280x720`.

<a name="build-with-the-mouse"></a><a name="statistics-and-mail"></a><a name="display"></a>
[Construction and roads](docs/PLAYER_GUIDE.md#build-with-the-mouse) ·
[Statistics and mail](docs/PLAYER_GUIDE.md#statistics-and-mail) ·
[Display options](docs/PLAYER_GUIDE.md#display)

- <a name="campaign-play"></a>Explore [ten Roman chapters and nine World maps](docs/PLAYER_GUIDE.md#campaign-play),
  including expeditions and maritime trade. Complete playthroughs still need testing.
- Play [Free Play](docs/PLAYER_GUIDE.md#starting-a-game) against computer opponents.
  They build roads, run workshops, train soldiers and coordinate sieges.
  Their economies can stall and overseas expansion remains open.
- Install [external TOML campaigns](docs/NATIVE_CAMPAIGNS.md) such as **Die Schuhe**
  with their matching maps. For a fan SWD, put it directly in `WORLDS` in
  a separate Gold copy and select that copy with `--data`. Choose Free Play,
  the map name and custom maps. [Legacy WLD/RTX campaigns](docs/PLAYER_GUIDE.md#legacy-fan-campaigns)
  use Roman chapter slots and supported scripts.
- [Differences from Gold](docs/DEVIATIONS.md) include continuous workshop
  supply, a Military Academy for all four nations and new computer strategies.
  Gold visuals are standard. Cozy artwork is excluded pending review.

## Save and load

**Ctrl+S** opens Save. Choose a slot before leaving. **Ctrl+O** opens Load.
Continue selects the latest compatible save. Autosave starts off and there
is no save on exit. Keep the same game data and campaign files with your
`.s2rs` saves. [Save recovery](docs/PLAYER_GUIDE.md#files-and-recovery) ·
[Linux migration](docs/MIGRATION.md)

| Files | Windows under `%LOCALAPPDATA%\coloniae` | Linux defaults |
| --- | --- | --- |
| Settings | `config.toml` | `~/.config/coloniae/config.toml` |
| Saves | `state\saves` | `~/.local/state/coloniae/saves` |
| Campaign books | `campaigns` | `~/.local/share/coloniae/campaigns` |

Progress lives beside the saves folder. Linux respects XDG directories.

## Help with the playtest

[Known issues](packaging/KNOWN-ISSUES.txt) · [What to try](packaging/PLAYTEST.txt) ·
[Report a problem](https://github.com/xi-void/coloniae/issues/new/choose)

<a name="build-on-debian-linux"></a><a name="verify"></a>
[Build, package and verify](docs/PLAYTEST_BUILD.md) ·
[Engineering checks](docs/TESTING.md#installation-checks) · [Roadmap](docs/MILESTONES.md)

<a name="try-a-road-on-miss200"></a><a name="follow-a-board-from-the-hq"></a><a name="play-the-economy-on-akarte07"></a>
[Road, delivery and economy examples](docs/EXAMPLES.md)

The engine is licensed under [GPL-3.0-only](LICENSE). Original game files
retain their own terms. See [credits and licensing](docs/TESTING.md#references-and-licensing).
