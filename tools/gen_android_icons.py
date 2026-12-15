#!/usr/bin/env python3
"""Generate the Android launcher icons from brand/lazboring-logo.png.

    pip install pillow && python3 tools/gen_android_icons.py

Writes crates/app/android/res/mipmap-*/ (adaptive foreground + legacy icons) and
brand/lazboring-icon-512.png. The logo is colour-keyed against its flat background so the
mark becomes a transparent foreground layer; the adaptive background is that same colour.
"""
from pathlib import Path
from PIL import Image
import numpy as np

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "brand" / "lazboring-logo.png"
RES = ROOT / "crates" / "app" / "android" / "res"
BG = (16, 24, 32)

# density -> scale (1 dp = scale px)
DENS = {"mdpi": 1.0, "hdpi": 1.5, "xhdpi": 2.0, "xxhdpi": 3.0, "xxxhdpi": 4.0}


def key_mark() -> Image.Image:
    """Return the mark as an RGBA image (flat background -> alpha 0), cropped to its bbox."""
    px = np.asarray(Image.open(SRC).convert("RGB")).astype(np.float64)
    bg = np.array(BG, dtype=np.float64)
    slate = np.array((148, 163, 184), dtype=np.float64)
    coral = np.array((255, 122, 89), dtype=np.float64)
    d = px - bg
    out = np.zeros(px.shape[:2] + (4,), dtype=np.float64)
    best_a = np.zeros(px.shape[:2])
    best_err = np.full(px.shape[:2], 1e18)
    for f in (slate, coral):
        v = f - bg
        a = np.clip((d @ v) / (v @ v), 0, 1)
        err = ((px - (bg + a[..., None] * v)) ** 2).sum(-1)
        take = err < best_err
        best_err = np.where(take, err, best_err)
        best_a = np.where(take, a, best_a)
        out[..., :3] = np.where(take[..., None], f, out[..., :3])
    out[..., 3] = best_a * 255
    out[out[..., 3] < 2] = 0
    img = Image.fromarray(out.round().astype(np.uint8), "RGBA")
    return img.crop(img.getchannel("A").getbbox())


def resize(img: Image.Image, size) -> Image.Image:
    return img.convert("RGBa").resize(size, Image.LANCZOS).convert("RGBA")


def place(mark: Image.Image, canvas: int, frac: float, bg=None) -> Image.Image:
    """Centre the mark so its longest side is `frac` of the canvas."""
    k = canvas * frac / max(mark.size)
    m = resize(mark, (max(1, round(mark.width * k)), max(1, round(mark.height * k))))
    base = Image.new("RGBA", (canvas, canvas), bg if bg else (0, 0, 0, 0))
    base.alpha_composite(m, ((canvas - m.width) // 2, (canvas - m.height) // 2))
    return base


def rounded(img: Image.Image, radius_frac: float) -> Image.Image:
    from PIL import ImageDraw
    s = img.width * 4
    mask = Image.new("L", (s, s), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, s - 1, s - 1), radius=int(s * radius_frac), fill=255)
    mask = mask.resize(img.size, Image.LANCZOS)
    out = img.copy()
    out.putalpha(mask)
    return out


def main():
    mark = key_mark()
    for name, s in DENS.items():
        d = RES / f"mipmap-{name}"
        d.mkdir(parents=True, exist_ok=True)
        # adaptive icon: 108dp canvas, mark ~50% (safe zone is the central 66dp)
        place(mark, round(108 * s), 0.50).save(d / "ic_launcher_foreground.png", optimize=True)
        # legacy / fallback icons: 48dp
        full = place(mark, round(48 * s), 0.56, bg=BG + (255,))
        rounded(full, 0.22).save(d / "ic_launcher.png", optimize=True)
        circ = place(mark, round(48 * s), 0.52, bg=BG + (255,))
        rounded(circ, 0.5).save(d / "ic_launcher_round.png", optimize=True)
    place(mark, 512, 0.54, bg=BG + (255,)).convert("RGB").save(ROOT / "brand" / "lazboring-icon-512.png", optimize=True)
    print("mark bbox size:", mark.size)


if __name__ == "__main__":
    main()
