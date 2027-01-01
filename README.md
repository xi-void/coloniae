# Coloniae II

*Vexilla · Viae · Vici*

Coloniae II is an independent native Rust strategy game engine compatible
with **The Settlers II Gold Edition**. Play solo on Linux. Build a settlement,
connect its workshops by road and watch carriers move goods from flag to flag.

**Bring your own game files.** Use German Gold V1.51 or English GOG Gold V1.51.
The game reads your installation without modifying it and runs on X11 or
XWayland without DOSBox or Wine.

## What you can play

- <a name="campaign-play"></a>Explore [ten Roman missions and nine World Campaign maps](docs/PLAYER_GUIDE.md#campaign-play).
  The Roman campaign includes [expeditions and sea trade](docs/PLAYER_GUIDE.md#ships-and-trade-routes).
  Full playthroughs of both campaigns still need verification.
- Install [native TOML campaigns](docs/NATIVE_CAMPAIGNS.md) alongside Gold.
  **Die Schuhe** uses the external Tyrannus manifest and its SWD map.
- **Revisit a [legacy fan campaign](docs/PLAYER_GUIDE.md#legacy-fan-campaigns).**
  The engine reads Gold `.WLD` maps and runs `.RTX` scripts natively.
  A scout exploring a pass can trigger a diary entry. A geologist finding
  iron can unlock buildings. Each mission must replace one of the ten
  Roman chapters and use supported script commands.
- Set up a [Free Play](docs/PLAYER_GUIDE.md#starting-a-game) match against
  computer opponents. They expand, repair roads, prospect for minerals,
  recruit and train soldiers, reinforce posts and attack. They can also
  [build and supply catapults](docs/PLAYER_GUIDE.md#computer-opponents)
  and hold fire while their generals advance.
  [Their economies can stall](docs/KNOWN_ISSUES.md#m016--computer-economies-and-combat),
  and overseas expansion by the AI is still planned.
- **Train generals behind the lines.** All four nations can build the
  [Militärakademie (Military Academy)](docs/PLAYER_GUIDE.md#military-academy)
  once the mint and fortress are unlocked. This addition to Gold holds
  twelve soldiers and six coins. Each coin promotes up to four soldiers,
  one per rank. Generals walk back to a warehouse.
- [Capture enemy posts](docs/PLAYER_GUIDE.md#soldiers-and-combat) and send
  reinforcements during a battle.

## Build on Debian Linux

Install [stable Rust with Cargo](https://rustup.rs/), then run

```sh
sudo apt update
sudo apt install git build-essential pkg-config libx11-6 libxcursor1 libsdl2-2.0-0
```

If you already have a checkout, keep it in place and
[check the remote](docs/MIGRATION.md#repository-rename). For a new checkout, run

```sh
git clone https://github.com/xi-void/coloniae.git
cd coloniae
```

Build from the repository root.

```sh
cargo build --release --locked
```

## Starting a game

Replace the example path with the [installation folder](docs/PLAYER_GUIDE.md#run-with-an-original-installation)
containing `S2.EXE` and `DATA/`. Keep the original filename case.

```sh
./target/release/coloniae --data "$HOME/Games/settlers2"
```

Choose the first Roman chapter in the menu or add `--campaign 1` to the
launch command. Press **Enter** to close the diary and **Space** to show building sites.
<a name="build-with-the-mouse"></a>[Connect a woodcutter’s hut, quarry and sawmill](docs/PLAYER_GUIDE.md#build-with-the-mouse)
to your HQ by road. **P** pauses play and **V** changes speed.

Gold is the default style. Select [Cozy](docs/PLAYER_GUIDE.md#cozy) in
**Options → Visual style** to try the optional artwork. Both styles use the same saves.

[Player guide](docs/PLAYER_GUIDE.md) ·
<a name="display"></a>[Display and zoom](docs/PLAYER_GUIDE.md#display) ·
<a name="statistics-and-mail"></a>[Statistics and mail](docs/PLAYER_GUIDE.md#statistics-and-mail)

## Save and load

On first launch, Coloniae II [imports existing settings and saves](docs/MIGRATION.md)
without replacing files or removing the old directories. Your `.s2rs` saves
work directly. No conversion is needed.

**Ctrl+S** opens Save and **Ctrl+O** opens Load, even while paused.
Choose a slot before quitting. Autosave is off by default and the game
never saves on exit. See [save slots, backups and recovery](docs/PLAYER_GUIDE.md#save-and-load).

## Further reading

<a name="try-a-road-on-miss200"></a>[Build a road](docs/EXAMPLES.md#try-a-road-on-miss200),
<a name="follow-a-board-from-the-hq"></a>[follow a board](docs/EXAMPLES.md#follow-a-board-from-the-hq)
or <a name="play-the-economy-on-akarte07"></a>[try a working settlement](docs/EXAMPLES.md#play-the-economy-on-akarte07).

<a name="verify"></a>[Installation checks and benchmarks](docs/TESTING.md#installation-checks) ·
[Known issues](docs/KNOWN_ISSUES.md) · [Differences from Gold](docs/DEVIATIONS.md) ·
[Roadmap](docs/MILESTONES.md)

## License

The [GPL-3.0-only license](LICENSE) covers the engine. The original game files
retain their own terms. See [sources, credits and licensing](docs/TESTING.md#references-and-licensing).
