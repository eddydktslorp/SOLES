"""Copia las capturas de Robolectric y arma la hoja de contacto de Android.

Uso, desde la raíz del repo:
    python scripts/make-contact-sheet.py
"""

from pathlib import Path
import shutil

from PIL import Image, ImageDraw, ImageFont


ROOT = Path(__file__).resolve().parent.parent
SCREENSHOTS = ROOT / "android" / "app" / "build" / "screenshots"
DEST = ROOT / "docs" / "capturas" / "android"
FONTS = ROOT / "android" / "app" / "src" / "main" / "res" / "font"

BG = "#0B1020"
INK = "#F5F3EC"
MUTED = "#9AA7BF"
ACCENT = "#C7F36B"
BORDER = "#2A3652"

SHEETS = [
    ("00-primera-vez.png", "Primera vez"),
    ("01-inicio.png", "Inicio"),
    ("02-movimientos.png", "Movimientos"),
    ("03-plan.png", "Plan mensual"),
    ("04-ajustes.png", "Ajustes y hub"),
    ("05-tras-guardar.png", "Alta sin conexión"),
    ("06-apoyo.png", "Apoyo: QR y botón para Yape"),
]


def font(name: str, size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(str(FONTS / name), size)


def main() -> None:
    DEST.mkdir(parents=True, exist_ok=True)
    for filename, _ in SHEETS:
        shutil.copyfile(SCREENSHOTS / filename, DEST / filename)

    margin_x, gap, cols = 32, 24, 3
    target_width = 1272
    cell_w = (target_width - 2 * margin_x - gap * (cols - 1)) // cols
    rows = (len(SHEETS) + cols - 1) // cols
    header_h, label_h, row_gap, bottom = 138, 60, 26, 32
    source_w, source_h = Image.open(SCREENSHOTS / SHEETS[0][0]).size
    cell_h = round(cell_w * source_h / source_w)
    width = 2 * margin_x + cols * cell_w + (cols - 1) * gap
    height = header_h + rows * (cell_h + label_h) + (rows - 1) * row_gap + bottom

    canvas = Image.new("RGB", (width, height), BG)
    draw = ImageDraw.Draw(canvas)
    draw.text((margin_x, 20), "SOLES · Android", font=font("sora_bold.ttf", 58), fill=INK)
    draw.text(
        (margin_x, 96),
        "SOLES · Kotlin + Jetpack Compose · capturas reales con Robolectric (390 × 844 dp)",
        font=font("manrope_medium.ttf", 21),
        fill=MUTED,
    )

    for index, (filename, label) in enumerate(SHEETS):
        col, row = index % cols, index // cols
        x = margin_x + col * (cell_w + gap)
        y = header_h + row * (cell_h + label_h + row_gap)
        shot = Image.open(SCREENSHOTS / filename).convert("RGB")
        shot = shot.resize((cell_w, cell_h), Image.Resampling.LANCZOS)
        mask = Image.new("L", (cell_w, cell_h), 0)
        ImageDraw.Draw(mask).rounded_rectangle((0, 0, cell_w - 1, cell_h - 1), radius=22, fill=255)
        canvas.paste(shot, (x, y), mask)
        draw.rounded_rectangle(
            (x, y, x + cell_w - 1, y + cell_h - 1), radius=22, outline=BORDER, width=1
        )
        draw.text((x + 4, y + cell_h + 13), label, font=font("manrope_semibold.ttf", 23), fill=INK)
        draw.text(
            (x + 4, y + cell_h + 43),
            f"{index + 1:02d}",
            font=font("sora_semibold.ttf", 12),
            fill=ACCENT,
        )

    output = DEST / "contacto.png"
    canvas.save(output, optimize=True)
    print(f"{output} ({width}x{height})")
    print(f"{len(SHEETS)} capturas copiadas a {DEST}")


if __name__ == "__main__":
    main()
