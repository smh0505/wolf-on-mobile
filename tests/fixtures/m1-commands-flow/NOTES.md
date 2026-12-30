# m1-commands-flow

Flow commands, one map event per group: loops, labels, wait, editor-only commands, erase event,
exit event, reserve common event, return to title and end game. Made in the same working
project as `m1-database-2` (its data plus map events 12–19); only `Map000.mps` and the title in
`Game.dat` differ from it.

## Editor

- WOLF RPG Editor 2.2961, Japanese original (see `m0-hello/NOTES.md`).
- Created 2026-12-30. Game title `fixture-m1-commands-flow` (export dialog).
- `Game.dat` is re-scrambled on every save; never compare it byte for byte.
- Wait, wait for movement, exit event, comment-like commands, checkpoint, return to title and
  end game open no dialog: they are entries of the command window's flow section (shortcut
  `H`) and are inserted directly (stated by the author). Their only settings are the wait's
  frame count and the erase command's target event (dropdown) and fade time (フェード [n]
  フレーム, a number field).
- The author does not read Japanese; the editor's displayed command lines were not recorded.
- Event 18 was first saved as `ev_reverse` and renamed to `ev_reserve`; a later save added the
  second and third checkpoints.

## Content

Map events 12–19 on `Map000`, all triggered by the confirm key, one page each. Events 0–11 are
unchanged from `m1-database-2`. Commands as entered (stated by the author) and on disk; "ints"
are the values after the code, indentation shown by nesting.

### 12 `ev_loop` (9, 0): loops (170, 171, 176, 179, 498)

| # | Editor | On disk |
|---|---|---|
| 1 | loop | `170`, no ints |
| 2 | V0 += 1 | `121 2000000, 1, 0, 0x100` (indent 1) |
| 3 | if V0 ≥ 3: break loop | `111 1, 2000000, 3, 1`, `401 1`, `171`, `0`, `499` |
| 4 | if V0 = 1: continue loop | `111 1, 2000000, 1, 2`, `401 1`, `176`, `0`, `499` |
| 5 | message `loop` | `101` |
| 6 | end of the loop body | `0` (indent 1), then `498` (indent 0) |
| 7 | loop 4 times, message `n` | `179 4`, body, `0`, `498` |
| 8 | loop V1 times, message `m` | `179 2000001`, body, `0`, `498` |

### 13 `ev_label` (10, 0): labels (212, 213)

| # | Editor | On disk |
|---|---|---|
| 1 | label `L1` | `212`, string `L1` |
| 2 | V0 += 1 | `121 2000000, 1, 0, 0x100` |
| 3 | if V0 < 5: jump to label `L1` | `111 1, 2000000, 5, 4`, `401 1`, `213` with string `L1`, `0`, `499` |
| 4 | label `L2` (no jump to it) | `212`, string `L2` |

### 14 `ev_wait` (11, 0): wait and editor-only commands (180, 202, 103, 106, 107, 99)

| # | Editor | On disk |
|---|---|---|
| 1 | wait 30 frames | `180 30` |
| 2 | wait for movement | `202`, no ints |
| 3 | comment `note here` | `103`, string `note here` |
| 4 | debug text `dbg` | `106`, string `dbg` |
| 5 | clear debug text | `107`, no ints |
| 6–8 | checkpoint, three times | `99 0` each |

### 15 `ev_target` (12, 0)

Tile graphic 2, no commands: the target of the second erase.

### 16 `ev_erase` (13, 0): erase event (173)

| # | Editor | On disk |
|---|---|---|
| 1 | erase this event, fade 0 | `173 -2, 0` |
| 2 | erase event 15 (`ev_target`), fade 20 | `173 15, 20` |

### 17 `ev_exit` (14, 0): exit event (172)

Message `before`, exit event (`172`, no ints), message `after`.

### 18 `ev_reserve` (15, 0): reserve common event (211)

Reserve common event 0 `ce_args`: `211 500000, 0`. The editor greys out the argument fields
for a reserve (stated by the author), so no arguments can be passed.

### 19 `ev_system` (16, 0): return to title, end game (174, 175)

`174`, `175`, no ints. Never run by tests.

## What this fixture established

- Loop (170) and loop N times (179) have their body one indent deeper, ending with code `0`;
  loop end (498) follows at the loop's own indent. 179's int is the count: a constant or a
  variable reference (`2000001` = V1). 170 has no ints.
- Break loop (171), continue loop (176), exit event (172), wait for movement (202), clear debug
  text (107), return to title (174) and end game (175) have no ints.
- Label (212) and jump to label (213) keep the label name as their only string.
- Wait (180): one int, the frame count.
- Comment (103) and debug text (106): the text as the only string.
- Checkpoint (99): one int, `0` for every checkpoint; the file has no per-checkpoint number.
- Erase event (173): ints = target, fade frames; `-2` = this event, otherwise the map event ID.
- Reserve common event (211): ints = `500000 + id`, then `0`; no arguments.

## Raised here

Questions this fixture raised. Status and progress are tracked only in the backlog
([M1_BACKLOG.md](../../../docs/M1_BACKLOG.md#open-questions)).

- [Erase event (173) `-2` — resolved here](../../../docs/M1_BACKLOG.md#resolved)
- [Checkpoint (99) int and numbering](../../../docs/M1_BACKLOG.md#commands-formatscommandsmd)
- [Erase event fade time from a variable](../../../docs/M1_BACKLOG.md#commands-formatscommandsmd)
- [Reserve common event (211) second int](../../../docs/M1_BACKLOG.md#commands-formatscommandsmd)
