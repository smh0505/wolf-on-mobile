"""Generate the project-authored placeholder images shared by the authored fixtures.

Usage (from the repo root), for example:

    uv run --no-project --with pillow tests/fixtures/tools/generate_assets.py tests/fixtures/m0-hello/Data

Writes MapChip/[Base]WorldMap_custom.png and SystemGraphic/{WindowBase,CursorBase,Text_Pause}.png
into the given Data directory. Plain shapes only; no third-party material. Initial version written
with help from Google Gemini, then adjusted for this project. Output is deterministic.
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw


def base_tileset(path: Path) -> None:
    """128x368: 16x16 tiles, 8 columns x 23 rows (same size as the editor's default base chip)."""
    tile, cols, rows = 16, 8, 23
    palette = [
        (76, 153, 80, 255),  # grass
        (166, 124, 82, 255),  # dirt
        (219, 198, 140, 255),  # sand
        (64, 128, 204, 255),  # water
        (120, 126, 134, 255),  # stone
        (180, 82, 72, 255),  # brick
        (220, 220, 220, 255),  # light marker
        (45, 52, 64, 255),  # dark border
    ]
    img = Image.new("RGBA", (cols * tile, rows * tile), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    for r in range(rows):
        for c in range(cols):
            x0, y0 = c * tile, r * tile
            box = [x0, y0, x0 + tile - 1, y0 + tile - 1]
            draw.rectangle(box, fill=palette[(r * cols + c) % len(palette)])
            draw.rectangle(box, outline=(30, 30, 30, 255))
    img.save(path)


def window_base(path: Path) -> None:
    """18x18 message window skin."""
    img = Image.new("RGBA", (18, 18), (24, 38, 64, 220))
    draw = ImageDraw.Draw(img)
    draw.rectangle([0, 0, 17, 17], outline=(220, 235, 255, 255))
    draw.rectangle([2, 2, 15, 15], outline=(90, 130, 190, 255))
    img.save(path)


def cursor_base(path: Path) -> None:
    """12x12 selection cursor."""
    img = Image.new("RGBA", (12, 12), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    draw.polygon([(2, 2), (10, 6), (2, 10)], fill=(255, 215, 64, 255), outline=(30, 30, 30, 255))
    img.save(path)


def text_pause(path: Path) -> None:
    """17x90 "waiting for key" icon: 6 frames of 17x15, stacked vertically.

    The frame layout is inferred from the editor's default image (six sprites spaced ~15 px
    apart); a first attempt with 5 frames of 18 px visibly jumped in test play. Every frame is
    identical, so any remaining jump means the runtime slices the image differently.
    """
    frames, frame_h = 6, 15
    img = Image.new("RGBA", (17, frames * frame_h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    for i in range(frames):
        y = i * frame_h
        draw.polygon([(4, y + 3), (12, y + 3), (8, y + 11)], fill=(255, 255, 255, 255))
    img.save(path)


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    data = Path(sys.argv[1])
    (data / "MapChip").mkdir(parents=True, exist_ok=True)
    (data / "SystemGraphic").mkdir(parents=True, exist_ok=True)
    base_tileset(data / "MapChip" / "[Base]WorldMap_custom.png")
    window_base(data / "SystemGraphic" / "WindowBase.png")
    cursor_base(data / "SystemGraphic" / "CursorBase.png")
    text_pause(data / "SystemGraphic" / "Text_Pause.png")
    return 0


if __name__ == "__main__":
    sys.exit(main())
