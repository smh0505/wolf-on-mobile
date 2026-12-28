# Fixture tools

| File | Origin | License | Notes |
|---|---|---|---|
| `generate_assets.py` | written for this project, first draft with help from Google Gemini | MIT (this project) | plain Pillow drawing code, no third-party material; output is deterministic |

`generate_assets.py` draws the placeholder tileset and system graphics used by the authored
fixtures (`m0-hello`, `m1-routes`). Each fixture's `PROVENANCE.md` points here. Regenerate with:

```sh
uv run --no-project --with pillow tests/fixtures/tools/generate_assets.py tests/fixtures/<name>/Data
```

The committed PNGs must equal the script's output.
