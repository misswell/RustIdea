#!/usr/bin/env python3
"""Build the static GPUI faces OpenIDEA declares in its design tokens.

OpenIDEA ships Inter Variable and JetBrains Mono Variable through Fontsource.
GPUI registers static TTF/OTF faces, so this script instantiates the Latin
subset at the weights the workbench uses and writes normalised family/style
names. Source packages and licenses are recorded in README.md; no font outlines
are edited.
"""

from pathlib import Path

from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

REPO = Path(__file__).resolve().parents[2]
OPENIDEA = Path("/Users/guofeng/Code/solo/openidea")
OUT = REPO / "experiments/zed-poc/crates/workbench/assets/fonts/openidea"

FACES = [
    (
        "@fontsource-variable/inter/files/inter-latin-wght-normal.woff2",
        "Inter Variable",
        [(400, "Regular"), (500, "Medium"), (600, "SemiBold")],
    ),
    (
        "@fontsource-variable/jetbrains-mono/files/jetbrains-mono-latin-wght-normal.woff2",
        "JetBrains Mono",
        [(400, "Regular"), (700, "Bold")],
    ),
    (
        "@fontsource-variable/jetbrains-mono/files/jetbrains-mono-latin-wght-italic.woff2",
        "JetBrains Mono",
        [(400, "Italic")],
    ),
]


def rename(font: TTFont, family: str, style: str, weight: int) -> None:
    full = f"{family} {style}"
    postscript = f"{family.replace(' ', '')}-{style}"
    name = font["name"]
    for record in list(name.names):
        if record.nameID == 1:
            name.setName(family, 1, record.platformID, record.platEncID, record.langID)
        elif record.nameID == 2:
            name.setName(style, 2, record.platformID, record.platEncID, record.langID)
        elif record.nameID == 4:
            name.setName(full, 4, record.platformID, record.platEncID, record.langID)
        elif record.nameID == 6:
            name.setName(postscript, 6, record.platformID, record.platEncID, record.langID)
        elif record.nameID == 16:
            name.setName(family, 16, record.platformID, record.platEncID, record.langID)
        elif record.nameID == 17:
            name.setName(style, 17, record.platformID, record.platEncID, record.langID)
        elif record.nameID in (18, 21, 22):
            name.removeNames(nameID=record.nameID)
    font["OS/2"].usWeightClass = weight
    selection = font["OS/2"].fsSelection
    selection &= ~(1 | 5 | 6)
    if style == "Italic":
        selection |= 1
        font["head"].macStyle |= 2
    else:
        font["head"].macStyle &= ~2
    if weight >= 700:
        selection |= 32
        font["head"].macStyle |= 1
    else:
        font["head"].macStyle &= ~1
    if weight == 400 and style != "Italic":
        selection |= 64
    font["OS/2"].fsSelection = selection


def build() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for relative, family, weights in FACES:
        source = OPENIDEA / "node_modules" / relative
        for weight, style in weights:
            font = TTFont(source)
            font.flavor = None
            instantiateVariableFont(font, {"wght": weight}, inplace=True)
            rename(font, family, style, weight)
            file_name = f"{family.replace(' ', '')}-{style}.ttf"
            font.save(OUT / file_name)
            print(file_name)


if __name__ == "__main__":
    build()
