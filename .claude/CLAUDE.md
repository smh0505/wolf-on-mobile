# CLAUDE.md

Guidance for Claude Code working in this repository. Lives in `.claude/` (auto-loaded by Claude Code); paths below are relative to the repo root unless they are links.

## What this project is

A native Android player/launcher for games made with WOLF RPG Editor. It is a **clean-room
reimplementation of the Wolf RPG runtime in Rust** that reads a game's `Data/` folder or `.wolf`
archives and runs it — like EasyRPG Player does for RPG Maker 2000/2003.

- Requirements: [docs/REQUIREMENTS.md](../docs/REQUIREMENTS.md)
- Roadmap: [docs/MILESTONES.md](../docs/MILESTONES.md); current milestone backlog:
  [docs/M1_BACKLOG.md](../docs/M1_BACKLOG.md)
- License: MIT. Distribution: GitHub only, no public release yet.
- Launcher UI: Kotlin + Jetpack Compose (thin shell, no engine logic). Engine: Rust.

## Hard rules

1. **No emulation.** Never add Wine, Winlator, Box64, x86 translation, or any attempt to run
   `Game.exe` or DXLib. If a feature seems to need it, reimplement the behavior instead.
2. **No per-game hacks.** No code keyed on a game's title, hash, or file names. Fix the general
   engine behavior. If a game relies on an editor quirk, emulate the quirk generically and document
   it.
3. **Never commit game data** that the project did not author — not in tests, fixtures, docs, or
   examples. Fixtures live in `tests/fixtures/` and are made in WOLF RPG Editor by the project.
   Follow the tier policy in [tests/fixtures/README.md](../tests/fixtures/README.md): synthetic or
   authored-only content is committed with a `PROVENANCE.md`; editor base data, bundled assets and
   real games stay local and their tests skip when absent.
4. **Clean room.** Do not decompile, disassemble, or paste code from `Game.exe`, the editor, or
   leaked sources. Format knowledge comes from observed behavior, our own fixture files, and
   publicly documented community format notes; cite the source in a comment when a non-obvious
   format detail is implemented. Community projects are references only: check the license first
   (no license = do not read the code), never copy code, cite them in `docs/formats/`, and verify
   every fact against our own fixtures. Vetted list: [docs/formats/references.md](../docs/formats/references.md).
5. **No key cracking.** Do not implement brute-force or recovery of Pro-edition protection keys.
   Protected archives open only with a key the user enters.
6. **No panics across FFI.** Every `extern "C"`/JNI entry point wraps its body in
   `std::panic::catch_unwind` and converts errors to a result code or Java exception.
7. **No network access** in the app (no `INTERNET` permission) unless requirements change.
8. **2.x only until 1.0.** Target WOLF RPG Editor 2.x games. Do not implement 3.x features yet;
   detect 3.x data and report it as unsupported. Keep types open to 3.x (e.g. encoding is a
   parameter, not hardcoded Shift-JIS).

## Repository layout

```
crates/
  wolf-formats/   pure parsers (&[u8] in, typed structs out); no file system, no graphics
  wolf-archive/   .wolf reading/decryption + VFS (loose files layered over archives)
  wolf-text/      Shift-JIS/UTF-8 decoding, control-code parsing, text layout
  wolf-vm/        interpreter, variables, DBs, game state — no wgpu/audio deps, deterministic
  wolf-render/    wgpu renderer
  wolf-audio/     mixer, decoders, loops, MIDI synth
  wolf-runtime/   frame loop gluing vm + render + audio + input; save/load
  wolf-cli/       desktop dev tools (dump, extract, command histogram)
  wolf-desktop/   winit host — primary development target
  wolf-android/   cdylib: android-activity entry, JNI bridge, SAF VFS
android/          Gradle project, minimal Kotlin launcher shell
tests/fixtures/   project-authored test games (unpacked + archived)
docs/             requirements, milestones, format notes, compatibility list
```

Dependency direction is one-way: `formats ← archive ← vm ← runtime ← {desktop, android}`.
`wolf-vm` must stay headless: it emits draw/audio *commands* or state that `wolf-runtime`
translates. Do not add platform or GPU dependencies to `wolf-formats`, `wolf-archive`,
`wolf-text`, or `wolf-vm`.

## Commands

```sh
# Desktop (primary dev loop)
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo run -p wolf-desktop -- <path-to-game-folder>
cargo run -p wolf-cli -- dump <file>          # inspect a data file as JSON (--encoding, --tiles)
cargo run -p wolf-cli -- commands <game-dir>  # histogram of event command codes (--json)

# Snapshot tests
cargo insta test --review

# Fuzzing (nightly)
cargo +nightly fuzz run <target>

# Android
cargo ndk -t arm64-v8a -P 26 build -p wolf-android  # check only; -P 26 = minSdk (AAudio needs it)
cd android && ./gradlew assembleDebug        # Gradle also invokes cargo-ndk (per-variant task)
./gradlew assembleDebug -Pwolf.abis=arm64-v8a,x86_64  # x86_64 emulator: arm64 under the
                                              # emulator's ARM translation fails JVM attach
adb logcat -s wolf:*                          # engine logs
```

The host machine is Windows; the Bash tool runs Git Bash. Use `./gradlew` from Bash or
`.\gradlew.bat` from PowerShell.

## Development workflow

- **Desktop first.** Implement and test engine features on `wolf-desktop`; only touch
  `wolf-android` for platform concerns (lifecycle, input, SAF, audio backend).
