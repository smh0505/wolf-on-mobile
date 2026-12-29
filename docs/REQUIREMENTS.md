# Wolf on Mobile — Project Requirements

## 1. Vision

A native Android application that plays games made with **WOLF RPG Editor** directly from their
game data files, using a clean-room reimplementation of the Wolf RPG runtime written in Rust.

The model is EasyRPG Player (for RPG Maker 2000/2003) or mkxp (for RPG Maker XP): the game's own
data (`Data/` folder or `Data.wolf` archive) is read and interpreted by our engine. The original
`Game.exe` is never executed.

### 1.1 Non-goals

- **No emulation or compatibility layers.** No Winlator, Wine, Box64, x86 translation, or
  DirectX/DXLib shims.
- **No per-game porting.** We do not modify, repackage, or recompile individual games. Any game
  that follows the Wolf RPG data format should work without game-specific code.
- **No bundled commercial content.** The app ships with no games, no copyrighted assets, and no
  proprietary fonts. Users supply games they own.
- **No editor.** Playing games only; WOLF RPG Editor remains the authoring tool.
- **No WOLF RPG Editor 3.x before 1.0.** v1 targets 2.x games; 3.x is post-1.0.
- **No iOS in v1.** Architecture should not preclude it (keep platform code isolated).

## 2. Users and use cases

| User | Need |
|---|---|
| Player | Copy a Wolf RPG game folder to the phone, pick it in the launcher, play with touch or a gamepad, save and resume. |
| Free-game fan | Manage a library of many games, see titles/icons, continue where they left off. |
| Game author | Verify their game runs on Android; get a clear report of unsupported commands. |
| Contributor | Run the engine on desktop, reproduce bugs with a small test game, add a missing event command with a test. |

## 3. Functional requirements

Priority: **P0** = required for first public beta, **P1** = required for 1.0, **P2** = later.

### 3.1 Launcher

| ID | Requirement | Pri |
|---|---|---|
| L-1 | Add a game by picking a folder through the Storage Access Framework (SAF). No `MANAGE_EXTERNAL_STORAGE`. | P0 |
| L-2 | Detect a valid game: `Game.exe` sibling optional; require `Data/` with `BasicData/Game.dat` **or** `Data.wolf` / split `.wolf` archives. | P0 |
| L-3 | Game library list: title (from `Game.dat`), folder name, last-played time, detected engine version. 3.x games are detected and flagged "not yet supported". | P0 |
| L-4 | Launch, delete-from-library (never deletes user files without explicit confirm), open save folder. | P0 |
| L-5 | Per-game settings: scaling mode, text encoding override, virtual pad layout, audio volume, MIDI soundfont. | P1 |
| L-6 | Import a `.zip` of a game into app-private storage (for users who cannot use SAF well). | P1 |
| L-7 | Compatibility report per game: list of unsupported commands/features hit during play, shareable as text. | P1 |
| L-8 | Thumbnail/icon from game assets (title screen image or icon). | P2 |

### 3.2 Game data and formats

| ID | Requirement | Pri |
|---|---|---|
| F-1 | Parse unpacked `Data/` trees: `BasicData/Game.dat`, `CommonEvent.dat`, `DataBase.project/.dat`, `CDataBase.project/.dat`, `SysDataBase.project/.dat`, `TileSetData.dat`, `MapTree.dat`, `MapTreeOpenStatus.dat`, `MapData/*.mps`. | P0 |
| F-2 | Read `.wolf` archives (standard encryption used by the editor for released games), including per-folder archives (`BasicData.wolf`, `MapData.wolf`, `Picture.wolf`, …) and single `Data.wolf`. | P0 |
| F-3 | Support Wolf RPG Editor 2.x (2.10 – 2.2x) data format. | P0 |
| F-4 | Support Wolf RPG Editor 3.x data format, including the UTF-8 variant. | P2 (post-1.0) |
| F-5 | Text decoding per editor edition: Shift-JIS (CP932, Japanese), CP949 (Korean) and Windows-1252 (English), both to be verified with fixtures, with per-game override. UTF-8 (3.x) post-1.0. | P0 |
| F-6 | Case-insensitive, backslash-tolerant asset path resolution (Windows-authored games on a case-sensitive FS). Archive contents take precedence per editor rules; loose files override when the editor would. | P0 |
| F-7 | Pro-edition protected archives: supported **only with a key the user supplies** (per-game setting). We do not ship key-cracking. See §7. | P1 |
| F-8 | Support WOLF RPG Editor 1.x data (and 2.0x before 2.10). Per WodiLib the layouts match 2.x except: common events without the return-value section, fewer or older event commands, no "dependent" tile passability flag, older archive generations. Needs a 1.x file to verify with. | P2 (post-1.0) |

