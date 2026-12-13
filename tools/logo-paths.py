#!/usr/bin/env python3
"""Turns the name in the logos of docs/bedienkonzept/logo/ from <text> into a filled <path>.

Usage: python3 -I tools/logo-paths.py NotoSans-Regular.ttf   (the SVGs then carry no text and look the same everywhere)
The approved drawing was made with Noto Sans Regular (the fallback in the old font-family list; the stroke start and the
lens position fit its widths, not those of Source Sans). Noto Sans is under the SIL Open Font License. Size, position and
letter spacing are those of the former <text>. Runs again on converted files: the name is taken from <title>.
"""
import re, sys
from pathlib import Path
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen

font = TTFont(sys.argv[1])
gs, cmap, hmtx = font.getGlyphSet(), font.getBestCmap(), font["hmtx"]
SIZE, X, Y, SPACING = 56, 8, 64, 9
scale = SIZE / font["head"].unitsPerEm

def outline(name):
    pen = SVGPathPen(gs, ntos=lambda v: ("%.2f" % v).rstrip("0").rstrip("."))
    x = X
    starts = {}
    for i, ch in enumerate(name):
        g = cmap[ord(ch)]
        gs[g].draw(TransformPen(pen, (scale, 0, 0, -scale, x, Y)))
        starts[i] = x
        x += hmtx[g][0] * scale + SPACING
    return pen.getCommands(), starts

for svg in sorted(Path("docs/bedienkonzept/logo").glob("*.svg")):
    s = svg.read_text()
    name = re.search(r"<title>([A-Z]+)</title>", s).group(1)
    m = re.search(r'  <(?:text [^>]*fill="([^"]+)"[^>]*>[A-Z]+</text>|path fill="([^"]+)" d="[^"]*"/>)', s)
    d, _ = outline(name)
    s = s.replace(m.group(0), f'  <path fill="{m.group(1) or m.group(2)}" d="{d}"/>')
    svg.write_text(s)
    print("converted:", svg.name)
