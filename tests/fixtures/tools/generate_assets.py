"""Generate the project-authored placeholder images shared by the authored fixtures.

Usage (from the repo root), for example:

    uv run --no-project --with pillow tests/fixtures/tools/generate_assets.py tests/fixtures/m0-hello/Data
    uv run --no-project --with pillow tests/fixtures/tools/generate_assets.py --media <Data>
    uv run --no-project --with pillow tests/fixtures/tools/generate_assets.py --tileset <Data>

Writes MapChip/[Base]WorldMap_custom.png and SystemGraphic/{WindowBase,CursorBase,Text_Pause}.png
into the given Data directory. With --media it also writes the media set used from
m1-commands-media on: Picture/fixture_pic.png, CharaChip/fixture_hero.png, SE/fixture_se.wav and
BGM/fixture_bgm.wav. With --tileset it writes the autotiles used from m1-tileset on:
MapChip/[A]fixture_auto_a.png, [A]fixture_auto_b.png (still) and [A]fixture_auto_anim.png
(3 frames). Plain shapes only; no third-party material. Initial version written
with help from Google Gemini, then adjusted for this project. Output is deterministic.
"""

import math
import struct
import sys
import wave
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


def fixture_pic(path: Path) -> None:
    """64x64 picture: blue square, red triangle in the top-left corner, white center cross.

    The marked corner and the cross make position, anchor, angle and zoom visible on screen.
    """
    img = Image.new("RGBA", (64, 64), (40, 90, 200, 255))
    draw = ImageDraw.Draw(img)
    draw.polygon([(0, 0), (24, 0), (0, 24)], fill=(220, 40, 40, 255))
    draw.line([(32, 20), (32, 44)], fill=(255, 255, 255, 255), width=3)
    draw.line([(20, 32), (44, 32)], fill=(255, 255, 255, 255), width=3)
    draw.rectangle([0, 0, 63, 63], outline=(20, 20, 20, 255))
    img.save(path)