- **Test with fixtures.** A new event command or format feature lands with: a fixture game (or an
  addition to one) exercising it, and a headless test asserting resulting VM state or a frame
  snapshot.
- **Open questions.** Track every format question in the current milestone backlog with a
  status tag (open / partial / reference) and sub-bullets, newest last, naming the source
  (`Verified (<fixture>)`, `Reference (<project>)`, `Seen (...)`, `Next:`). When a fixture
  solves one, put the answer in `docs/formats/`, list it in the fixture's `NOTES.md`, and move
  the bullet to the backlog's "Resolved" section. The backlog is the only place a question's
  status lives: one bullet per question (extend an existing one, never add a duplicate); format
  docs only link to it, and a fixture's `NOTES.md` lists the questions it raised under "Raised
  here", one linked line each. Backlog sections link the `NOTES.md` and `PROVENANCE.md` of the
  fixtures they draw on. Rules: [docs/M1_BACKLOG.md](../docs/M1_BACKLOG.md).
- **Unknown commands.** Decoding must never fail on an unknown command code: keep it as
  `Command::Unknown` with raw ints/strings. At runtime, log once and record it in the compat report.
- **Determinism.** No wall-clock time, `HashMap` iteration order, or thread scheduling may affect
  VM behavior. RNG is a seeded PRNG owned by the game state.
- **Lazy I/O.** Do not decompress or load whole archives up front; load assets on demand and cache.
- **Paths.** All game asset lookups go through the VFS, which is case-insensitive and accepts both
  `\` and `/`. Never use `std::fs` directly in engine crates.

## Code conventions

- Rust stable, edition 2021, toolchain pinned in `rust-toolchain.toml`.
- Libraries use `thiserror`; binaries use `anyhow`. No `unwrap()`/`expect()` on data derived from
  game files — malformed data returns an error.
- `unsafe` only in `wolf-android` FFI and where a crate requires it; each block gets a
  `// SAFETY:` comment.
- Logging through `log` macros; no `println!` in library crates.
- Name things after Wolf RPG concepts (common event, self variable, user DB, picture number) so code
  maps to editor terminology. Keep Japanese terms in doc comments where it helps
  (e.g. `/// 可変DB (variable database)`).
- Integer types: Wolf RPG variables are `i32`; use explicit wrapping/saturating ops matching editor
  behavior and document which one.
- Public items in `wolf-formats` and `wolf-vm` have doc comments explaining the on-disk or runtime
  semantics.

## Format notes

Record every reverse-engineered format detail in `docs/formats/` (one file per format: `mps.md`,
`dat-project.md`, `wolf-archive.md`, `commands.md`, …) with the editor version(s) it was verified
against. Update the doc in the same change as the parser.

## Commits and versions

Full rules: [docs/COMMITS_AND_VERSIONING.md](../docs/COMMITS_AND_VERSIONING.md). Essentials:

- Conventional Commits: `<type>(<scope>): <subject>`. Types: `feat fix compat perf refactor test
  docs build ci chore revert`. Scope = crate name without `wolf-` (`vm`, `formats`, `render`, …),
  or `save`, `launcher`, `fixtures`.
- Subject imperative, lowercase, ≤ 72 chars, no period. Body says why and how it was verified.
- `!` / `BREAKING CHANGE:` when own save format breaks, JNI surface changes, or support is dropped.
- One logical change per commit; every commit builds and passes tests; format docs in the same
  commit as the parser change.
- Only commit when the user asks. Branch names `<type>/<short-name>`; linear history.
- One SemVer for the whole workspace and the APK. Pre-1.0: `0.N.0` = milestone MN done.
  Android `versionCode` is derived from the version (formula in the rules doc).
- Update `CHANGELOG.md` `Unreleased` with every user-visible change.
- Releases: `chore(release): vX.Y.Z` commit + annotated tag; APK only as draft/private GitHub
  release.

### Git identity, signing and pushing

Remote: `github.com/smh0505/wolf-on-mobile` (public). Check these before every commit and push:

- **Author/committer email** must be the GitHub no-reply address
  `42821865+smh0505@users.noreply.github.com` (set in local and global git config). Never commit
  with another address; the old university address is dead and must not reappear.
- **Every commit is signed** (SSH key, `commit.gpgsign = true` in global config; the key is
  registered on GitHub as a signing key). Check with `git cat-file commit HEAD | grep gpgsig`.
  Unsigned commits show as "Unverified" on GitHub.
- **History rewrites drop signatures.** `git filter-branch`, `fast-export`/`fast-import` and
  similar tools strip them; re-sign afterwards (`git rebase --root --exec` with
  `git commit --amend --no-edit -S`, keeping `GIT_COMMITTER_DATE` from `%aI`).
- **The repository uses SHA-256 object format** (local and remote). SHA-1 clones or tools cannot
  push to it; suspect this first on hash-format errors.
- **Push only when the user asks.** Never force-push or rewrite pushed history without explicit
  confirmation; use `--force-with-lease`.

## Definition of done for a change

1. `cargo fmt`, `cargo clippy -D warnings`, `cargo test --workspace` pass.
2. New behavior covered by a fixture-based test.
3. Format/command docs in `docs/formats/` updated if relevant.
4. `CHANGELOG.md` updated if user-visible.
5. If it affects Android, it was built with `assembleDebug` (and run on device or emulator when the
   change touches lifecycle, input, or audio).
