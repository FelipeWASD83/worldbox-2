"""Icon of the program: a small world in the blue sand bucket of the menu, on a grid of 64 pixels.

    target/game/debug/art_export.exe FOLDER
    python tools/make_icon.py FOLDER

Writes assets/icon.png (512) and assets/icon.ico.
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
INK = "#241433"
SAND, SAND_LIT, SAND_DARK = "#e9c988", "#f7e2ae", "#c99a58"
BLUE, BLUE_LIT, BLUE_DARK, SHINE = "#1f66d6", "#3b83ea", "#164a9c", "#9cc6ff"
GRASS, GRASS_LIT, GRASS_DARK = "#5aa336", "#8ccb4a", "#3d7a34"


def draw(art):
    out = Image.new("RGBA", (64, 64))
    d = ImageDraw.Draw(out)
    d.rounded_rectangle((0, 0, 63, 63), 10, INK)
    d.rounded_rectangle((2, 2, 61, 61), 8, SAND)
    d.line((9, 2, 54, 2), SAND_LIT)
    d.line((2, 9, 2, 54), SAND_LIT)
    d.rectangle((9, 60, 54, 61), SAND_DARK)
    for x, y in ((6, 10), (55, 14), (7, 30), (57, 38), (6, 50), (54, 55), (57, 6)):
        d.rectangle((x, y, x + 1, y), SAND_DARK)

    def put(name, x, foot):
        i = Image.open(Path(art) / f"{name}.png").convert("RGBA")
        i = i.crop(i.getbbox())
        out.alpha_composite(i, (x - i.width // 2, foot - i.height))

    # the island heaped over the rim
    d.ellipse((11, 24, 52, 50), INK)
    d.ellipse((12, 25, 51, 50), GRASS)
    d.arc((12, 25, 51, 50), 190, 300, GRASS_LIT)
    d.arc((13, 26, 50, 50), 200, 290, GRASS_LIT)
    d.arc((12, 25, 51, 50), 320, 350, GRASS_DARK)
    put("res2", 47, 34)
    put("res0", 17, 34)
    put("bld6", 32, 31)
    # the bucket
    d.polygon([(9, 38), (54, 38), (49, 58), (14, 58)], INK)
    d.polygon([(11, 38), (52, 38), (48, 57), (15, 57)], BLUE)
    d.polygon([(11, 38), (24, 38), (25, 57), (15, 57)], BLUE_LIT)
    d.polygon([(43, 38), (52, 38), (48, 57), (42, 57)], BLUE_DARK)
    d.polygon([(13, 41), (14, 41), (17, 54), (16, 54)], SHINE)
    d.rectangle((15, 56, 48, 57), BLUE_DARK)
    d.rectangle((7, 35, 56, 42), INK)
    d.rectangle((8, 36, 55, 41), BLUE)
    d.rectangle((8, 36, 55, 37), SHINE)
    d.rectangle((8, 41, 55, 41), BLUE_DARK)
    for x in (10, 50):
        d.rectangle((x, 37, x + 3, 40), "#ffcb2e")
        d.rectangle((x + 1, 38, x + 2, 39), "#a06a10")
    return out


if __name__ == "__main__":
    small = draw(sys.argv[1])
    big = small.resize((512, 512), Image.NEAREST)
    big.save(ROOT / "assets/icon.png", optimize=True)
    sizes = [16, 24, 32, 48, 64, 128, 256]
    pictures = [small.resize((s, s), Image.NEAREST if s % 64 == 0 else Image.LANCZOS) for s in sizes]
    pictures[-1].save(ROOT / "assets/icon.ico", sizes=[(s, s) for s in sizes], append_images=pictures[:-1])
