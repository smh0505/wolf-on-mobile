# Wolf on Mobile

A native Android player for games made with **WOLF RPG Editor**, written in Rust.

Wolf on Mobile reads a game's own data — the `Data/` folder or `.wolf` archives — and runs it with
a clean-room reimplementation of the Wolf RPG runtime, in the same spirit as EasyRPG Player for
RPG Maker 2000/2003. The original `Game.exe` is never executed.

- **No emulation** — no Wine, Winlator, Box64, or x86 translation.
- **No per-game ports** — any game in the supported format should run unmodified.
- **No bundled games** — bring games you own.

> **Status: M1 (data formats) in progress.** M0 (app skeleton) is done; no game is playable yet.
> Initial target is WOLF RPG Editor **2.x** games; 3.x support is planned after 1.0. There is no
> public release.

## Planned features

- Game library: add game folders via the Android file picker, see titles and last played.
- Wolf RPG 2.x data and `.wolf` archive support (Pro-protected games with a user-supplied key).
- Full event interpreter: common events, variables, databases, pictures, messages, movement.
  Built-in battle and menu systems run as the game's own common events.
- GPU rendering (`wgpu`), OGG/WAV/MP3 audio with loop points, MIDI via SoundFont.
- Touch virtual pad, gamepad and keyboard support.
- Saves compatible with the PC runtime's `SaveXX.sav`, so progress moves between PC and phone.

See [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md) for the full list.

## Architecture

| Part | Language | Role |
|---|---|---|
| `crates/wolf-formats` | Rust | Parsers for `.mps` maps, databases (`.project`/`.dat`) and common events; `Game.dat` and others to come |
| `crates/wolf-archive` | Rust | `.wolf` archive reading, virtual file system |
| `crates/wolf-text` | Rust | Text decoding (Shift-JIS, CP949, Windows-1252); control codes and layout to come |
| `crates/wolf-vm` | Rust | Event interpreter and game state (headless, deterministic) |
| `crates/wolf-render` | Rust | `wgpu` renderer |
| `crates/wolf-audio` | Rust | Mixer, decoders, MIDI synth |
| `crates/wolf-runtime` | Rust | Frame loop, save/load |
| `crates/wolf-cli` | Rust | Developer tools: `dump` data files as JSON, `commands` histogram; archive extraction to come |
| `crates/wolf-desktop` | Rust | Desktop host for development |
| `crates/wolf-android` | Rust | Android native entry point and JNI bridge |
| `android/` | Kotlin | Jetpack Compose launcher shell |

## Building

> Builds and launches, but plays no games yet.

Prerequisites: Rust (pinned by `rust-toolchain.toml`, which also installs the Android targets),
Android SDK with NDK 30.0.16248370 (Android Studio → SDK Manager → SDK Tools), `cargo-ndk`,
JDK 17 or newer.

Gradle finds the SDK through the `ANDROID_HOME` environment variable, or through
`android/local.properties` (`sdk.dir=...`, never committed; Android Studio writes it when it opens
the project). Open a new terminal after setting `ANDROID_HOME`.

```sh
# Desktop (development)
cargo build --workspace
cargo test --workspace
cargo run -p wolf-desktop -- <path-to-game-folder>

# Inspect game data
cargo run -p wolf-cli -- dump <game>/Data/MapData/Map000.mps   # --encoding cp949|cp1252|utf8, --tiles
cargo run -p wolf-cli -- commands <game>                       # --json

# Android (Gradle runs cargo-ndk itself; cargo must be on PATH)
cargo install cargo-ndk
cd android && ./gradlew assembleDebug
# x86_64 emulator: also build the x86_64 library
./gradlew assembleDebug -Pwolf.abis=arm64-v8a,x86_64
```

The app version comes from `[workspace.package]` in `Cargo.toml`.

## Roadmap

Milestones M0–M10 lead to 1.0 (2.x games fully supported). Pre-1.0 versions follow milestones:
`0.N.0` = milestone N complete. Details: [docs/MILESTONES.md](docs/MILESTONES.md); current work:
[docs/M1_BACKLOG.md](docs/M1_BACKLOG.md).

## Contributing

- Where things are: [docs/](docs/README.md) (requirements, roadmap, backlog, formats),
  [crates/](crates/README.md), [android/](android/README.md),
  [tests/fixtures/](tests/fixtures/README.md) (test games)
- Commit and versioning rules: [docs/COMMITS_AND_VERSIONING.md](docs/COMMITS_AND_VERSIONING.md)
- Changes: [CHANGELOG.md](CHANGELOG.md)
- Never commit game data the project did not create. Test games live in `tests/fixtures/` and are
  made with WOLF RPG Editor by the project.
- Clean room: no decompiled or copied code from the official runtime or editor. Format notes live
  in [docs/formats/](docs/formats/); open-source community projects are used only as references,
  see [docs/formats/references.md](docs/formats/references.md).

## AI-generated content

Most of this repository, including code, documentation and test tooling, was written with the help
of AI coding assistants (Anthropic's Claude, via Claude Code) under the direction and review of the
maintainer. Test fixtures are made by hand in WOLF RPG Editor. Commits written with AI assistance
carry a `Co-Authored-By` trailer naming the model. Report problems through GitHub issues as usual.

## License

[MIT](LICENSE)

## Disclaimer

WOLF RPG Editor is developed by SmokingWOLF. This project is an independent, unofficial
reimplementation and is not affiliated with or endorsed by the WOLF RPG Editor developers.
Games played with it remain the property of their authors.
