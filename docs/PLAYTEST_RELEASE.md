# Coloniae II — Public Playtest 1

*Vexilla · Viae · Vici*

Remember waiting for the last board to reach a sawmill, or wondering
whether one more road would get bread to the miners? We'd like to hear
what happens when you try those familiar strategies in Coloniae II.

Coloniae II is an independent native Rust engine for **The Settlers II
Gold Edition**, developed separately from Return to the Roots. This first
single-player playtest is for players willing to try a settlement, save often
and tell us where the experience differs from what they remember.

## What to try

- Start a Free Play match with computer opponents. Follow the carriers,
  watch rivals expand and try breaking a siege.
- Revisit ten Roman chapters and nine World maps. Try a harbor expedition,
  supply an overseas settlement and check the next mission unlock.
- Bring a compatible fan map or an external TOML campaign. The unified
  Campaigns menu can open *Die Schuhe* when you supply the Tyrannus book
  and map. Only its first chapter is playable.
- Try the Military Academy. A coin can advance up to four soldiers of
  different ranks. Workshop supply and computer strategy also differ
  from Gold. The default presentation uses your original artwork.

**Bring your own German Gold 1.51 or English GOG Gold 1.51 installation.**
No original game files or fan campaigns are included. Keep the installation
intact and back up your native saves before trying this prerelease.

## Windows 10 and 11 · x64

Download **coloniae-0.1.0-playtest.1-windows-x86_64.zip**. Choose
**Extract All**, open the extracted folder and double-click **coloniae.exe**.
Leave SDL2.dll next to it for sound. If the game asks for a folder, select
the one containing S2.EXE, DATA and GFX. This experimental Windows build
was tested under Wine on Linux. We still need feedback from players
running it on Windows 10 and 11.

## Linux · x86_64

Download **coloniae-0.1.0-playtest.1-linux-x86_64.tar.gz** and extract it.
Use X11 or XWayland and glibc 2.35 or newer. On Debian install libx11-6 and libxcursor1, plus
libsdl2-2.0-0 for sound. Open a terminal in the extracted folder and run
`./coloniae`. The game checks `~/Games/siedler2` and `~/Games/settlers2`.
For another folder run `./coloniae --data "/path/to/Gold"`.

Both downloads include English and German quick starts. The matching
GPLv3 source is in **coloniae-0.1.0-playtest.1-source.tar.gz** alongside
the downloads. See **SOURCES.txt** for exact dependency sources and
**SHA256SUMS** for the three archive checksums.

## Before your first road

Press Enter to turn diary pages and Space to see building sites. Right-drag
to scroll. Alt+Enter toggles fullscreen. Save with Ctrl+S and load with
Ctrl+O. Autosave starts off and exiting does not save.

The [player guide](https://github.com/xi-void/coloniae/blob/main/docs/PLAYER_GUIDE.md)
explains controls and save locations. See the
[campaign guide](https://github.com/xi-void/coloniae/blob/main/docs/NATIVE_CAMPAIGNS.md)
to install external books and maps.

Some maps fail to start. Computer economies can stall and overseas AI
expansion remains incomplete. Neither original campaign has a verified
full playthrough. If the loading screen stays visible in a Linux window
at 1920×1080, please try Alt+Enter and tell us what happens.

[Report a bug or share gameplay feedback](https://github.com/xi-void/coloniae/issues/new/choose).
Include the version, OS, edition, map and what led up to the problem.
Please review attachments for personal information and keep original game
files private. Reports in English or German are welcome.

Thank you for giving an old settlement another chance to grow.

---

## Deutsche Ankündigung

**Coloniae II – erster öffentlicher Spieltest**

Wer kennt noch den Stau vor der letzten Fahne auf dem Weg zum Bergwerk?
Wir suchen erfahrene Siedlerinnen und Siedler, die in Coloniae II eine
Siedlung aufbauen und uns erzählen, wie sich Straßenbau, Warenverkehr
und Belagerungen spielen.

Coloniae II ist eine eigenständige Rust-Engine für Die Siedler II Gold,
unabhängig von Return to the Roots. Probiert das Freie Spiel, die
römische Kampagne und die Weltkampagne aus. Hinzu kommen die
Militärakademie und externe TOML-Kampagnen. Für „Die Schuhe“ braucht
ihr die separate Tyrannus-Kampagne mit Karte.

Ihr benötigt die deutsche Goldversion 1.51 oder die englische GOG-Fassung
1.51. Unter Windows 10/11 (64 Bit) die ZIP-Datei vollständig entpacken,
coloniae.exe starten und bei Bedarf den Ordner mit S2.EXE auswählen.
Unter Linux (x86_64, X11/XWayland) das tar.gz entpacken und im Ordner
`./coloniae` starten. Ein deutscher Schnellstart liegt bei.

Die Windows-Fassung ist experimentell. Die Computergegner können ins
Stocken geraten, manche Karten starten noch nicht und vollständige
Kampagnendurchläufe stehen aus. Sichert eure Spielstände und speichert
vor dem Beenden mit Strg+S.

[Downloads](https://github.com/xi-void/coloniae/releases) ·
[Fehler und Rückmeldungen](https://github.com/xi-void/coloniae/issues/new/choose)

Bitte nennt Betriebssystem, Version, Karte und die letzten Schritte.
Danke fürs Mitspielen!
