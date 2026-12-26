"""Bigger letters drawn on the same pixel grid.

Doubling a pixel font doubles its pixels, and a title would then have bigger dots than the drawings beside it. This
redraws every letter of Galmuri 11 Bold with Scale2x and Scale3x, so that a letter two, or six, times as tall still has
dots of one pixel, and writes it as a font of its own.

    python tools/make_fonts.py
"""

import sys
from pathlib import Path

from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).parent.parent / "assets" / "fonts"
SOURCE = ROOT / "Galmuri11-Bold.ttf"
SIZE = 12
BASE = 16
STEMS = "BDEFKLPRbhkpr"


def scale(cells, by):
    """Scale2x or Scale3x over a set of filled cells."""
    out = set()
    around = {(x + dx, y + dy) for x, y in cells for dx in (-1, 0, 1) for dy in (-1, 0, 1)}
    for x, y in around:
        at = lambda dx, dy: (x + dx, y + dy) in cells
        a, b, c, d, e, f, g, h, i = (at(dx, dy) for dy in (-1, 0, 1) for dx in (-1, 0, 1))
        if b != h and d != f:
            if by == 2:
                q = [d if d == b else e, f if b == f else e, d if d == h else e, f if h == f else e]
            else:
                q = [
                    d if d == b else e,
                    b if (d == b and e != c) or (b == f and e != a) else e,
                    f if b == f else e,
                    d if (d == b and e != g) or (d == h and e != a) else e,
                    e,
                    f if (b == f and e != i) or (h == f and e != c) else e,
                    d if d == h else e,
                    h if (d == h and e != i) or (h == f and e != g) else e,
                    f if h == f else e,
                ]
        else:
            q = [e] * (by * by)
        out |= {(x * by + k % by, y * by + k // by) for k, on in enumerate(q) if on}
    return out


def keep_stem(before, after, by):
    """A letter with a straight back keeps its corners there: rounded, the D reads as an O."""
    left = min(x for x, _ in before)
    return after | {(x * by + i, y * by + j) for x, y in before if x == left for i in range(by) for j in range(by)}


def outline(cells):
    """Closed paths around the cells, filled on the right side of each step."""
    steps = {}
    for x, y in cells:
        for near, a, b in (
            ((x, y - 1), (x, y), (x + 1, y)),
            ((x + 1, y), (x + 1, y), (x + 1, y + 1)),
            ((x, y + 1), (x + 1, y + 1), (x, y + 1)),
            ((x - 1, y), (x, y + 1), (x, y)),
        ):
            if near not in cells:
                steps.setdefault(a, []).append(b)
    paths = []
    while steps:
        start = at = next(iter(steps))
        path, heading = [], None
        while True:
            ways = steps[at]
            # where two cells touch by a corner, turn right to keep them apart
            ways.sort(key=lambda b: 0 if heading is None else (heading[0] * (b[1] - at[1]) - heading[1] * (b[0] - at[0])), reverse=True)
            to = ways.pop(0)
            if not ways:
                del steps[at]
            now = (to[0] - at[0], to[1] - at[1])
            if now != heading:
                path.append(at)
            heading, at = now, to
            if at == start:
                break
        if len(path) > 2:
            first = (path[1][0] - path[0][0], path[1][1] - path[0][1])
            if (first[0] > 0) - (first[0] < 0) == heading[0] and (first[1] > 0) - (first[1] < 0) == heading[1]:
                path = path[1:]
        paths.append(path)
    return paths


def make(name, factors):
    font = TTFont(SOURCE)
    unit = font["head"].unitsPerEm / SIZE
    total = 1
    for by in factors:
        total *= by
    pillow = ImageFont.truetype(str(SOURCE), SIZE)
    glyf, widths = font["glyf"], font["hmtx"]
    done = set()
    for code, glyph in font.getBestCmap().items():
        if glyph in done:
            continue
        done.add(glyph)
        image = Image.new("1", (40, 40))
        draw = ImageDraw.Draw(image)
        draw.fontmode = "1"
        draw.text((8, BASE + 8), chr(code), font=pillow, fill=1, anchor="ls")
        pixels = image.load()
        cells = {(x - 8, y - BASE - 8) for x in range(40) for y in range(40) if pixels[x, y]}
        for by in factors:
            before, cells = cells, scale(cells, by)
            if chr(code) in STEMS:
                cells = keep_stem(before, cells, by)
        pen = TTGlyphPen(None)
        for path in outline(cells):
            points = [(round(x * unit / total), round(-y * unit / total)) for x, y in path]
            pen.moveTo(points[0])
            for p in points[1:]:
                pen.lineTo(p)
            pen.closePath()
        drawn = pen.glyph()
        drawn.recalcBounds(glyf)
        glyf[glyph] = drawn
        widths[glyph] = (widths[glyph][0], drawn.xMin if drawn.numberOfContours else 0)
    for table in ("fpgm", "prep", "cvt ", "gasp", "hdmx", "VDMX", "LTSH", "DSIG"):
        if table in font:
            del font[table]
    for record in font["name"].names:
        if record.nameID in (1, 3, 4, 6, 16):
            record.string = name if record.nameID != 6 else name.replace(" ", "")
    target = ROOT / f"{name.replace(' ', '')}.ttf"
    font.save(target)
    print(target.name, len(done), "letters", target.stat().st_size // 1024, "KB")


if __name__ == "__main__":
    make("Forminha 24", (2,))
    make("Forminha 72", (2, 3))
