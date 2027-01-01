# Fixture tools

| File | Origin | License | Notes |
|---|---|---|---|
| `generate_assets.py` | written for this project, first draft with help from Google Gemini | MIT (this project) | plain Pillow drawing code, no third-party material; output is deterministic |

`generate_assets.py` draws the placeholder tileset and system graphics used by every authored
fixture. Each fixture's `PROVENANCE.md` points here. Regenerate with:

```sh
uv run --no-project --with pillow tests/fixtures/tools/generate_assets.py tests/fixtures/<name>/Data
```

`--media` adds the media set used from `m1-commands-media` on:

| File | Content |
|---|---|
| `Picture/fixture_pic.png` | 64×64 blue square, red top-left corner, white center cross (shows position, anchor, angle, zoom) |
| `CharaChip/fixture_hero.png` | 192×128 white ball for the "8 directions, 3 frames" image type: 6 columns × 4 rows of 32×32; left block down, left, right, up; right block down-left, down-right, up-left, up-right; middle column = standing pose. Two eyes facing down, one eye facing left or right, none facing up |
| `SE/fixture_se.wav` | 0.2 s sine beep, 880 Hz (mono, 16-bit, 22,050 Hz) |
| `BGM/fixture_bgm.wav` | 2 s, 440 Hz then 554 Hz sine (same format) |

`--tileset` adds the autotiles used from `m1-tileset` on, in the editor's autotile shape (5 blocks
of 16×16 stacked, one 16 px column per frame; measured on the sample game):

| File | Content |
|---|---|
| `MapChip/[A]fixture_auto_a.png` | 16×80, one frame. Blocks top to bottom red, orange, yellow, green, blue; each 8×8 quarter has its own shade and a dark dot in its outer corner |
| `MapChip/[A]fixture_auto_b.png` | the same, tinted toward blue-purple, to tell two autotiles apart |
| `MapChip/[A]fixture_auto_anim.png` | 48×80, three frames like `auto_a`, marked with 1, 2 and 3 white pixels |

The committed PNGs must equal the script's output.
