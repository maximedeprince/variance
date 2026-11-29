"""Draws the Variance icon: variance.ico (16 to 256 pixels, embedded in the Windows
executable by build.rs) and variance.png (256 pixels, icon of the window).

Three bars (the means of a data table) with the sigmoid fitted through them, on a blue tile.
Small sizes are drawn on their own pixel grid so that they stay sharp.

    python make_icon.py        (needs Pillow)
"""

import io
import math
import os
import struct

from PIL import Image, ImageDraw

BLUE_TOP = (59, 130, 246)
BLUE_BOTTOM = (30, 64, 175)
DARK = (23, 37, 84)
AMBER = (251, 191, 36)
WHITE = (255, 255, 255)
SUPER = 8  # supersampling of the drawing


def sigmoid(x):
    """Height (0 at the bottom of the plot, growing upwards) of the fitted curve."""
    return 0.5 / (1.0 + math.exp(-(x - 0.55) * 14.0))


def tile(size, margin, radius):
    """Blue tile with rounded corners, supersampled."""
    w = size * SUPER
    gradient = Image.new("RGB", (1, 2))
    gradient.putpixel((0, 0), BLUE_TOP)
    gradient.putpixel((0, 1), BLUE_BOTTOM)
    gradient = gradient.resize((w, w), Image.Resampling.BILINEAR).convert("RGBA")
    mask = Image.new("L", (w, w), 0)
    m = margin * SUPER
    ImageDraw.Draw(mask).rounded_rectangle(
        [m, m, w - 1 - m, w - 1 - m], radius=radius * SUPER, fill=255
    )
    out = Image.new("RGBA", (w, w), (0, 0, 0, 0))
    out.paste(gradient, (0, 0), mask)
    return out


def finish(img, size):
    return img.resize((size, size), Image.Resampling.BOX)


def large(size):
    """Full drawing (40 pixels and more), in coordinates relative to the size."""
    img = tile(size, margin=round(size * 0.035), radius=size * 0.2)
    d = ImageDraw.Draw(img)
    w = size * SUPER

    def p(u):
        return u * w

    base = 0.78
    axis = max(0.045 * w, 1.6 * SUPER)
    # Axes.
    d.line([(p(0.22), p(0.17)), (p(0.22), p(base))], fill=WHITE, width=round(axis))
    d.line([(p(0.22), p(base)), (p(0.85), p(base))], fill=WHITE, width=round(axis))
    for x, y in [(0.22, 0.17), (0.85, base), (0.22, base)]:
        r = axis / 2
        d.ellipse([p(x) - r, p(y) - r, p(x) + r, p(y) + r], fill=WHITE)
    # Bars resting on the X axis, up to the fitted curve.
    tops = []
    for left in (0.30, 0.47, 0.64):
        mid = left + 0.06
        top = base - 0.03 - sigmoid(mid)
        tops.append((mid, top))
        d.rounded_rectangle(
            [p(left), p(top), p(left + 0.12), p(base) - axis / 2],
            radius=p(0.025),
            fill=(255, 255, 255, 235),
        )
    # Fitted curve and the means as dots.
    pts = []
    n = 60
    for i in range(n + 1):
        x = 0.26 + (0.86 - 0.26) * i / n
        pts.append((p(x), p(base - 0.03 - sigmoid(x))))
    line = max(0.045 * w, 1.6 * SUPER)
    d.line(pts, fill=DARK, width=round(line + 0.03 * w), joint="curve")
    d.line(pts, fill=AMBER, width=round(line), joint="curve")
    for x, y in [pts[0], pts[-1]]:
        r = line / 2
        d.ellipse([x - r, y - r, x + r, y + r], fill=AMBER)
    for mid, top in tops:
        r = 0.055 * w
        ring = 0.018 * w
        d.ellipse([p(mid) - r - ring, p(top) - r - ring, p(mid) + r + ring, p(top) + r + ring],
                  fill=DARK)
        d.ellipse([p(mid) - r, p(top) - r, p(mid) + r, p(top) + r], fill=AMBER)
    return finish(img, size)


def small(size):
    """Simplified drawing on the pixel grid (16 to 32 pixels): axes, bars, curve."""
    s = size / 16.0  # one unit of the 16-pixel grid
    img = tile(size, margin=0, radius=3 * s)
    d = ImageDraw.Draw(img)
    u = SUPER * s

    def box(x0, y0, x1, y1, color):
        d.rectangle([round(x0 * u), round(y0 * u), round(x1 * u) - 1, round(y1 * u) - 1],
                    fill=color)

    # Axes (one unit wide).
    box(3, 2.5, 4, 13, WHITE)
    box(3, 12, 13.5, 13, WHITE)
    # Bars.
    for x, top in [(5, 10), (8, 7.5), (11, 4.5)]:
        box(x, top, x + 2, 12, WHITE)
    # Curve through the tops of the bars.
    pts = []
    n = 40
    for i in range(n + 1):
        x = 4.5 + 9.0 * i / n
        # Tops at x = 6, 9, 12: 10, 7.5, 4.5 (in pixels from the top).
        y = 11.2 - 7.6 / (1.0 + math.exp(-(x - 9.0) * 0.9))
        pts.append((x * u, y * u))
    d.line(pts, fill=AMBER, width=round(1.1 * u), joint="curve")
    return finish(img, size)


def png_bytes(img):
    buf = io.BytesIO()
    img.save(buf, format="PNG", optimize=True)
    return buf.getvalue()


def write_ico(path, images):
    """ICO file holding one PNG image per size."""
    head = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    entries, data = b"", b""
    for img in images:
        blob = png_bytes(img)
        side = img.size[0] % 256  # 256 is written 0
        entries += struct.pack("<BBBBHHII", side, side, 0, 0, 1, 32, len(blob), offset)
        offset += len(blob)
        data += blob
    with open(path, "wb") as f:
        f.write(head + entries + data)


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
    images = [small(s) if s <= 32 else large(s) for s in sizes]
    write_ico(os.path.join(here, "variance.ico"), images)
    images[-1].save(os.path.join(here, "variance.png"), optimize=True)


if __name__ == "__main__":
    main()
