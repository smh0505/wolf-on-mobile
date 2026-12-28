# Community references

Open-source projects that describe WOLF RPG Editor formats or behavior. Checked 2026-12-28
(licenses from the GitHub API and the repositories' LICENSE files).

## Rules for using them

- **Reference only, never copy code.** Read a reference to learn a layout, then implement it
  ourselves and verify every fact against our own fixtures (or the local sample game, marked as
  such). Cite the reference in the format doc's sources table.
- **License first.** Read only projects with an open-source license. A repository without a
  license is all rights reserved: do not read its code.
- **Clean room (hard rule 4).** None of these projects documents how its knowledge was obtained.
  Treat their claims as hypotheses; our fixtures are the source of truth.
- **No key cracking (hard rule 5).** Decryption tools also contain Pro-key recovery. Read only
  the plain archive format; skip any key search, brute force or key extraction code.
- **No disassembly-derived sources.** A project that cites addresses, offsets or names from the
  official binaries learned from disassembly; it moves to the "not usable" list.

## Format descriptions and parser libraries

| Project | License | Language | Covers | Notes |
|---|---|---|---|---|
| [djytw/wolf-rpg-formats](https://github.com/djytw/wolf-rpg-formats) | MIT | Kaitai Struct | `.mps`, routes, event commands, `CommonEvent.dat`, database `.project` (new and old) and `.dat`, `Game.dat` (incl. its scrambling), `TileSetData.dat` | Declarative specs for 2.2x / 3.0x / 3.3x. Best first stop for every remaining file. Last update 2024. Used for [common-event.md](common-event.md). |
| [kameske/WodiLib](https://github.com/kameske/WodiLib) | MIT | C# | Practically every editor file, typed event commands; versions 1.20–2.24 | Mature (since 2019, v2.3.1, active). Best reference for command names, argument layouts, the variable-reference scheme and differences between editor versions. Japanese docs at <https://kameske.github.io/WodiLib/>. |
| [G1org1owo/wolfrpg-map-parser](https://github.com/G1org1owo/wolfrpg-map-parser) | MIT | Rust | `.mps`, databases, common events, `Game.dat`, tilesets | Already used for maps and databases; known mistakes listed in [mps.md](mps.md). |
| [RPG-Maker-Translation-Tools/fenriir](https://github.com/RPG-Maker-Translation-Tools/fenriir) | WTFPL | Rust | Archives, databases, `Game.dat`, round-trip writing | Claims byte-exact round trips on about a hundred games up to 3.5. Young (2026). **Contains Pro protection-key recovery (`pro::protection_key`, `find_k_in_file`): never read those modules (hard rule 5).** |
| [Sinflower/WolfTL](https://github.com/Sinflower/WolfTL) | MIT | C++ | Text extraction from maps, common events, databases, `Game.dat` | Translation tool; parsers for every text-bearing file. |
| [BlueM2ST/WolfText](https://github.com/BlueM2ST/WolfText) | MIT | Python | Map text | Small. |
| [KCFindstr/rewolf-trans](https://github.com/KCFindstr/rewolf-trans) | MIT | TypeScript | Text in maps, common events, databases | Inactive since 2022. |
| [elizagamedev/wolftrans](https://github.com/elizagamedev/wolftrans) | MPL-2.0 | Ruby | Maps, common events, databases, `Game.dat` | Older (2.0x era), inactive since 2019. |
| [hbsnow/WolfEventCodeCreater](https://github.com/hbsnow/WolfEventCodeCreater) | MIT | C# | Common events as text | Small. |

## Archives (`.wolf`) and saves

Needed for M1 archive work and later save compatibility. Pro-key recovery code in these projects
is off limits (hard rule 5).

| Project | License | Language | Notes |
|---|---|---|---|
| [Sinflower/UberWolf](https://github.com/Sinflower/UberWolf) | MIT | C++ | Archive decryption across versions. |
| [KATBlackCoder/unwolf](https://github.com/KATBlackCoder/unwolf) | MIT | Rust | Rust port of UberWolf. |
| [vagmr/WolfUnpacker](https://github.com/vagmr/WolfUnpacker) | MIT | C++ | GUI extractor. |
| [popupie/wolftools](https://github.com/popupie/wolftools) | MIT | JavaScript | Inspect / unpack / pack; version detection. |
| [Sinflower/WolfSave](https://github.com/Sinflower/WolfSave) | MIT | C++ | Save file encryption; relevant if we ever read original saves. |

## Other runtimes (behavior reference)

Full players with goals close to ours. Useful to compare behavior (message timing, command
semantics), but how they learned that behavior is unknown, so nothing is taken over without our
own fixture showing it.

| Project | License | Language | Notes |
|---|---|---|---|
| [Mysterken/EasyWolf](https://github.com/Mysterken/EasyWolf) | MIT OR Apache-2.0 | Rust | Ships Windows, macOS, Linux, web and **Android** builds; first release December 2026. Describes itself as clean-room. |
| [mea1224/wolf-rs](https://github.com/mea1224/wolf-rs) | MPL-2.0 | Rust | Experimental engine for one game; archived. |

## Not usable: knowledge from disassembly

[retrom-project/wolf-web](https://github.com/retrom-project/wolf-web) (MPL-2.0, Rust browser
runtime for 2.x and 3.x). Its `docs/compatibility.md` cites code addresses and structure offsets
of the official runtime (`GamePro.exe` address ranges, `CSystem+0x…` fields), so at least part of
its knowledge comes from disassembling `Game.exe`. Do not read its code or docs (hard rule 4).
Checked 2026-12-28.

## Not usable (no license)

[Sinflower/WolfDec](https://github.com/Sinflower/WolfDec), [amm073334/woteconv](https://github.com/amm073334/woteconv),
[JeremyDaaxel/wolfrium](https://github.com/JeremyDaaxel/wolfrium) (an Android player),
[Daviid-P/Wolf_RPG_Decompyler](https://github.com/Daviid-P/Wolf_RPG_Decompyler),
[SaltfishAmi/wolfcli](https://github.com/SaltfishAmi/wolfcli).
