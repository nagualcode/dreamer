"""Makes the pictures of the documents from those the tests take.

    DTOWN_SHOTS=shots cargo test --lib -- --ignored pictures
    python3 tools/pictures.py shots

Look at all of them before you commit three. Flat colours and soft shadows
get by with 256 colours, at a third of the size, when somebody picks them well.
Needs Pillow and imagequant.
"""
import sys
from pathlib import Path

import imagequant
from PIL import Image

SHOTS, DOCS = Path(sys.argv[1]), Path(__file__).resolve().parents[1] / "docs"


def shot(name, width):
    im = Image.open(SHOTS / f"{name}.png").convert("RGB")
    return im.resize((width, round(im.height * width / im.width)), Image.LANCZOS)


def keep(im, name):
    imagequant.quantize_pil_image(im, dithering_level=0.8, max_colors=256).save(DOCS / name)


keep(shot("panel", 1440), "panel.png")
keep(shot("list", 1440), "directory.png")

# The six districts, three by two.
boards = [shot(name, 640) for name in ("panel", "warehouse", "minneapolis", "memphis", "kingston", "newyork")]
gap, (w, h) = 12, boards[0].size
wall = Image.new("RGB", (3 * w + 2 * gap, 2 * h + gap), "white")
for k, im in enumerate(boards):
    wall.paste(im, (k % 3 * (w + gap), k // 3 * (h + gap)))
keep(wall, "boards.png")
