#!/usr/bin/env python3
"""Convert the raw .rgba dumps written by `examples/shot.rs` (390x844) into PNG files.

Usage: python3 tools/rgba2png.py <dir> [width height]
"""
import sys, pathlib
from PIL import Image

d = pathlib.Path(sys.argv[1])
w, h = (int(sys.argv[2]), int(sys.argv[3])) if len(sys.argv) > 3 else (390, 844)
for f in sorted(d.glob("*.rgba")):
    raw = f.read_bytes()
    # The renderer writes premultiplied RGBA; the UI is opaque so alpha is 255 everywhere.
    Image.frombytes("RGBA", (w, h), raw).convert("RGB").save(f.with_suffix(".png"))
print("ok")