def fixture_hero(path: Path) -> None:
    """192x128 character for the "8 directions, 3 frames" image type: a white ball, 32x32 cells.

    6 columns x 4 rows. Columns 0-2 hold the four main directions, rows from the top: down,
    left, right, up. Columns 3-5 hold the diagonals: down-left, down-right, up-left, up-right
    (diagonal order to be confirmed in the editor). The middle column of each block is the
    standing pose (seen in test play); the outer columns sit 1 px lower, a small bob.

    Eyes show the facing: down = two eyes, left or right = one eye on that side, up = none;
    down-left and down-right = two eyes shifted to that side; up-left and up-right = one eye
    high on that side.
    """
    cell = 32
    img = Image.new("RGBA", (6 * cell, 4 * cell), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    # Eye centers relative to the ball center: [block][row].
    eyes = [
        [[(-5, 0), (5, 0)], [(-8, 0)], [(8, 0)], []],
        [[(-9, 1), (-2, 1)], [(2, 1), (9, 1)], [(-8, -5)], [(8, -5)]],
    ]
    for block, rows in enumerate(eyes):
        for row, row_eyes in enumerate(rows):
            for frame in range(3):
                cx = (block * 3 + frame) * cell + cell // 2
                cy = row * cell + cell // 2 + 2 + (0 if frame == 1 else 1)
                r = 12
                draw.ellipse(
                    [cx - r, cy - r, cx + r, cy + r],
                    fill=(255, 255, 255, 255),
                    outline=(60, 60, 60, 255),
                )
                for ex, ey in row_eyes:
                    draw.ellipse([cx + ex - 2, cy + ey - 3, cx + ex + 2, cy + ey + 3], fill=(0, 0, 0, 255))
    img.save(path)


def write_wav(path: Path, notes: list[tuple[float, float]], volume: float = 0.4) -> None:
    """Mono 16-bit 22050 Hz sine tones, (frequency Hz, seconds) each, with 5 ms fades."""
    rate = 22050
    frames = bytearray()
    for freq, seconds in notes:
        n = int(rate * seconds)
        fade = int(rate * 0.005)
        for i in range(n):
            env = min(1.0, i / fade, (n - 1 - i) / fade)
            sample = volume * env * math.sin(2 * math.pi * freq * i / rate)
            frames += struct.pack("<h", int(sample * 32767))
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(rate)
        w.writeframes(bytes(frames))


def media(data: Path) -> None:
    for folder in ("Picture", "CharaChip", "SE", "BGM"):
        (data / folder).mkdir(parents=True, exist_ok=True)
    fixture_pic(data / "Picture" / "fixture_pic.png")
    fixture_hero(data / "CharaChip" / "fixture_hero.png")
    write_wav(data / "SE" / "fixture_se.wav", [(880.0, 0.2)])
    write_wav(data / "BGM" / "fixture_bgm.wav", [(440.0, 1.0), (554.37, 1.0)])


# Autotile block colors, top to bottom: red, orange, yellow, green, blue.
AUTOTILE_BLOCKS = [(200, 60, 60), (220, 140, 50), (220, 200, 60), (70, 170, 80), (60, 110, 210)]


def autotile(path: Path, frames: int = 1, tint: tuple[int, int, int] = (0, 0, 0)) -> None:
    """Autotile: one 16 px column per frame, 5 blocks of 16x16 stacked (16 x 80 per frame).

    Same shape as the editor's autotile images (measured on the sample game: 16, 32, 64 or 96
    px wide, 80 px high). Each block has its own color (AUTOTILE_BLOCKS) and each 8x8 quarter
    its own shade, with a dot in the quarter's outer corner, so a screenshot shows which block
    and quarter the editor drew in each corner of a cell. Animation frames add 1-3 white
    pixels in the top-left quarter of every block (frame 0: one). `tint` shifts all colors so
    two autotiles can be told apart.
    """
    img = Image.new("RGBA", (16 * frames, 80), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    shades = [1.15, 0.95, 0.8, 0.65]  # top left, top right, bottom left, bottom right
    corners = [(1, 1), (6, 1), (1, 6), (6, 6)]  # dot in each quarter's outer corner
    for frame in range(frames):
        for block, color in enumerate(AUTOTILE_BLOCKS):
            for q, (shade, (dx, dy)) in enumerate(zip(shades, corners)):
                x0 = frame * 16 + (q % 2) * 8
                y0 = block * 16 + (q // 2) * 8
                fill = tuple(max(0, min(255, int(c * shade) + t)) for c, t in zip(color, tint))
                draw.rectangle([x0, y0, x0 + 7, y0 + 7], fill=fill + (255,))
                draw.point((x0 + dx, y0 + dy), fill=(20, 20, 20, 255))
            for i in range(frame + 1):
                draw.point((frame * 16 + 3 + i, block * 16 + 3), fill=(255, 255, 255, 255))
    img.save(path)


def tileset(data: Path) -> None:
    (data / "MapChip").mkdir(parents=True, exist_ok=True)
    autotile(data / "MapChip" / "[A]fixture_auto_a.png")
    autotile(data / "MapChip" / "[A]fixture_auto_b.png", tint=(-40, -40, 40))
    autotile(data / "MapChip" / "[A]fixture_auto_anim.png", frames=3)


def main() -> int:
    args = sys.argv[1:]
    with_media = "--media" in args
    with_tileset = "--tileset" in args
    args = [a for a in args if a not in ("--media", "--tileset")]
    if len(args) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    data = Path(args[0])
    (data / "MapChip").mkdir(parents=True, exist_ok=True)
    (data / "SystemGraphic").mkdir(parents=True, exist_ok=True)
    base_tileset(data / "MapChip" / "[Base]WorldMap_custom.png")
    window_base(data / "SystemGraphic" / "WindowBase.png")
    cursor_base(data / "SystemGraphic" / "CursorBase.png")
    text_pause(data / "SystemGraphic" / "Text_Pause.png")
    if with_media:
        media(data)
    if with_tileset:
        tileset(data)
    return 0


if __name__ == "__main__":
    sys.exit(main())
