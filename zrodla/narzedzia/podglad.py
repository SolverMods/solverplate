# -*- coding: utf-8 -*-
"""Podgląd kroju: arkusz wszystkich znaków każdego zestawu (kontrola konstrukcji)."""
import sys, math
from PIL import Image, ImageDraw
import kroj

ZNAKI = "ABCDEFGHIJKLMNOPRSTUVWXYZ0123456789"


def rysuj(geom, H, skala, W=None, kolor=255, tlo=0, ss=4):
    maxx = geom.bounds[2]
    w = int(math.ceil((W if W else maxx) * skala)) + 2
    h = int(math.ceil(H * skala)) + 2
    im = Image.new("L", (w * ss, h * ss), tlo)
    d = ImageDraw.Draw(im)
    for pol in kroj.wielokaty(geom):
        d.polygon([(x * skala * ss, (H - y) * skala * ss) for x, y in pol.exterior.coords], fill=kolor)
        for r in pol.interiors:
            d.polygon([(x * skala * ss, (H - y) * skala * ss) for x, y in r.coords], fill=tlo)
    return im.resize((w, h), Image.LANCZOS)


def arkusz(nazwa, skala, plik, zaokr=0.0, kol=13):
    g, m = kroj.zestaw(nazwa)
    obr = []
    for z in ZNAKI:
        ge = kroj.zaokraglij(g[z], zaokr) if zaokr else g[z]
        b = ge.bounds
        szer = m["Wc"] if z.isdigit() else m["W"]
        ok = ge.is_valid and b[0] > -0.01 and b[1] > -0.01 and b[3] < m["H"] + 0.01 and b[2] < szer + 0.01
        print(f"{nazwa} {z}: x {b[0]:.2f}..{b[2]:.2f} y {b[1]:.2f}..{b[3]:.2f} pole {ge.area:.0f} czesci {len(kroj.wielokaty(ge))}"
              + ("" if ok else "   <-- UWAGA"))
        obr.append(rysuj(ge, m["H"], skala, W=max(szer, b[2])))
    wiersze = [obr[i:i + kol] for i in range(0, len(obr), kol)]
    Wc = max(sum(o.width + 14 for o in w) for w in wiersze) + 14
    Hc = sum(max(o.height for o in w) + 14 for w in wiersze) + 14
    S = Image.new("L", (Wc, Hc), 30)
    y = 14
    for w in wiersze:
        x = 14
        for o in w:
            S.paste(o, (x, y))
            x += o.width + 14
        y += max(o.height for o in w) + 14
    S.save(plik)


if __name__ == "__main__":
    out = sys.argv[1]
    arkusz("sam", 2.0, out + "/kroj_sam.png")
    arkusz("mot", 3.2, out + "/kroj_mot.png")
    arkusz("mrw", 4.6, out + "/kroj_mrw.png")
