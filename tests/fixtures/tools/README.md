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

The committed PNGs must equal the script's output.