### 3.3 Runtime (engine)

| ID | Requirement | Pri |
|---|---|---|
| R-1 | Event interpreter for map events and common events, including pages, conditions, parallel/autorun/touch/confirm triggers, call-by-number and call-by-name, arguments and return values. | P0 |
| R-2 | Variable system: normal variables, self variables, string variables, reserved system variables/strings, and the **variable operation** command's full operand encoding (DB references, map/event coordinates, random, pointer-style references, calculated indices). | P0 |
| R-3 | Databases: user DB, variable (changeable) DB, system DB; read and write through event commands. | P0 |
| R-4 | Message window and choices with control codes (`\c[]`, `\f[]`, `\s[]`, `\v[]`, `\self[]`, `\cdb[]`, `\udb[]`, `\sys[]`, `\r[]` ruby, `\E`, `\i[]`, `\-[]`, `\ax[]`, `\ay[]`, wait/speed codes, etc.). | P0 |
| R-5 | Map rendering: tile layers (3), autotiles, tileset passability/priority, events with character graphics (standard and 8-direction sheets), scrolling, looping maps. | P0 |
| R-6 | Pictures: show/move/erase, anchor, blend modes, zoom, rotation, color tone, opacity, string pictures, window-skin pictures, picture numbering and draw order. | P0 |
| R-7 | Screen effects: fade, flash, shake, color tone, transitions (including image transitions). | P1 |
| R-8 | Movement routes, collision, jump, through, speed/frequency, player and follower (party) movement. | P0 |
| R-9 | Built-in default systems that ship as common events in sample-game base data (battle, menu) must run purely through the interpreter — no hardcoded battle system. | P0 |
| R-10 | Save/load: own versioned save format that round-trips all game state (P0), plus read/write of the editor's `Save/SaveXX.sav` format so saves move between PC and phone (P1). | P0 / P1 |
| R-11 | Supported internal resolutions: 320×240, 640×480, 800×600. 3.x HD modes post-1.0. | P0 |
| R-12 | Timing at the game's configured frame rate (60 FPS logical) independent of display refresh. | P0 |
| R-13 | Unknown/unsupported commands log once, add to compat report, and continue (never crash the game). | P0 |
| R-14 | Game-side file I/O commands (text file read, "file existence" checks) sandboxed to the game folder. | P1 |
| R-15 | Mouse/touch input commands mapped to touch coordinates. | P1 |
| R-16 | Debug overlay: FPS, current map/event/line, variable inspector (dev builds). | P1 |

### 3.4 Graphics

| ID | Requirement | Pri |
|---|---|---|
| G-1 | Image formats: PNG, BMP (incl. 8-bit palettized), JPEG; transparency rules as the editor applies them (color key for BMP where applicable). | P0 |
| G-2 | GPU rendering via `wgpu` (Vulkan, fallback GLES 3). | P0 |
| G-3 | Scaling: integer, aspect-fit, stretch; nearest and smooth filtering. | P0 |
| G-4 | Font rendering with Japanese glyph coverage; user can supply their own font; default bundled font must be freely licensed (e.g. a Noto/M+ family). Game-supplied fonts in the game folder are honored. | P0 |
| G-5 | Effects pipeline: blend modes (normal/add/subtract/multiply), color tone, picture rotation/zoom without visible seams. | P0 |

### 3.5 Audio

