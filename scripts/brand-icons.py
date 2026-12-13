#!/usr/bin/env python3
"""Sudomail's app icons and disk-image background.

The icon is the layered eclipse-and-flap design the app has always used, in Sudomail's
palette: a mint-to-blue corona over a deep disc, and the flap in ink (light) or mint
(dark). The layered macOS icon in assets/AppIcon.icon carries the same colours; this
script keeps every raster copy of it in step:

    python scripts/brand-icons.py

It needs Pillow and NumPy (pip install pillow numpy), and writes:

    assets/app-icon{,-dark}.png, -36, -56          the window and taskbar pictures
    assets/app-icons/sudomail{,-dark}.png          the Dock thumbnails (with their margin)
    assets/windows/sudomail.ico                    Explorer, the taskbar, Settings > Apps
    linux/icons/*/com.sudomail.app.png             the Linux package's icons
    .github/assets/app-icon-512.png, icon-*.png    the README's icons
    core/crates/sudomail-core/assets/app-icon*.png the engine's sign-in page
    assets/dmg/background{,@2x}.png                the disk image's backdrop
"""

from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent.parent

# Light and dark: background (top, bottom), the three glow orbs, the rim's gradient,
# the disc and the flap.
THEMES = {
    "light": dict(
        bg=("#F7FFFC", "#D9EBFF"),
        orbs=[("#2EE6C4", 0.50), ("#4C7DFF", 0.40), ("#B7FF7A", 0.28)],
        rim=["#35E8C2", "#4C7DFF", "#B7FF7A"],
        disc="#08161E",
        flap="#0A1A24",
    ),
    "dark": dict(
        bg=("#0B2226", "#02070A"),
        orbs=[("#2EE6C4", 0.80), ("#4C7DFF", 0.55), ("#B7FF7A", 0.30)],
        rim=["#7CFFE0", "#4C7DFF", "#B7FF7A"],
        disc="#030B0D",
        flap="#E8FFF8",
    ),
}

# The icon's geometry on its 1024 canvas: the eclipse's rim and disc, the flap, and the
# corner radius of the square. The layered SVG in assets/AppIcon.icon has the same.
RIM = (512, 500, 300, 44)        # centre x, y; outer radius; thickness
DISC = (512, 500, 255)           # centre x, y; radius
FLAP = [(150, 630), (512, 787), (874, 630)]
FLAP_WIDTH = 64
CORNER = 232

SS = 2  # supersampling


def rgb(colour: str) -> tuple[int, int, int]:
    return tuple(int(colour[i : i + 2], 16) for i in (1, 3, 5))


def gradient(size: int, top: str, bottom: str) -> np.ndarray:
    a, b = np.array(rgb(top), float), np.array(rgb(bottom), float)
    t = np.linspace(0, 1, size)[:, None, None]
    return np.broadcast_to(a + (b - a) * t, (size, size, 3)).copy()


def rounded_mask(size: int, radius: float) -> Image.Image:
    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, size - 1, size - 1), radius=radius, fill=255)
    return mask


def radial(size: int, cx: float, cy: float, r: float) -> np.ndarray:
    y, x = np.mgrid[0:size, 0:size]
    d = np.hypot(x - cx, y - cy) / r
    return np.clip(1 - d, 0, 1) ** 1.3


def ring_mask(size: int, cx: float, cy: float, inner: float, outer: float) -> np.ndarray:
    y, x = np.mgrid[0:size, 0:size]
    d = np.hypot(x - cx, y - cy)
    return ((d >= inner) & (d <= outer)).astype(np.float32)


def blend(base: np.ndarray, colour: str, alpha: np.ndarray) -> np.ndarray:
    a = np.clip(alpha, 0, 1)[..., None]
    c = np.array(rgb(colour), float)
    return np.clip(base * (1 - a) + c * a, 0, 255)


