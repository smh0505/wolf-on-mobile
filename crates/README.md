# Crates

The Rust workspace. The engine is split so that parsing, game logic and platform code stay
apart: the core crates have no file system, GPU, audio or platform dependencies.

| Crate | Role | Status |
|---|---|---|
| [`wolf-formats`](wolf-formats) | Pure parsers: `&[u8]` in, typed structs out | maps, databases, common events and the raw command list; other files to come (M1) |
| [`wolf-text`](wolf-text) | Text decoding per editor edition; control codes and layout later | Shift-JIS, CP949, Windows-1252, UTF-8 decoding |
| [`wolf-archive`](wolf-archive) | `.wolf` archives and the virtual file system (case-insensitive, `\` or `/`) | stub (M2) |
| [`wolf-vm`](wolf-vm) | Headless, deterministic event interpreter and game state | stub |
| [`wolf-render`](wolf-render) | `wgpu` renderer, platform-agnostic | clears the screen (M0) |
| [`wolf-audio`](wolf-audio) | Mixer, OGG/WAV/MP3 decoding, loop points, MIDI | stub |
| [`wolf-runtime`](wolf-runtime) | Frame loop joining VM, renderer, audio and input; save/load | re-exports the renderer for the hosts |
| [`wolf-cli`](wolf-cli) | Developer tools: `dump` a data file as JSON, `commands` histogram | working for the implemented parsers |
| [`wolf-desktop`](wolf-desktop) | winit host, the primary development target | opens a 640×480 window |
| [`wolf-android`](wolf-android) | `cdylib` for Android: GameActivity entry point, JNI bridge | starts and renders (M0) |

Each crate's `src/lib.rs` (or `main.rs`) starts with a doc comment describing it in more detail.

## Dependencies

```
wolf-text ← wolf-formats ← wolf-archive
                        ↖ wolf-vm
wolf-formats, wolf-archive, wolf-text, wolf-vm, wolf-render, wolf-audio ← wolf-runtime
wolf-runtime ← wolf-desktop, wolf-android
wolf-formats, wolf-archive, wolf-text ← wolf-cli
```

Rules (from [.claude/CLAUDE.md](../.claude/CLAUDE.md)):

- Dependencies point one way, toward the hosts. Nothing depends on `wolf-runtime` except the hosts.
- `wolf-formats`, `wolf-archive`, `wolf-text` and `wolf-vm` get no platform or GPU
  dependencies. `wolf-vm` emits draw and audio commands or state; `wolf-runtime` translates them.
- Engine crates never use `std::fs`; asset lookups go through the VFS.
- Libraries use `thiserror`, binaries `anyhow`. No `unwrap()` / `expect()` on data from game
  files.
- `unsafe` only in `wolf-android` FFI, each block with a `// SAFETY:` comment. No panic may
  cross FFI.

## Tests

- Unit tests sit next to the code; integration tests in each crate's `tests/`.
- Fixture tests read the authored games in [tests/fixtures/](../tests/fixtures/README.md).
- Snapshots use `insta` (`cargo insta test --review`); parsers have `proptest` "never panics"
  tests.
- Tests on local data (the editor's sample game) skip unless `WOLF_LOCAL_SAMPLE_DATA` is set.
