"""Draw Cider's mark, a letter C bent from a drinks can, into every place that shows it.

Run `python launcher/brand/make-can.py` after a change. Requires Pillow. It writes the Windows
icon, the SVGs, `launcher/src/can-mark.ts` and `crates/larp-overlay/src/can.rs`.
"""

from math import cos, pi, radians, sin
from pathlib import Path

from PIL import Image, ImageDraw

LAUNCHER = Path(__file__).resolve().parents[1]
BODY, SHADE, SHINE, STRIPE = "#6a63f2", "#443cc0", "#a9b8ff", "#cfa8ff"
RIM, METAL, HOLE = "#dfe8e6", "#a9bab7", "#6f8582"

RADIUS = 163  # of the can's middle line
LID = -50  # degrees, where the C opens
LENGTH = 260  # degrees from the lid round to the base


def polar(radius, angle):
    return radius * cos(radians(angle)), radius * sin(radians(angle))


def half_width(t):
    """Half the can's width `t` degrees along: full, then a neck at either end."""
    k = min(1, max(0, (min(t, LENGTH - t) - 6) / 14))
    return 60 + 16 * k * k * (3 - 2 * k)


def band(start, stop, outer, inner):
    count = max(2, int(abs(stop - start)) + 1)
    steps = [start + (stop - start) * i / (count - 1) for i in range(count)]
    return [polar(RADIUS + outer(t), LID - t) for t in steps] + [
        polar(RADIUS + inner(t), LID - t) for t in reversed(steps)]


def ellipse(t, width, depth, along=0, out=0):
    """An ellipse across the can `t` degrees along, moved across it and out of its end."""
    angle = LID - t
    x, y = polar(RADIUS + along, angle)
    across = polar(1, angle)
    sign = 1 if t < LENGTH / 2 else -1
    end = -across[1] * sign, across[0] * sign
    x, y = x + end[0] * out, y + end[1] * out
    return [(x + across[0] * width * cos(k) + end[0] * depth * sin(k),
             y + across[1] * width * cos(k) + end[1] * depth * sin(k))
            for k in (i * pi / 24 for i in range(48))]


def rim(start, stop):
    return band(start, stop, lambda _: 64, lambda _: -64)


def wave(sign):
    def edge(t):
        middle = 30 * cos((t / LENGTH - 0.5) * pi * 1.7) - 12
        return middle + sign * 23 * max(0, sin((t - 18) / (LENGTH - 36) * pi)) ** 0.6
    return edge


def simplify(points, slack=0.35):
    """Douglas-Peucker: drop the points a straight line already covers."""
    if len(points) < 3:
        return points
    (ax, ay), (bx, by) = points[0], points[-1]
    length = ((bx - ax) ** 2 + (by - ay) ** 2) ** 0.5
    def distance(p):
        if length < 1e-6:
            return ((p[0] - ax) ** 2 + (p[1] - ay) ** 2) ** 0.5
        return abs((bx - ax) * (ay - p[1]) - (ax - p[0]) * (by - ay)) / length
    far = max(range(1, len(points) - 1), key=lambda i: distance(points[i]))
    if distance(points[far]) <= slack:
        return [points[0], points[-1]]
    return simplify(points[:far + 1], slack)[:-1] + simplify(points[far:], slack)


END = LENGTH + 2
SHAPES = [
    (BODY, band(0, LENGTH, half_width, lambda t: -half_width(t))),
    (SHADE, band(0, LENGTH, lambda t: -0.45 * half_width(t), lambda t: -half_width(t))),
    (SHINE, band(24, LENGTH - 24, lambda t: 0.8 * half_width(t), lambda t: 0.58 * half_width(t))),
    (STRIPE, band(18, LENGTH - 18, wave(1), wave(-1))),
    (METAL, rim(LENGTH - 6, END)), (RIM, ellipse(END, 64, 17)), (METAL, ellipse(END, 50, 11, out=2)),
    (METAL, rim(-2, 6)), (RIM, ellipse(-2, 64, 20)), (METAL, ellipse(-2, 52, 14)),
    (HOLE, ellipse(-2, 20, 8, -20, 5)),
    (RIM, ellipse(-2, 30, 17, 14, 17)), (HOLE, ellipse(-2, 15, 8, 17, 18)),
]
# Fill a 512 square, eight units clear of its edges.
xs, ys = zip(*(point for _, shape in SHAPES for point in shape))
SCALE = 496 / max(max(xs) - min(xs), max(ys) - min(ys))
MIDDLE = (max(xs) + min(xs)) / 2, (max(ys) + min(ys)) / 2
SHAPES = [(colour, [(round(256 + (x - MIDDLE[0]) * SCALE), round(256 + (y - MIDDLE[1]) * SCALE))
                    for x, y in simplify(shape)]) for colour, shape in SHAPES]


def path(points):
    return "M" + "L".join(f"{x} {y}" for x, y in points) + "Z"


def picture(size):
    big = 2048
    image = Image.new("RGBA", (big, big))
    draw = ImageDraw.Draw(image)
    for colour, points in SHAPES:
        draw.polygon([(x * big / 512, y * big / 512) for x, y in points], fill=colour)
    # Clear pixels keep the can's own colour, so shrinking leaves no dark fringe.
    solid = Image.new("RGBA", (big, big), BODY)
    solid.alpha_composite(image)
    solid.putalpha(image.getchannel("A"))
    return solid.resize((size, size), Image.LANCZOS)


def write(file, text):
    file.write_bytes(text.encode())


body = "".join(f'<path fill="{colour}" d="{path(points)}"/>' for colour, points in SHAPES)
write(LAUNCHER / "public/brand/cider.svg",
      f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512">{body}</svg>\n')
silhouette = "".join(path(points) for _, points in (SHAPES[0], *SHAPES[4:6], *SHAPES[7:9]))
write(LAUNCHER / "src/can-mark.ts", f"""// Made by launcher/brand/make-can.py.
/** The can-shaped C in its own colours, on a 512 by 512 square. */
export const canMark = '{body}'
/** Its outline alone. */
export const canOutline = '{silhouette}'
""")
rows = "\n".join(f"    (Rgb::hex(0x{colour[1:]}), &[\n        "
                 + "\n        ".join(" ".join(f"({x}, {y})," for x, y in points[i:i + 9])
                                     for i in range(0, len(points), 9)) + "\n    ]),"
                 for colour, points in SHAPES)
write(LAUNCHER.parent / "crates/larp-overlay/src/can.rs", f"""//! Made by launcher/brand/make-can.py: the can-shaped C, on a 512 by 512 square.

use crate::theme::Rgb;

pub(crate) const CAN: &[(Rgb, &[(i16, i16)])] = &[
{rows}
];
""")
picture(256).save(LAUNCHER / "src-tauri/icons/icon.png")
sizes = [16, 24, 32, 48, 64, 128, 256]
frames = [picture(size) for size in sizes]
frames[-1].save(LAUNCHER / "src-tauri/icons/icon.ico", sizes=[(s, s) for s in sizes], append_images=frames[:-1])
