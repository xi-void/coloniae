# German and English on Linux

Install the game outside the repository. Keep the case of the original
filenames. Use the directory containing `S2.EXE`, `GFX`, `DATA`, `DRIVERS`
and `README.TXT`. For GOG this is the installed game directory, not the
installer or its DOSBox directory.

```sh
cargo build --release --locked
target/release/settlers2-rs --data "$HOME/Games/settlers2"
target/release/settlers2-rs --data "$HOME/Games/siedler2"
```

The first command with `--data` runs the English GOG edition. The second runs
German Gold. Each directory is self-contained. With no flag the host tries
`S2_DATA`, then the German and English directories in that order. The
[edition profiles](../src/assets/edition.rs) recognize specific V1.51 builds
by length, CRC32 and internal signatures. Other releases need independent
verification. [Archive evidence](ARCHAEOLOGY.md#m0155--edition-and-desktop-evidence)
records the differences. No executable code from either build is run by the
Rust loader.

## Selecting the language

Open **Options → Language** or **Optionen → Sprache** on the launcher or
press **F12** in a settlement. The choices are **Deutsch** and **English**.
An unset preference follows the selected installation for Gold.
[Cozy](M017_6_COZY_MENU.md) defaults to English until the player chooses a language. A saved preference
applies on later starts, even after changing the installation. The existing
host config holds `display.language` (`"de"` or `"en"`) and
`display.ui_scale`. Both are optional. Changing scale alone leaves an
unset language unset. A later Gold launch with a different installation will
still follow that installation. See [the README](../README.md#display).

The language switch loads the new interface resources before replacing the
existing ones. The session, camera, speed, open panes, user names and order
queue survive. The launcher reloads its menu resources. Sibling directories
named `siedler2` and `settlers2` are discovered relative to the selected root.
For two installations elsewhere, set both environment variables to absolute
paths.

```sh
export S2_DATA_DE=/path/to/german
export S2_DATA_EN=/path/to/english
target/release/settlers2-rs --data "$S2_DATA_EN"
```

A missing secondary installation produces a diagnostic. Engine labels follow
the requested catalog and original resources stay in the installed language.
A failed live reload leaves the existing UI available. Incomplete primary
installations and invalid mandatory archives can fail validation. Do not mix
individual archives into another edition.

## Which text comes from where

| Owner | Examples | Stable reference |
|---|---|---|
| Gold setting and message tables | Setup, building actions, settings, post, garrison counts | ONGAME record number |
| Gold names | Buildings, goods, jobs, ranks, leaders, ship names | NAMES record number |
| Gold campaign | Chapter titles, diaries and objectives | Chapter and briefing record number |
| Gold documents | Help, keyboard guide, README | Topic ID or original filename |
| Map headers | Free-play titles | Installation path and corresponding regional map number |
| Native engine | Route editor, ship commands, cargo, minimap extensions, errors, UI options and window title notices | Semantic catalog key |
| Player | Saved names, ship, harbor and route names | Original bytes and entity identity |

The active installation remains the source of rules, maps, script inputs
and save validation. A second root supplies presentation resources only.
Campaign state retains its original script IDs. The view looks up a matching
diary pair when another language is selected. Free-play title lookup can
use the paired header after checking dimensions and player count. It never
substitutes a different world. Free-play saves still require the matching
map path and fingerprint. The Roman IV comparison in
[verification](M015_5_VERIFICATION.md) does not establish cross-edition
portability of all saves.

## Editing the native catalogs

1. Copy [de.toml](../locales/de.toml) and [en.toml](../locales/en.toml) into
   a working directory. Use UTF-8. Each quoted key is one literal TOML key.
   Keep the quotes around dotted keys. Nested tables are invalid here.
2. Translate the values only. Keep the exact set and multiplicity of named
   placeholders. For example, `"trade.port_name" = "Harbor {x},{y}"` permits
   moving both fields. Names contain lower-case ASCII letters and underscores.
   Keep format punctuation and word order in the translation. Literal braces,
   blank values, embedded control characters and values over 512 UTF-8 bytes
   are rejected.
3. Preview without editing Rust or rebuilding. Point `S2_LOCALES` at the
   directory containing your complete catalog, select its language and open
   the relevant window. To prototype a third language, use one of the two
   filenames and its existing Gold text source. Switch away and back to
   reload. A missing or invalid override logs the path and uses the complete
   built-in catalog. A lookup of an unknown key logs it and displays a question
   mark. Release binaries contain the reviewed catalogs for standalone use.
4. To submit a change update the repository TOML and run the checks below.
   Review the result with short and long names, both button states, a full
   ship and an empty one, 640 × 480 at 75% and 150%, and a wide desktop.
   Check the options, long trade controls, cargo, save and load windows.
   Width is the sum of bitmap advances. Character count alone is insufficient.

```sh
S2_LOCALES="$PWD/locales" target/release/settlers2-rs --data "$HOME/Games/settlers2"
cargo test --locked --lib catalog_consistency
S2_DATA="$HOME/Games/settlers2" cargo test --release --locked --lib installed_interface_matrix -- --ignored
```

The consistency test parses both built-ins, checks duplicate keys, identical
key sets, slot syntax and multiplicity, printable glyphs and unexpected
identical translations. Review legitimate shared terms in the small allowlist
in [locale.rs](../src/assets/locale.rs). The comparison catches identical
labels, not semantic mistranslation. Additional UI code should pass dynamic
values to one complete message. Current native counters use noun-neutral
forms such as a label and a number. The Gold garrison uses entry 550 for
one and 551 for zero and other counts. If a new native sentence inflects
a noun, add separate semantic forms and select the form by count. There is
no embedded expression or general plural-rule interpreter.

## Fonts and registration

Original text uses DOS glyph indices. Keep these records byte-oriented
through lookup. The native catalogs and typed Unicode input use an explicit
mapping into the CP437 subset present in the installed 09, 11 and 14 faces.
This includes ä ö ü Ä Ö Ü ß, é è ê, ñ, á í ó ú and other supported Latin
accents, decimal digits, percentages and ordinary punctuation. Gold uses
slot F8 for the publisher mark, so the degree sign is unsupported.
The host retains UTF-8 for X11 notices alongside the cached bitmap bytes.
Several ASCII positions, including square
brackets, underscore, braces and vertical bar, have no glyph. Prefer straight
quotes, apostrophes and hyphens. Unsupported input is diagnosed. Catalog
validation rejects unsupported literals. Existing name data is retained.
A question mark is used for absent glyphs in ordinary captions. There is no
system font fallback or automatic transliteration.

Translation work on existing catalogs needs no Rust changes. Permanently
adding a selectable language currently requires registering its code,
autonym, fallback, catalog and source mapping in `Language`, updating the
selector and validating new original archives by record and encoding.
Additional scripts may require separately reviewed bitmap fonts. A future
community pack can supply those resources under the extension policy.
Do not submit original archives, transcribed campaign prose, private saves
or extracted font images with a translation.
