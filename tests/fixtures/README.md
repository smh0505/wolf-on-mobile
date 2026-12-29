# Test fixtures

Test data for parsers, the archive reader and the interpreter. Every committed byte must be
something this project is allowed to redistribute: see the tiers below.

## Tiers

| Tier | What | In repo | Runs in CI |
|---|---|---|---|
| **Synthetic** | Byte sequences built in test code (parser edge cases, fuzz seeds) | yes, as code | yes |
| **Authored** | Small games made in WOLF RPG Editor 2.x containing only our own content | yes, here | yes |
| **Local** | Real games, the editor's bundled base data and assets | **never** | no: skipped when absent |

Prefer the lowest tier that can test the behavior: synthetic over authored, authored over local.

### Synthetic

Built with helpers in the crate's tests; no files needed. Use for every format edge case that does
not need the editor to prove it (truncated input, bad counts, unknown command codes, encodings).

### Authored

Made by the project in the editor, committed under `tests/fixtures/<name>/`.

- **Only our content.** Delete the editor's default common events, database entries, graphics and
  sounds that a new project copies in. Use images and sounds we made, or ones under CC0.
- **Never** commit `Game.exe`, the editor, runtime DLLs or anything else shipped with the editor.
- **Minimal.** One feature area per fixture; nothing the tests do not use.
- **Provenance required.** Every fixture has a `PROVENANCE.md` (template:
  [PROVENANCE.template.md](PROVENANCE.template.md)). No provenance entry for a file, no commit.

### Local

For behavior that cannot be tested without third-party data, e.g. the default battle and menu
systems (REQUIREMENTS R-9) or real-game compatibility runs (M10).

- Lives only in ignored folders: `/games/`, `/local-games/`, `/tools/wolf-editor/`.
- Tests find it through environment variables (convention: `WOLF_LOCAL_<WHAT>`, e.g.
  `WOLF_LOCAL_BASE_DATA=/path/to/Data`, `WOLF_LOCAL_GAME_DIR=/path/to/game` for a purchased
  game, see [docs/M1_BACKLOG.md](../../docs/M1_BACKLOG.md#real-game-check)) and **skip with a
  message** when unset, so fresh clones
  and CI still pass.
- Never copy local data, excerpts of it, or snapshots generated from it into the repo.
  Snapshot tests on local data keep their snapshots outside the repo too.

## Layout of an authored fixture

```
tests/fixtures/<name>/
  PROVENANCE.md      where every file came from (required)
  NOTES.md           editor version, what the fixture contains, values tests assert
  Data/              unpacked game data as the editor saves it
  archived/          the same game packed by the editor into .wolf archives
  reference.png      optional: screenshot from the PC runtime, for visual comparison
```

Names are short and feature-based: `m0-hello`, `var-ops`, `picture-blend`, `save-basic`.

## Checklist for a new authored fixture

1. Record the exact editor version (Help → version info).
2. Start a new project, then remove all default common events, database entries and bundled assets
   the tests do not need.
3. Build only the content the tests need, with our own or CC0 assets.
4. Save `Data/`, then make the packed distribution data into `archived/`.
5. Write `NOTES.md` with the values tests assert (map size, event positions, texts, variables),
   what the fixture established, and its open questions, tracked like the backlog's (status
   tag, sub-bullets with sources; see [docs/M1_BACKLOG.md](../../docs/M1_BACKLOG.md#open-questions)).
   Link the fixture's `NOTES.md` and `PROVENANCE.md` from the backlog sections it informs.
6. Write `PROVENANCE.md` covering every file.
7. Check that `Game.exe` and other editor files did not sneak into the folder.