def draw_icon(theme: dict, size: int = 1024) -> Image.Image:
    s = size * SS
    k = s / 1024

    # Background.
    canvas = gradient(s, *theme["bg"])
    for (colour, peak), (cx, cy, r) in zip(
        theme["orbs"], [(350, 660, 470), (700, 700, 400), (770, 820, 330)]
    ):
        canvas = blend(canvas, colour, radial(s, cx * k, cy * k, r * k) * peak)

    # The corona: a soft mint-blue glow around the rim.
    cx, cy, outer, _ = RIM
    glow = Image.fromarray(
        (ring_mask(s, cx * k, cy * k, outer * 0.82 * k, outer * 1.12 * k) * 255).astype(np.uint8)
    )
    glow = np.array(glow.filter(ImageFilter.GaussianBlur(34 * k))) / 255
    canvas = blend(canvas, theme["rim"][1], glow * (0.55 if theme is THEMES["light"] else 0.9))

    # The rim, in its three-stop gradient along the top-left to bottom-right diagonal.
    # Like the layered icon's arc, it ends where the flap crosses, rather than closing
    # under it.
    annulus = ring_mask(s, cx * k, cy * k, (outer - RIM[3]) * k, outer * k)
    y, x = np.mgrid[0:s, 0:s]
    annulus = annulus * np.clip((706 * k - y) / (14 * k), 0, 1)
    t = np.clip(
        ((x - 118 * k) * (920 - 118) + (y - 147 * k) * (934 - 147))
        / ((920 - 118) ** 2 + (934 - 147) ** 2)
        / k,
        0,
        1,
    )
    stops = [np.array(rgb(c), float) for c in theme["rim"]]
    rim_colour = np.where(
        (t < 0.5)[..., None],
        stops[0] + (stops[1] - stops[0]) * (t / 0.5)[..., None],
        stops[1] + (stops[2] - stops[1]) * ((t - 0.5) / 0.5)[..., None],
    )
    canvas = np.where(annulus[..., None] > 0, rim_colour, canvas)

    # The disc.
    dx, dy, dr = DISC
    disc = (np.hypot(x - dx * k, y - dy * k) <= dr * k).astype(np.float32)
    canvas = blend(canvas, theme["disc"], disc)

    # The flap: a wide, round-capped chevron over the eclipse's foot.
    flap = Image.new("L", (s, s), 0)
    pen = ImageDraw.Draw(flap)
    points = [(px * k, py * k) for px, py in FLAP]
    pen.line(points, fill=255, width=int(FLAP_WIDTH * k), joint="curve")
    for px, py in points:
        r = FLAP_WIDTH * k / 2
        pen.ellipse((px - r, py - r, px + r, py + r), fill=255)
    canvas = blend(canvas, theme["flap"], np.array(flap, float) / 255)

    # The rounded square, with everything outside it transparent.
    mask = rounded_mask(s, CORNER * k).resize((512, 512), Image.LANCZOS)
    icon = Image.fromarray(np.dstack([canvas, np.full((s, s), 255, np.uint8)]).astype(np.uint8))
    icon = icon.resize((512, 512), Image.LANCZOS)
    icon.putalpha(mask)
    return icon


