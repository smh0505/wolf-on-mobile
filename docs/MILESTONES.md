# Wolf on Mobile — Milestones

Each milestone ends with a demonstrable result and explicit exit criteria. Desktop comes first in
every engine milestone: Android is a host, not a development environment. Requirement IDs refer to
[REQUIREMENTS.md](REQUIREMENTS.md).

Estimates assume one developer working part-time with AI assistance; treat them as relative sizing.

---

## M0 — Foundations (1–2 weeks)

**Goal:** Empty-but-real project that builds for desktop and Android.

- Cargo workspace with all crates from §5.2 as stubs; `rust-toolchain.toml` pinned.
- `wolf-desktop` opens a window and clears it via `wgpu`.
- `wolf-android` + Gradle project: APK launches, `GameActivity` shows the same clear color.
- `cargo-ndk` wired into Gradle; one command builds the APK.
- CI: fmt, clippy, test, Android debug build.
- Kotlin/Compose launcher skeleton in `android/`.
- Author the first fixture game in WOLF RPG Editor **2.x** (one map, one message).

**Exit:** Same colored screen on Windows and on a physical Android device from a clean checkout.

## M1 — Data formats (3–4 weeks)

**Goal:** Read every file in an unpacked 2.x `Data/` tree. (F-1, F-3, F-5)

Progress, open questions and fixtures still needed: [M1_BACKLOG.md](M1_BACKLOG.md).

- `wolf-formats`: `Game.dat`, `CommonEvent.dat`, DB `.project`/`.dat` (all three DBs),
  `TileSetData.dat`, `MapTree.dat`, `.mps` maps with event pages and command lists.
- Typed command model: decode every event command into an enum with raw fallback
  (`Command::Unknown { code, ints, strings }`).
- Text decoding in `wolf-text`: Shift-JIS (Japanese editor), CP949 (Korean) and Windows-1252
  (English); encoding is a parameter so UTF-8 (3.x) can be added post-1.0.
- Version detection: recognize 3.x files and return a clear "unsupported version" error.
- `wolf-cli dump <path>` prints any file as JSON; `wolf-cli commands <game>` histograms
  command codes used by a game.
- Snapshot tests per file type for 2.x fixtures. Fuzz targets for each parser.

**Exit:** `wolf-cli` parses every file of the 2.x editor's sample game with zero
`Unknown` commands in the histogram except ones listed as intentionally deferred.

## M2 — Archives and VFS (1–2 weeks)

**Goal:** Games distributed as `.wolf` archives load like unpacked ones. (F-2, F-6)

