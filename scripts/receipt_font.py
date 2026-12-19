"""Regenerate the 12×25 printer glyphs from DejaVu Sans Mono (requires Pillow)."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf", 19)
chars = set(range(32, 127))
chars.update(ord(c) for c in "×·₫…–—ĂăÂâĐđÊêÔôƠơƯưÀÁÈÉÌÍÒÓÙÚÝàáèéìíòóùúýÃãÕõ")
chars.update(range(0x1EA0, 0x1EFA))
p = Path(__file__).resolve().parent.parent / "src" / "receipt_glyphs.txt"
with p.open("w") as f:
    for code in sorted(chars):
        im = Image.new("L", (12, 25))
        ImageDraw.Draw(im).text((0, 0), chr(code), font=font, fill=255)
        rows = [sum(1 << (11-x) for x in range(12) if im.getpixel((x,y)) >= 110) for y in range(25)]
        f.write(f"{code:04x}:" + "".join(f"{r:03x}" for r in rows) + "\n")
