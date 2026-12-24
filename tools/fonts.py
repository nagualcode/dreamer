"""Cuts the panel's two typefaces out of National Park (SIL Open Font License 1.1).

    python3 tools/fonts.py national-park-latin-wght-normal.woff2

The source is in the npm package `@fontsource-variable/national-park`: letters as a router cuts them
into wood, which is also how they look printed on a circuit board. Only the ones the panel needs
stay, at two weights, with the kerning as the plain `kern` table that egui reads. Needs fonttools,
brotli and uharfbuzz.
"""
import sys
import tempfile
from pathlib import Path

import uharfbuzz as hb
from fontTools import subset
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.tables._k_e_r_n import KernTable_format_0
from fontTools.varLib import instancer

OUT = Path(__file__).resolve().parents[1] / "vendor/epaint_default_fonts/fonts"
LETTERS = "".join(map(chr, range(32, 127))) + "−±×–—’“”·…°"


def keep(font, tables):
    o = subset.Options(layout_features=["kern"] if tables else [], hinting=False, name_IDs=[0, 1, 2, 3, 4, 5, 6, 13, 14], notdef_outline=True)
    if not tables:
        o.drop_tables += ["GPOS", "GSUB", "GDEF", "BASE", "STAT"]
    s = subset.Subsetter(o)
    s.populate(text=LETTERS)
    s.subset(font)
    font.flavor = None
    return font


def kerning(path):
    """What the shaper would add between any two letters, font units."""
    font, glyph = hb.Font(hb.Face(path.read_bytes())), TTFont(path).getBestCmap()

    def width(text, kern):
        b = hb.Buffer()
        b.add_str(text)
        b.guess_segment_properties()
        hb.shape(font, b, {"kern": kern, "liga": False})
        return sum(p.x_advance for p in b.glyph_positions)

    letters = [c for c in LETTERS if c.isalnum() or c in " .,'’-–"]
    pairs = {(glyph[ord(a)], glyph[ord(b)]): int(width(a + b, True) - width(a + b, False)) for a in letters for b in letters}
    return {k: v for k, v in pairs.items() if abs(v) >= 16}


def cut(source, name, family, **axes):
    with tempfile.TemporaryDirectory() as d:
        whole = Path(d) / "whole.ttf"
        keep(TTFont(source), True).save(whole)
        instancer.instantiateVariableFont(TTFont(whole), axes).save(whole)
        pairs = kerning(whole)
        font = keep(TTFont(whole), False)
    table = KernTable_format_0()
    table.version, table.coverage, table.apple, table.tupleIndex, table.kernTable = 0, 1, False, None, pairs
    font["kern"] = newTable("kern")
    font["kern"].version, font["kern"].kernTables = 0, [table]
    called = {1: family, 3: f"{family} (cut from National Park)", 4: family, 6: family.replace(" ", "")}
    for record in font["name"].names:
        record.string = called.get(record.nameID, record.toUnicode())
    font.save(OUT / name)
    print(f"{name}: {(OUT / name).stat().st_size} bytes, {len(pairs)} kerning pairs")


cut(sys.argv[1], "text.ttf", "D-Town Text", wght=580)
cut(sys.argv[1], "display.ttf", "D-Town Display", wght=800)