- `wolf-archive`: archive index parsing, decryption, lazy per-entry decompression.
- VFS layering: loose files + archives, case-insensitive and `\`/`/` agnostic lookup.
- `wolf-cli extract` for debugging.
- Fuzz target for the archive reader.

**Exit:** Fixture games pass the M1 test suite when loaded from archived form; opening a 200 MB
archive does not read the whole file.

## M3 — Static map rendering (2–3 weeks)

**Goal:** See a game's map on desktop. (R-5, R-11, G-1, G-2, G-3)

- Texture loading (PNG/BMP/JPEG, color-key rules), texture cache.
- Tilemap renderer: 3 layers, autotiles, priority, map loop.
- Character sprites for events (standing frame).
- Internal-resolution render target + scaling modes.
- `wolf-desktop --map <id>` free-camera viewer.

**Exit:** Every map of the sample game renders correctly compared side by side against the
editor's screenshots.

## M4 — Interpreter core (5–6 weeks) — largest milestone

**Goal:** Games boot to the title screen and run basic events. (R-1, R-2, R-3, R-4, R-12, R-13)

- `wolf-vm`: game state, fixed-step 60 Hz loop, event scheduler (autorun, parallel, touch,
  confirm), common events with args/returns, call-by-name.
- Variable operation with full operand encoding; string operations; DB read/write.
- Conditions (variable, string), loops, labels/jumps, wait, key input commands.
- Message window, choices, control codes, window skin.
- Pictures (show/move/erase, string pictures), basic fade.
- Unknown-command logging and compat report data.
- Headless test harness: run fixture game with scripted input, assert state.

**Exit:** Sample game reaches title screen, starts a new game, walks a map (with M5 movement stub),
and opens the default menu, all driven by the game's own common events.

## M5 — Movement, battle path, full systems (4–5 weeks)

**Goal:** Sample game playable start to finish on desktop. (R-6, R-7, R-8, R-9, G-5)

- Player movement, collision, passability, movement routes, jumps, followers.
- Remaining picture features: blend modes, rotation, zoom, tone, picture effects.
- Screen effects: flash, shake, tone, image transitions.
- The default battle system and menu run unmodified through the interpreter.
- Debug overlay (R-16) on desktop.

**Exit:** Sample game's default battle and menu fully work; scripted replay of a 10-minute
play session yields identical state hashes across runs.

## M6 — Audio (2 weeks)

**Goal:** Sound. (A-1, A-2, A-3, A-4)

- Mixer with BGM/BGS/SE channels, OGG/WAV/MP3 decoding, loop points, fades, pitch/pan.
- MIDI via `rustysynth` + soundfont selection.
- `cpal` on desktop, `oboe` on Android.

**Exit:** All sample game audio plays with correct loops; no audible glitches under a 60 FPS load.

## M7 — Save / load (1–2 weeks)

**Goal:** Persistent progress. (R-10)

- Versioned own save format (serde + compact binary), covering all VM, map, picture, and audio
  state.
- Save/load event commands and the default save menu.
- PC save compatibility: decode the 2.x `SaveXX.sav` format from fixture saves made on PC;
  import (PC → phone) first, then export (phone → PC). Document in `docs/formats/save.md`.

**Exit:** Save anywhere in the sample game, restart the app, load, continue; round-trip tests pass.
A save made in the PC runtime loads in our engine with identical state, and vice versa.

## M8 — Android host (3 weeks)

**Goal:** Engine runs on phone. (I-1, I-2, P-1, P-2, G-4)

- SAF-backed VFS (via JNI to `ContentResolver`), or copy-in import as fallback.
- Virtual pad overlay, gamepad and keyboard mapping.
- Lifecycle: pause/resume, surface recreation, audio focus.
- Bundled free Japanese font; game-supplied font loading.
- Performance pass against N-1/N-2/N-3 on a mid-range device.

**Exit:** Sample game playable on a physical mid-range Android device at stable 60 FPS, including
background/resume mid-message.

## M9 — Launcher (2 weeks)

**Goal:** Usable product shell. (L-1 – L-5, L-7)

- Library screen: add folder, detection, title/version, last played, remove.
- Per-game settings (incl. user-supplied Pro protection key, F-7) and compat report viewer/share.
- Detect 3.x games and show "not yet supported".
- Zip import (L-6) if time permits.

**Exit:** A new user can install the APK, add a game folder, and play without reading docs.

## M10 — Compatibility hardening & beta (ongoing, 4+ weeks)

**Goal:** Real-world games work. (R-14, R-15, I-3, I-4, P-3)

- Run a set of freely distributed Wolf RPG games (user-owned copies, never committed); triage
  compat reports into issues.
- Implement long-tail commands, mouse/touch input commands, file I/O commands.
- Fast-forward, quick-resume snapshot.
- `docs/COMPATIBILITY.md` with at least 20 games rated.
- Internal beta build: signed APK as a GitHub release (private repo or draft release). No public
  release until explicitly decided.

**Exit:** ≥ 70 % of tested 2.x games rated Playable or better; zero known crash bugs.

## Post-1.0 (P2 backlog)

- **WOLF RPG Editor 3.x support** (F-4): 3.x data format changes, UTF-8 variant, HD resolutions,
  3.x-only event commands, 3.x save format.
- **WOLF RPG Editor 1.x support** (F-8): mostly the 2.x layouts; differences listed in F-8 and
  [formats/common-event.md](formats/common-event.md). Needs a 1.x file to verify with.
- Game thumbnails, portrait layout polish.
- Desktop/iOS hosts reusing the same engine crates.
- Public release (only if decided).
