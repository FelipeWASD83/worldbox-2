"""Pictures of the game for its page in a game library: the world as the game draws it and the title in sand moulds.

    cargo run -p worldbox2 --bin scene -- WORLD.wb2 FOLDER/hero 442,122,48,3840x1240,clear,autumn
    cargo run -p worldbox2 --bin scene -- WORLD.wb2 FOLDER/cover 259,41,32,600x900,clear,summer
    python tools/make_acervo.py FOLDER

Writes docs/acervo: cover.png, hero.png, logo.png and icon.png.
"""
import sys
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
INK = (36, 20, 51)
# The plastics of the menu, a tone lighter: here there is no white text on top.
CORAL, BLUE, TEAL, PLUM, YELLOW = (232, 78, 50), (44, 124, 230), (22, 156, 134), (158, 100, 214), (255, 203, 46)


def tone(c, k):
    return tuple(int(max(0, min(255, v + (255 - v) * k if k > 0 else v * (1 + k)))) for v in c)


def move(mask, x, y):
    out = Image.new("1", mask.size)
    out.paste(mask, (x, y))
    return out


def grow(mask, n):
    out = mask
    for _ in range(n):
        for d in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            out = ImageChops.logical_or(out, move(out, *d))
    return out


def word(letters, size):
    """Each letter is a mould: light on the edge above, a dark base below, one dark outline around them all."""
    font = ImageFont.truetype(str(ROOT / "assets/fonts" / f"Forminha{size}.ttf"), size)
    step = size // 24            # one pixel of this letter
    wide = sum(int(font.getlength(c)) for c, _ in letters)
    out = Image.new("RGBA", (wide + 12 * step, size + 14 * step))
    whole = Image.new("1", out.size)
    x = 5 * step
    marks = []
    for c, colour in letters:
        m = Image.new("1", out.size)
        d = ImageDraw.Draw(m)
        d.fontmode = "1"
        d.text((x, 4 * step), c, 255, font=font)
        x += int(font.getlength(c)) // (2 if c == " " else 1)
        base = m
        for k in range(1, 2 * step + 1):
            base = ImageChops.logical_or(base, move(m, 0, k))
        whole = ImageChops.logical_or(whole, base)
        marks.append((m, base, colour))
    edge = grow(whole, step)
    out.paste((*INK, 255), mask=ImageChops.logical_or(edge, move(edge, 0, step)))
    for m, base, colour in marks:
        out.paste((*tone(colour, -0.42), 255), mask=base)
        out.paste((*colour, 255), mask=m)
        inner = ImageChops.logical_and(m, ImageChops.invert(move(m, 0, step)))
        out.paste((*tone(colour, 0.55), 255), mask=inner)
    return out.crop(out.getbbox())


def big(im, n):
    return im.resize((im.width * n, im.height * n), Image.NEAREST)


def main():
    folder, out = Path(sys.argv[1]), ROOT / "docs/acervo"
    out.mkdir(parents=True, exist_ok=True)
    first = list(zip("WORLD", (CORAL, YELLOW, TEAL, BLUE, PLUM)))
    second = list(zip("BOX", (TEAL, CORAL, BLUE)))
    two = [("2", YELLOW)]
    line = big(word(first + second + [(" ", INK)] + two, 72), 3)
    above, below = big(word(first, 72), 2), big(word(second + [(" ", INK)] + two, 72), 2)
    stacked = Image.new("RGBA", (max(above.width, below.width), above.height + below.height - 24))
    stacked.alpha_composite(above, ((stacked.width - above.width) // 2, 0))
    stacked.alpha_composite(below, ((stacked.width - below.width) // 2, above.height - 24))
    line.save(folder / "logo-line.png")
    stacked.save(folder / "logo-cover.png")
    line.save(out / "logo.png")
    Image.open(folder / "hero1.png").convert("RGB").save(out / "hero.png")
    cover = Image.open(folder / "cover1.png").convert("RGBA")
    cover.alpha_composite(stacked, ((cover.width - stacked.width) // 2, 40))
    cover.convert("RGB").save(out / "cover.png")
    Image.open(ROOT / "assets/icon.png").save(out / "icon.png")
    print(line.size, stacked.size)


if __name__ == "__main__":
    main()
