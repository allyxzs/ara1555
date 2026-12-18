#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#f59e0b"; ACCENT2 = "#f97316"; HERO = "timer"
TITLE = "ARA 1555 · Public Hearing Planner"; HEADLINE = "microphone podium timer"
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (10, 14, 20)); d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(10+8*y//H, 14+12*y//H, 20+16*y//H))
    d.ellipse([-180, -220, 420, 320], fill=hx(ACCENT)+(52,))
    d.ellipse([820, 420, 1360, 900], fill=hx(ACCENT2)+(42,))
    d.rounded_rectangle([48, 36, 640, 92], 28, fill=(255,255,255,18), outline=(255,255,255,45))
    d.text((72, 50), TITLE, font=font(25, True), fill=(242,246,250))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i*72
        d.rounded_rectangle([x, 36, x+60, 92], 28, fill=hx(ACCENT) if i == 0 else (255,255,255,20))
        d.text((x+16, 52), lab, font=font(20, True), fill=(16,19,26) if i == 0 else (220,235,245))
    d.text((52, 118), HEADLINE, font=font(30, True), fill=(242,250,255))
    d.rounded_rectangle([48, 180, 560, 690], 32, fill=(255,255,255,16), outline=(255,255,255,50), width=2)
    if HERO == "timer":
        d.pieslice([130, 240, 480, 590], -90, -90+245*t+120, fill=hx(ACCENT)+(220,))
        d.ellipse([162, 272, 448, 558], fill=(11,16,24))
        a = math.radians(-90+245*t+120)
        d.line([(305,415),(305+120*math.cos(a),415+120*math.sin(a))], fill=(255,255,255), width=7)
        d.text((248, 392), "18:20", font=font(52, True), fill=(255,255,255))
    elif HERO == "scroll":
        d.rounded_rectangle([120, 230, 490, 650], 18, fill=(255,248,236))
        for i in range(6):
            y = 290 + i*52
            pts = [(150+j*4, y+10*math.sin(j/5+i)) for j in range(70)]
            d.line(pts, fill=hx(ACCENT), width=5)
        d.text((150, 600), "83.8%", font=font(48, True), fill=(58,36,48))
    elif HERO == "binder":
        for i in range(4):
            d.rounded_rectangle([96, 240+i*104, 140, 330+i*104], 12, fill=hx(ACCENT)+(140+i*35,))
        d.rounded_rectangle([140, 220, 510, 660], 18, fill=(255,255,255,22), outline=(255,255,255,60), width=2)
        for i in range(7):
            y = 300 + i*48
            d.line([(180, y), (470, y)], fill=(255,255,255,70), width=3)
            d.rounded_rectangle([180, y-22, 204, y+2], 5, outline=hx(ACCENT), width=4)
        d.text((180, 236), "38%", font=font(48, True), fill=(255,255,255))
    elif HERO == "circle":
        d.ellipse([120, 230, 490, 600], outline=hx(ACCENT), width=10)
        for i in range(8):
            a = math.radians(i*45 + 18*t)
            x, y = 305+185*math.cos(a), 415+185*math.sin(a)
            d.ellipse([x-22, y-22, x+22, y+22], fill=hx(ACCENT2))
        d.text((238, 388), "84/120", font=font(46, True), fill=(255,255,255))
    else:  # awning
        for i in range(8):
            x = 96 + i*52
            d.rectangle([x, 230, x+52, 310], fill=hx(ACCENT) if i % 2 == 0 else (255,247,224))
            d.pieslice([x, 284, x+52, 336], 0, 180, fill=hx(ACCENT) if i % 2 == 0 else (255,247,224))
        d.rounded_rectangle([120, 380, 490, 650], 16, fill=(255,255,255,20), outline=(255,255,255,55), width=2)
        for i in range(3):
            y = 470 + i*60
            d.line([(150, y), (460, y)], fill=(201,138,61), width=10)
        d.text((150, 396), "25%", font=font(48, True), fill=(255,255,255))
    # KPI cards + rows
    for i, (lab, val) in enumerate([("SCORE", str(int(40+50*t))), ("ITEMS", "8"), ("ALERTS", "2"), ("LOCAL", "127.0.0.1")]):
        x = 600 + (i % 2)*272; y = 180 + (i//2)*150
        d.rounded_rectangle([x, y, x+252, y+130], 24, fill=(255,255,255,16), outline=(255,255,255,45), width=2)
        d.text((x+24, y+20), lab, font=font(18, True), fill=(168,182,196))
        d.text((x+24, y+52), val, font=font(40, True), fill=hx(ACCENT))
    for i in range(4):
        y = 500 + i*48
        d.rounded_rectangle([600, y, 1152, y+38], 14, fill=(255,255,255,14))
        d.rectangle([600, y, 608, y+38], fill=hx(ACCENT))
        d.rounded_rectangle([628, y+12, 628+int((300-i*40)*(0.4+0.6*t)), y+26], 7, fill=hx(ACCENT)+(200,))
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.65).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True, append_images=frames[1:], duration=140, loop=0)
    print("wrote assets/print.png and assets/demo.gif")
if __name__ == "__main__":
    main()
