"""Give the shared language data (a craft-i18n checkout) our app names, as our source code has them.

The catalogs store each sentence by its original English wording ("About PdfCraft"). Our code asks
for "About PilotPDF", so without this the sentence would not be found and would stay in English.
Only the text inside the catalogs changes; their file names stay as the build expects them.
Usage: python .github/rebrand-catalogs.py <craft-i18n checkout>
"""
import pathlib
import sys

NAMES = {
    "EffectCraft": "PilotFX", "PhotoCraft": "PilotPhoto", "LightCraft": "PilotLight", "VectorCraft": "PilotVector",
    "DesignCraft": "PilotDesign", "FigCraft": "PilotFrame", "DeckCraft": "PilotDeck", "FilmCraft": "PilotFilm",
    "AniCraft": "PilotAnimate", "SoundCraft": "PilotSound", "WordCraft": "PilotWord", "GridCraft": "PilotGrid",
    "PdfCraft": "PilotPDF", "CADCraft": "PilotCAD", "SolidCraft": "PilotSolid", "TextureCraft": "PilotTexture",
    "MaterialCraft": "PilotMaterial", "MailCraft": "PilotMail", "ArtCraft": "DeskPilot",
}


def variants(old, new):
    yield old, new
    yield old.upper(), new.upper()
    yield old.lower(), new.lower()
    yield old.capitalize(), new.capitalize()
    yield old[0].lower() + old[1:], new[0].lower() + new[1:]


PAIRS = sorted({p for o, n in NAMES.items() for p in variants(o, n)}, key=lambda p: -len(p[0]))

root = pathlib.Path(sys.argv[1]) / "locales"
changed = 0
for f in root.rglob("*.tsv"):
    text = f.read_text(encoding="utf-8")
    new = text
    for old, ours in PAIRS:
        new = new.replace(old, ours)
    if new != text:
        f.write_text(new, encoding="utf-8", newline="")
        changed += 1
print(f"catalogs with our names: {changed}")