def with_margin(icon: Image.Image, body: int, size: int) -> Image.Image:
    """The icon at `body` px, centred in a `size` px transparent square: the Dock's margin."""
    scaled = icon.resize((body, body), Image.LANCZOS)
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    out.alpha_composite(scaled, ((size - body) // 2, (size - body) // 2))
    return out


def resize(icon: Image.Image, size: int) -> Image.Image:
    return icon.resize((size, size), Image.LANCZOS)


def save_ico(icon: Image.Image, path: Path) -> None:
    sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    icon.resize((256, 256), Image.LANCZOS).save(path, format="ICO", sizes=sizes)


def stars(draw: ImageDraw.ImageDraw, size: tuple[int, int], count: int = 52) -> None:
    rng = np.random.default_rng(7)
    w, h = size
    for _ in range(count):
        x, y = rng.uniform(0, w), rng.uniform(0, h * 0.58)
        r = rng.uniform(0.5, 1.7)
        a = int(rng.uniform(18, 80))
        draw.ellipse((x - r, y - r, x + r, y + r), fill=(255, 255, 255, a))


def draw_dmg(size: tuple[int, int], scale: float) -> Image.Image:
    w, h = size
    canvas = gradient(max(w, h), "#0B1630", "#030610")[:h, :w]
    # Soft mint, blue and amber light along the bottom.
    for (colour, peak), (cx, cy, r) in [
        (("#2EE6C4", 0.40), (w * 0.40, h * 0.95, w * 0.55)),
        (("#4C7DFF", 0.36), (w * 0.70, h * 0.92, w * 0.50)),
        (("#FFB86B", 0.22), (w * 0.95, h * 0.82, w * 0.40)),
    ]:
        y, x = np.mgrid[0:h, 0:w]
        d = np.hypot((x - cx) / r, (y - cy) / r)
        canvas = blend(canvas, colour, np.clip(1 - d, 0, 1) ** 1.6 * peak)
    image = Image.fromarray(canvas.astype(np.uint8), "RGB").convert("RGBA")
    draw = ImageDraw.Draw(image)
    stars(draw, size)

    font_path = ROOT / "assets/fonts/Geist-Medium.ttf"
    font = ImageFont.truetype(str(font_path), max(11, round(13 * scale)))

    # "DRAG SUDOMAIL TO APPLICATIONS", tracked out like the original.
    text = "DRAG SUDOMAIL TO APPLICATIONS"
    tracking = 4.4 * scale
    widths = [draw.textlength(ch, font=font) for ch in text]
    total = sum(widths) + tracking * (len(text) - 1)
    x = (w - total) / 2
    y = 34 * scale
    for ch, width in zip(text, widths):
        draw.text((x, y), ch, font=font, fill=(199, 214, 230, 255))
        x += width + tracking

    # The dotted arrow between where the two icons sit.
    y = 190 * scale
    x = 268 * scale
    while x < 372 * scale:
        r = 1.5 * scale
        draw.ellipse((x - r, y - r, x + r, y + r), fill=(214, 226, 240, 230))
        x += 9 * scale
    pen_w = max(1, round(2 * scale))
    draw.line(
        [(374 * scale, (y - 10 * scale)), (390 * scale, y), (374 * scale, (y + 10 * scale))],
        fill=(226, 236, 248, 255),
        width=pen_w,
        joint="curve",
    )
    return image


def main() -> None:
    light = draw_icon(THEMES["light"])
    dark = draw_icon(THEMES["dark"])

    light.save(ROOT / "assets/app-icon.png")
    dark.save(ROOT / "assets/app-icon-dark.png")
    for size in (36, 56):
        resize(light, size).save(ROOT / f"assets/app-icon-{size}.png")
        resize(dark, size).save(ROOT / f"assets/app-icon-dark-{size}.png")

    with_margin(light, 412, 512).save(ROOT / "assets/app-icons/sudomail.png")
    with_margin(dark, 412, 512).save(ROOT / "assets/app-icons/sudomail-dark.png")

    save_ico(light, ROOT / "assets/windows/sudomail.ico")

    for size in (16, 32, 48, 64, 128, 256, 512):
        folder = ROOT / f"linux/icons/{size}x{size}"
        folder.mkdir(parents=True, exist_ok=True)
        resize(light, size).save(folder / "com.sudomail.app.png")

    github = ROOT / ".github/assets"
    resize(light, 512).save(github / "app-icon-512.png")
    resize(light, 256).save(github / "icon-light.png")
    resize(dark, 256).save(github / "icon-dark.png")

    engine = ROOT / "core/crates/sudomail-core/assets"
    resize(light, 192).save(engine / "app-icon.png")
    resize(dark, 192).save(engine / "app-icon-dark.png")

    draw_dmg((660, 400), 1.0).save(ROOT / "assets/dmg/background.png")
    draw_dmg((1320, 800), 2.0).save(ROOT / "assets/dmg/background@2x.png")


if __name__ == "__main__":
    main()
