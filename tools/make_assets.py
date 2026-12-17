#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL), mirroring the real
dark emerald/turquoise canopy-map UI of ARA 1007 Forest Atlas."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
W, H = 1280, 800
BG = (3, 16, 11)
PANEL = (10, 42, 30)
LINE = (46, 120, 92)
TXT = (236, 253, 245)
MUT = (159, 216, 189)
EM = (16, 185, 129)
TUR = (45, 212, 191)
CYAN = (34, 211, 238)
LIME = (163, 230, 53)

FRAGMENTS = [
    # name, x%, y%, radius, color
    ("Verde Alto", 22, 34, 58, EM),
    ("Rio Sombra", 34, 48, 48, EM),
    ("Nevoa Azul", 48, 22, 40, TUR),
    ("Alto Bruma", 58, 30, 34, TUR),
    ("Mare Verde", 14, 66, 38, CYAN),
    ("Salina Clara", 26, 78, 30, CYAN),
    ("Cerrado Luz", 52, 62, 44, LIME),
    ("Campo Aberto", 66, 72, 40, LIME),
    ("Bosque Claro", 72, 38, 36, (52, 211, 153)),
    ("Vale Frio", 82, 50, 44, (52, 211, 153)),
    ("Taiga Norte", 78, 14, 62, (103, 232, 249)),
    ("Lago Gelo", 90, 26, 50, (103, 232, 249)),
]


def font(size, bold=False):
    names = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for n in names:
        try:
            return ImageFont.truetype(n, size)
        except OSError:
            continue
    return ImageFont.load_default()


def rounded(d, box, radius, fill=None, outline=None, width=1):
    d.rounded_rectangle(box, radius=radius, fill=fill, outline=outline, width=width)


def draw_frame(selected=0, pulse=0):
    img = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(img, "RGBA")
    # ambient glows
    d.ellipse([-220, -260, 520, 260], fill=(16, 185, 129, 60))
    d.ellipse([860, -240, 1400, 220], fill=(34, 211, 238, 45))
    # header
    d.text((48, 36), "ARA 1007", font=font(44, True), fill=TUR)
    d.text((300, 36), "· Forest Atlas", font=font(44, True), fill=TXT)
    d.text((48, 94), "Biomes, species and trails on a dark canopy map — local & private.",
           font=font(20), fill=MUT)
    # language pills
    rounded(d, [1010, 40, 1232, 92], 26, fill=PANEL, outline=LINE, width=2)
    rounded(d, [1020, 48, 1082, 84], 18, fill=TUR)
    d.text((1036, 55), "EN", font=font(18, True), fill=(2, 44, 30))
    d.text((1104, 55), "PT", font=font(18, True), fill=MUT)
    d.text((1168, 55), "ES", font=font(18, True), fill=MUT)
    # KPI cards
    kpis = [("12", "Forest fragments"), ("116,470", "Hectares mapped"),
            ("7,600", "Species recorded"), ("344.7", "Km of trails")]
    for i, (v, label) in enumerate(kpis):
        x = 48 + i * 302
        rounded(d, [x, 140, x + 282, 238], 22, fill=PANEL, outline=LINE, width=2)
        d.text((x + 22, 158), v, font=font(40, True), fill=TXT)
        d.text((x + 22, 208), label, font=font(17), fill=MUT)
    # map card
    rounded(d, [48, 262, 852, 752], 28, fill=PANEL, outline=LINE, width=2)
    d.text((76, 284), "Canopy map", font=font(24, True), fill=TXT)
    mx, my, mw, mh = 76, 330, 748, 392
    rounded(d, [mx, my, mx + mw, my + mh], 20, fill=(6, 35, 26))
    for gx in range(mx + 48, mx + mw, 48):
        d.line([gx, my + 6, gx, my + mh - 6], fill=(110, 231, 183, 26))
    for gy in range(my + 48, my + mh, 48):
        d.line([mx + 6, gy, mx + mw - 6, gy], fill=(110, 231, 183, 26))
    for i, (name, fx, fy, r, color) in enumerate(FRAGMENTS):
        cx, cy = mx + fx * mw / 100, my + fy * mh / 100
        rr = r * 0.78 + (pulse if i == selected else 0)
        d.ellipse([cx - rr, cy - rr * 0.8, cx + rr, cy + rr * 0.8],
                  fill=color + (205,), outline=(236, 253, 245, 160), width=2)
        if i == selected:
            d.ellipse([cx - rr - 7, cy - rr * 0.8 - 7, cx + rr + 7, cy + rr * 0.8 + 7],
                      outline=(255, 255, 255), width=3)
        tw = d.textlength(name, font=font(12, True))
        d.text((cx - tw / 2, cy - 8), name, font=font(12, True), fill=TXT)
    # nearest pin near Verde Alto
    px, py = mx + 30 * mw / 100, my + 40 * mh / 100
    d.ellipse([px - 9, py - 9, px + 9, py + 9], fill=(255, 255, 255), outline=CYAN, width=4)
    # detail card
    name = FRAGMENTS[selected][0]
    rounded(d, [876, 262, 1232, 752], 28, fill=PANEL, outline=LINE, width=2)
    d.text((904, 284), "Fragment file", font=font(24, True), fill=TXT)
    rounded(d, [904, 330, 1086, 366], 18, fill=(45, 212, 191, 40), outline=LINE, width=2)
    d.text((922, 338), "Tropical rainforest", font=font(15, True), fill=TUR)
    d.text((904, 382), name, font=font(34, True), fill=TXT)
    rows = [("Area", "18,400 ha"), ("Canopy cover", "94%"),
            ("Elevation", "320 m"), ("Species", "1,280"),
            ("Trails", "42.6 km"), ("Protection", "Strict reserve")]
    for i, (k, v) in enumerate(rows):
        x = 904 + (i % 2) * 158
        y = 438 + (i // 2) * 84
        rounded(d, [x, y, x + 146, y + 70], 16, fill=(3, 24, 17), outline=LINE, width=1)
        d.text((x + 12, y + 10), k, font=font(13), fill=MUT)
        d.text((x + 12, y + 34), v, font=font(18 if len(v) <= 11 else 15, True), fill=TXT)
    d.text((904, 700), "kapok · jaguar · scarlet macaw", font=font(16), fill=MUT)
    return img


def main():
    ASSETS.mkdir(exist_ok=True)
    draw_frame(selected=0).save(ASSETS / "print.png")
    frames = []
    for step in range(14):
        sel = [0, 0, 2, 2, 4, 4, 6, 6, 8, 8, 10, 10, 0, 0][step]
        frames.append(draw_frame(selected=sel, pulse=3 if step % 2 else 0))
    frames[0].save(
        ASSETS / "demo.gif", save_all=True, append_images=frames[1:],
        duration=420, loop=0,
    )
    print("wrote", ASSETS / "print.png", "and", ASSETS / "demo.gif")


if __name__ == "__main__":
    main()
