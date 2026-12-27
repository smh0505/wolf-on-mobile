# Commits and Versioning

## 1. Commit messages

We use [Conventional Commits 1.0](https://www.conventionalcommits.org/).

```
<type>(<scope>): <subject>

<body>

<footer>
```

### 1.1 Type

| Type | Use for |
|---|---|
| `feat` | New user-visible behavior: new event command, format support, launcher feature. |
| `fix` | Bug fix: wrong behavior compared to the PC runtime, crash, wrong rendering. |
| `compat` | Change made to match a specific editor/runtime quirk (behaves like PC, even if odd). |
| `perf` | Performance change with no behavior change. |
| `refactor` | Code change with no behavior change. |
| `test` | Tests, fixtures, snapshots only. |
| `docs` | Documentation only, including `docs/formats/`. |
| `build` | Cargo, Gradle, cargo-ndk, toolchain, dependencies. |
| `ci` | CI configuration. |
| `chore` | Anything else (repo housekeeping, `.gitignore`). |
| `revert` | Reverting a previous commit (`revert: <original subject>`). |

### 1.2 Scope

Use the crate or area name without the `wolf-` prefix. One scope per commit; if a change truly spans
many areas, omit the scope.

| Scope | Area |
|---|---|
| `formats` | `crates/wolf-formats` |
| `archive` | `crates/wolf-archive` (incl. VFS) |
| `text` | `crates/wolf-text` |
| `vm` | `crates/wolf-vm` |
| `render` | `crates/wolf-render` |
| `audio` | `crates/wolf-audio` |
| `runtime` | `crates/wolf-runtime` |
| `save` | save/load, own format and PC `.sav` compatibility |
| `cli` | `crates/wolf-cli` |
| `desktop` | `crates/wolf-desktop` |
| `android` | `crates/wolf-android` and native glue |
| `launcher` | Kotlin/Compose launcher in `android/` |
| `fixtures` | `tests/fixtures/` |
| `deps` | dependency bumps (with `build`) |

### 1.3 Subject and body

- Subject: imperative mood, lowercase start, no trailing period, ≤ 72 characters.
  `feat(vm): support call common event by name` — not `Added calling CE by name.`
- Name Wolf RPG concepts with editor terminology (common event, self variable, user DB, picture).
- Body (optional, wrap at 72): **why** the change is needed and how it was verified, e.g. which
  fixture or editor version the behavior was checked against.
- Event command work references the command code: `feat(vm): implement picture move (cmd 150)`.

### 1.4 Footer

- `Refs: #12`, `Closes: #12` for issues.
- `BREAKING CHANGE: <description>` (or `!` after type/scope: `feat(save)!: ...`) when the change:
  - invalidates existing saves made by our own format,
  - changes the JNI surface between Kotlin and Rust,
  - changes a public API of a library crate used by another crate in a non-additive way
    (only once at 1.0; before 1.0, internal crate APIs may change freely without this footer),
  - drops support for a previously working game feature or Android version.
- Commits made with Claude Code end with the trailer:
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`

### 1.5 Commit hygiene

- One logical change per commit. Formatting-only changes go in their own commit.
- Every commit on `main` builds and passes `cargo test --workspace`.
- A parser or command change and its `docs/formats/` update go in the **same** commit.
- Never commit third-party game data, signing keys, `local.properties`, or generated `jniLibs`.
- Do not commit with `--no-verify`.

### 1.6 Examples

```
feat(formats): parse 2.x CommonEvent.dat

Decodes common event headers, argument names and command lists.
Verified against fixture `ce-basic` made in editor 2.225.
```

```
compat(vm): wrap variable addition at i32 bounds

PC runtime wraps instead of saturating (checked with fixture
`var-overflow`). Matches 2.225 behavior.
```

```
feat(save)!: add picture tone to save state

BREAKING CHANGE: own save format v3; v2 saves are migrated on load,
v1 saves are no longer readable.
```

## 2. Branches and merging

- `main` is always releasable to an internal build. No direct pushes once a remote exists, except
  by the maintainer for docs/chores.
- Work on short-lived branches: `<type>/<short-name>`, e.g. `feat/ce-call-by-name`,
  `fix/autotile-seams`, `docs/mps-format`.
- Merge by **rebase or squash**; keep history linear. A squash commit message follows §1.
- Milestone work may use `milestone/m4-interpreter` as an integration branch if needed.

## 3. Versioning

### 3.1 Scheme

[Semantic Versioning 2.0](https://semver.org/): `MAJOR.MINOR.PATCH[-PRERELEASE]`.

- **One version for the whole project.** All Cargo crates (`[workspace.package] version`) and the
  Android app share it. Crates are not published to crates.io.
- **Before 1.0 (`0.y.z`)**: the minor number tracks milestones.
  - `0.N.0` is tagged when milestone **MN** meets its exit criteria (M1 → `0.1.0`, …, M10 → `0.10.0`).
  - `0.N.z` patch releases: fixes and small additions on top of that milestone.
  - Breaking changes are allowed in any `0.y` minor bump.
- **`1.0.0`**: all P0 + P1 requirements met for 2.x games (end of M10 + hardening).
- **After 1.0**:
  - MAJOR: breaking change per §1.4 that cannot be migrated (e.g. old own-format saves
    unreadable), or dropped Android version support.
  - MINOR: new features, e.g. 3.x support, new commands, launcher features.
  - PATCH: fixes and compatibility fixes only.

### 3.2 Pre-releases

- `-alpha.N`: internal test builds during a milestone (`0.5.0-alpha.1`).
- `-beta.N`: feature-complete candidate for a milestone or 1.0.
- `-rc.N`: release candidate, only before `1.0.0` and later majors.

### 3.3 Android version code

`versionName` = the SemVer string. `versionCode` must strictly increase and is derived from it:

```
versionCode = MAJOR * 10_000_000 + MINOR * 100_000 + PATCH * 1_000 + STAGE * 100 + N

STAGE: alpha = 1, beta = 3, rc = 5, final = 9
N:     pre-release number (0 for final), 0–99
```

Example: `0.5.0-alpha.2` → `0 + 500_000 + 0 + 100 + 2 = 500102`; `0.5.0` → `500900`.
Gradle reads the version from the workspace `Cargo.toml` so there is one source of truth.

### 3.4 Other versioned artifacts

These have their own integer versions, independent of the app version:

| Artifact | Where | Rule |
|---|---|---|
| Own save format | `wolf-runtime` save header | Bump on any layout change; keep a migration from at least the previous version. Breaking → see §1.4. |
| JNI bridge | constant shared by Kotlin and Rust | Bump on any signature change; Kotlin checks it at startup and refuses to run on mismatch. |
| Compat report format | report header | Bump when fields change. |

Supported Wolf RPG Editor versions (2.x now, 3.x post-1.0) are a feature set, not part of our version
number; list them in the release notes.

## 4. Releases

1. All milestone exit criteria met (for `0.N.0`), CI green.
2. Update `CHANGELOG.md`: move items from `Unreleased` into the new version section.
3. Bump `[workspace.package] version` in `Cargo.toml`.
4. Commit: `chore(release): v0.N.0`.
5. Annotated tag: `git tag -a v0.N.0 -m "v0.N.0"`.
6. Build the signed release APK; attach to a **draft or private** GitHub release. No public release
   until explicitly decided (see REQUIREMENTS §8).

### 4.1 Changelog

`CHANGELOG.md` follows [Keep a Changelog](https://keepachangelog.com/) with sections
`Added / Changed / Fixed / Compatibility / Removed / Security`. Written for players and game
authors, not developers: describe behavior, not code. Update `Unreleased` in the same commit as a
user-visible change (`feat`, `fix`, `compat`, breaking changes).