| ID | Requirement | Pri |
|---|---|---|
| A-1 | BGM/BGS/SE playback: OGG Vorbis, WAV, MP3. | P0 |
| A-2 | Loop points (`LOOPSTART`/`LOOPLENGTH` tags and editor loop settings), volume, pitch/tempo, pan, fade-in/out. | P0 |
| A-3 | MIDI playback via software synth with a user-selectable SF2 soundfont; a small freely licensed default soundfont. | P1 |
| A-4 | Low-latency output (Oboe/AAudio), correct pause/resume on app background. | P0 |

### 3.6 Input

| ID | Requirement | Pri |
|---|---|---|
| I-1 | Virtual on-screen pad: D-pad, Confirm, Cancel, Shift/Sub, with configurable layout and opacity. | P0 |
| I-2 | Physical gamepad (Android `InputDevice`) and Bluetooth keyboard mapping. | P0 |
| I-3 | Direct touch passthrough for games using mouse input. | P1 |
| I-4 | Fast-forward (hold) and text skip toggles. | P1 |

### 3.7 Platform / lifecycle

| ID | Requirement | Pri |
|---|---|---|
| P-1 | minSdk 26 (Android 8.0), targetSdk = current Play requirement. arm64-v8a required; armeabi-v7a and x86_64 optional. | P0 |
| P-2 | Survive pause/resume, rotation, surface loss without losing game state. | P0 |
| P-3 | Auto-suspend-save ("quick resume" snapshot) when backgrounded. | P1 |
| P-4 | Landscape by default; portrait with pad below the game view. | P1 |

## 4. Non-functional requirements

| ID | Requirement |
|---|---|
| N-1 **Performance** | Stable 60 FPS on a mid-range 2021 device (Snapdragon 7-series / Dimensity 900 class) for typical 640×480 games. Frame time budget: interpreter ≤ 4 ms, render ≤ 8 ms. |
| N-2 **Startup** | Game launch to title screen ≤ 3 s for a 200 MB game on that device (lazy asset loading, no full-archive decompression up front). |
| N-3 **Memory** | ≤ 512 MB RSS for typical games; texture cache with LRU eviction. |
| N-4 **Robustness** | No panics cross the FFI boundary. Malformed data yields an error screen, never a crash. Parsers are fuzzed. |
| N-5 **Determinism** | Interpreter is deterministic given inputs and RNG seed — enables replay-based regression tests. |
| N-6 **Portability** | Engine crates are platform-agnostic and run on Windows/Linux/macOS desktop for development. Platform code lives only in the Android and desktop host crates. |
| N-7 **Binary size** | APK ≤ 25 MB per ABI excluding the optional soundfont. |
| N-8 **Privacy** | No network permission in v1. No telemetry. |
| N-9 **Accessibility** | Scalable launcher UI text; adjustable virtual pad size. |
| N-10 **Distribution** | GitHub only. No Play Store. No public release until explicitly decided. |

## 5. Technical architecture

### 5.1 Language split

- **Rust** for everything that is engine: formats, archive, interpreter, rendering, audio, text,
  input mapping, save system, and the Android native entry point.
- **Kotlin + Jetpack Compose** for the launcher shell only: library screen, per-game settings, SAF
  folder picker and `ContentResolver`/`DocumentFile` access. Kotlin talks to Rust through a narrow
  JNI surface. No engine logic in Kotlin.

### 5.2 Cargo workspace

```
crates/
  wolf-formats/    # Pure parsers for .dat/.project/.mps/Game.dat. No I/O beyond &[u8]/Read.
  wolf-archive/    # .wolf archive reading + decryption; virtual file system (VFS) over folder+archives.
  wolf-text/       # Encoding (Shift-JIS/UTF-8), control-code parser, text layout.
  wolf-vm/         # Event interpreter, variables, DBs, game state. No graphics/audio deps.
  wolf-render/     # wgpu renderer: tilemap, sprites, pictures, windows, effects.
  wolf-audio/      # Mixer, decoders, loop handling, MIDI synth.
  wolf-runtime/    # Glues vm + render + audio + input; frame loop; save/load.
  wolf-cli/        # Desktop tools: dump/inspect data, extract archives, list commands used.
  wolf-desktop/    # Desktop host (winit) for development and testing.
  wolf-android/    # cdylib: android-activity entry, JNI bridge, lifecycle, SAF-backed VFS.
android/           # Gradle project: Kotlin launcher shell, packaging.
tests/fixtures/    # Small test games authored by the project (never commercial games).
```

Dependency direction: `formats ← archive ← vm ← runtime ← {desktop, android}`; `render`, `audio`,
`text` depend on nothing engine-specific above them. `wolf-vm` must never depend on `wgpu` or audio
crates.

### 5.3 Candidate crates (to be confirmed in M0)

| Concern | Candidate |
|---|---|
| Android glue | `android-activity` (GameActivity), `jni`, `ndk` |
| Windowing (desktop) | `winit` |
| Graphics | `wgpu` |
| Audio output | `oboe` (Android) / `cpal` (desktop) |
| Decoding | `symphonia` (MP3/WAV/OGG) or `lewton` (OGG) |
| MIDI | `rustysynth` (pure-Rust SF2 synth) |
| Text encoding | `encoding_rs` |
| Font rasterization | `fontdue` or `swash` |
| Images | `image` (png, bmp, jpeg features only) |
| Errors | `thiserror` (libs), `anyhow` (bins) |
| Logging | `log` + `android_logger` / `env_logger` |
| Testing | `insta` (snapshots), `proptest`, `cargo-fuzz` |
| Build | `cargo-ndk` invoked from Gradle |

## 6. Quality and testing

- **Fixture games**: small purpose-built games made in WOLF RPG Editor by the project, one per
  feature area (variables, messages, pictures, movement, DB ops, save/load). Stored in
  `tests/fixtures/` both unpacked and archived.
- **Parser tests**: round-trip/snapshot tests per file type and editor version.
- **Interpreter tests**: headless runs of fixture games with scripted input, asserting variable
  state and/or rendered-frame hashes (`insta` snapshots).
- **Fuzzing**: `cargo-fuzz` targets for every parser and the archive reader.
- **Compatibility matrix**: `docs/COMPATIBILITY.md` lists tested games (by public name only, played
  from user-owned copies) with status: Unplayable / Boots / Playable / Perfect.
- **CI**: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`, Android
  `assembleDebug` for arm64.

## 7. Legal and licensing constraints

- Clean-room reimplementation from observable behavior, public documentation, and
  community-documented file formats. Do not decompile or copy code from `Game.exe`, DXLib-based
  runtime binaries, or the editor. Open-source community projects may be read as format
  references when their license allows it; their code is never copied, and every detail is
  verified against project-authored fixtures (see [formats/references.md](formats/references.md)).
- Never commit commercial or third-party game data to the repository, including in tests.
- Decrypting standard `.wolf` archives is required to read the user's own game data. **Pro-edition
  protection keys are not cracked or brute-forced**; protected games work only with a key the user
  provides.
- Bundled assets (font, soundfont, UI icons) must be under licenses compatible with the project
  license (e.g. OFL, CC0, MIT).
- Project license: MIT.
- "WOLF RPG Editor" is the name of the authoring tool by SmokingWOLF; use it descriptively only.
  The app's name and branding must not suggest it is official.

## 8. Decisions (2026-12-27)

1. **License:** MIT.
2. **Launcher UI:** Kotlin + Jetpack Compose shell; engine stays in Rust.
3. **PC save compatibility:** Yes — read and write the editor's `SaveXX.sav` format (R-10 P1).
4. **Pro-protected games:** Supported only with a key the user supplies. No key cracking.
5. **Editor versions:** 2.x only through 1.0. 3.x (including the UTF-8 variant and HD resolutions)
   and 1.x (F-8) are post-1.0. Keep 3.x in mind in data models, but do not implement it.
6. **Distribution:** GitHub only. No public release planned yet; releases stay private/internal
   until decided otherwise.
