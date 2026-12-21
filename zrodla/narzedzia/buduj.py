# -*- coding: utf-8 -*-
"""Buduje dane kroju dla aplikacji (src/kroj_dane.rs) oraz szablon czcionki (folder czcionka/):
   - tablice_pl.json                 - obrysy wszystkich znaków w mm
   - wzor_znakow_*.svg               - arkusze wzorów (samochodowe, motocyklowe, motorowerowe)
   - TabliceRejestracyjnePL-*.ttf    - czcionki do zainstalowania w systemie

Uruchomienie:  python buduj.py <folder_zrodla> <folder_czcionka>
"""
import sys, os, json, math
import numpy as np
import cv2
from shapely.geometry import Polygon
from shapely.geometry.polygon import orient
from shapely.ops import unary_union
from shapely import affinity
import kroj

ZNAKI = "ABCDEFGHIJKLMNOPRSTUVWXYZ0123456789"
ZAOKR = {"sam": 1.5, "mot": 1.2, "mrw": 1.0, "s76": 1.5, "m76": 1.2}
NAZWY = {"sam": "Samochodowe", "mot": "Motocyklowe", "mrw": "Motorowerowe",
         "s76": "Wzor1976", "m76": "Wzor1976-Motocyklowe"}
OPISY = {"sam": "znaki samochodowe", "mot": "znaki motocyklowe", "mrw": "znaki motorowerowe",
         "s76": "znaki samochodowe wz. 1976 (krój szeroki)", "m76": "znaki motocyklowe wz. 1976 (krój szeroki)"}
ZRODLA = {"sam": "Dz.U. 2024 poz. 1709, rys. 7", "mot": "Dz.U. 2024 poz. 1709, rys. 7", "mrw": "Dz.U. 2024 poz. 1709, rys. 7",
          "s76": "M.P. 1976 nr 14 poz. 67; Dz.U. 2017 poz. 2355, zał. 16", "m76": "M.P. 1976 nr 14 poz. 67; Dz.U. 2017 poz. 2355, zał. 16"}


def fmt(v):
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def sciezka(geom, H, tol=0.004):
    """Ścieżka SVG: y w dół, początek w lewym górnym rogu pola znaku."""
    geom = geom.simplify(tol)
    out = []
    for pol in kroj.wielokaty(geom):
        for ring in [pol.exterior] + list(pol.interiors):
            pts = list(ring.coords)[:-1]
            out.append("M" + "L".join(f"{fmt(x)} {fmt(H - y)}" for x, y in pts) + "Z")
    return "".join(out)


def przygotuj_zestaw(nazwa):
    g, m = kroj.zestaw(nazwa)
    wynik = []
    for z in ZNAKI:
        ge = g[z]
        minx = ge.bounds[0]
        if abs(minx) > 1e-6:
            ge = affinity.translate(ge, -minx, 0)
        szer = round(ge.bounds[2], 3)
        if m.get("pola_wg_znaku"):
            # wz. 1976: znaki rozstawiane wg własnej szerokości (M i W są szersze od pozostałych liter)
            pole, przes = szer, 0.0
        else:
            pole = m["Wc"] if z.isdigit() else m["W"]
            przes = m["zast"].get(z, (pole - szer) / 2)
        wynik.append(dict(znak=z, szer=szer, pole=pole, przes=round(przes, 3), geom=ge,
                          geom_z=kroj.zaokraglij(ge, ZAOKR[nazwa])))
    return wynik, m


# --------------------------------------------------------------------------- symbole z rysunków 3 i 4

def symbol(plik, szer_mm, wys_mm):
    im = cv2.imdecode(np.fromfile(plik, dtype=np.uint8), cv2.IMREAD_GRAYSCALE)
    s = 8
    up = cv2.resize(im, None, fx=s, fy=s, interpolation=cv2.INTER_CUBIC)
    up = cv2.GaussianBlur(up, (0, 0), 5)
    _, bw = cv2.threshold(up, 128, 255, cv2.THRESH_BINARY_INV)
    kont, hier = cv2.findContours(bw, cv2.RETR_CCOMP, cv2.CHAIN_APPROX_NONE)
    pols = []
    for i, c in enumerate(kont):
        if hier[0][i][3] != -1 or len(c) < 8:
            continue
        ext = [(float(p[0][0]), float(p[0][1])) for p in c]
        holes = []
        j = hier[0][i][2]
        while j != -1:
            if len(kont[j]) >= 8 and cv2.contourArea(kont[j]) > 60 * s:
                holes.append([(float(p[0][0]), float(p[0][1])) for p in kont[j]])
            j = hier[0][j][0]
        p = Polygon(ext, holes).buffer(0)
        if p.area > 2000 * s:
            pols.append(p)
    g = unary_union(pols)
    minx, miny, maxx, maxy = g.bounds
    sk = szer_mm / (maxx - minx)
    g = affinity.translate(g, -minx, -miny)
    g = affinity.scale(g, sk, sk, origin=(0, 0))
    g = g.simplify(0.03)
    print(f"  symbol {os.path.basename(plik)}: {g.bounds[2]:.1f} x {g.bounds[3]:.1f} mm (wzór {szer_mm} x {wys_mm})")
    out = []
    for pol in kroj.wielokaty(g):
        for ring in [pol.exterior] + list(pol.interiors):
            pts = list(ring.coords)[:-1]
            out.append("M" + "L".join(f"{fmt(x)} {fmt(y)}" for x, y in pts) + "Z")
    return "".join(out), round(g.bounds[2], 2), round(g.bounds[3], 2)


def znak_pl():
    """Litery PL z rysunku 8: wysokość 20, grubość 4, P szer. 13,5 (brzuszek wys. 11,25), L szer. 11,25; całość 27."""
    H, k = 20.0, 4.0
    p = kroj.lit_P(13.5, H, k, 11.25 / 2)
    l = affinity.translate(kroj.lit_L(11.25, H, k, 11.25), 27 - 11.25, 0)
    return sciezka(kroj.suma(p, l), H)


def gwiazda():
    """Gwiazda pięcioramienna wpisana w okrąg o promieniu 1, ramieniem do góry (y w dół)."""
    pts = []
    rw = math.sin(math.radians(18)) / math.sin(math.radians(126))
    for i in range(10):
        r = 1.0 if i % 2 == 0 else rw
        a = math.radians(-90 + i * 36)
        pts.append((r * math.cos(a), r * math.sin(a)))
    return "M" + "L".join(f"{x:.4f} {y:.4f}" for x, y in pts) + "Z"


# --------------------------------------------------------------------------- zapis

def zapisz_rust(plik, zestawy, symbole):
    w = []
    w.append("// PLIK GENEROWANY przez narzedzia/buduj.py - nie edytować ręcznie.")
    w.append("// Krój znaków wg rys. 7 i 27 załącznika nr 12 do rozporządzenia MI z 8.11.2024 (Dz.U. 2024 poz. 1709).")
    w.append("// Zestawy S76 i M76 - krój szeroki tablic wz. 1976 (M.P. 1976 nr 14 poz. 67; Dz.U. 2017 poz. 2355, zał. 16).")
    w.append("// Współrzędne w milimetrach, y w dół, początek w lewym górnym rogu znaku.")
    w.append("")
    w.append("pub struct Glif {\n    pub znak: char,\n    /// szerokość samego znaku\n    #[allow(dead_code)]\n    pub szer: f32,\n    /// przesunięcie znaku od lewej krawędzi pola (prostokąta opisanego / zastępczego)\n    pub przes: f32,\n    /// obrys o ostrych narożach (wzór)\n    pub d: &'static str,\n    /// obrys z narożami zaokrąglonymi jak po tłoczeniu (rys. 5)\n    pub dz: &'static str,\n}")
    w.append("")
    w.append("pub struct Kroj {\n    pub wys: f32,\n    pub szer_lit: f32,\n    pub szer_cyf: f32,\n    pub glify: &'static [Glif],\n}")
    w.append("")
    for nazwa, (lista, m) in zestawy.items():
        w.append(f"pub static KROJ_{nazwa.upper()}: Kroj = Kroj {{")
        w.append(f"    wys: {m['H']:.1f},\n    szer_lit: {m['W']:.1f},\n    szer_cyf: {m['Wc']:.1f},\n    glify: &[")
        for e in lista:
            w.append(f"        Glif {{ znak: '{e['znak']}', szer: {e['szer']:.3f}, przes: {e['przes']:.3f},")
            w.append(f"            d: \"{sciezka(e['geom'], m['H'])}\",")
            w.append(f"            dz: \"{sciezka(e['geom_z'], m['H'], tol=0.006)}\" }},")
        w.append("    ],\n};\n")
    for nazwa, (d, sw, sh) in symbole.items():
        w.append(f"/// {nazwa}: {sw} x {sh} mm")
        w.append(f"pub const {nazwa}: &str = \"{d}\";")
        w.append(f"pub const {nazwa}_WYM: (f32, f32) = ({sw:.2f}, {sh:.2f});\n")
    w.append(f"/// Litery PL eurobandu (27 x 20 mm, rys. 8)\npub const ZNAK_PL: &str = \"{znak_pl()}\";\n")
    w.append(f"/// Gwiazda pięcioramienna o promieniu 1\npub const GWIAZDA: &str = \"{gwiazda()}\";")
    open(plik, "w", encoding="utf-8", newline="\n").write("\n".join(w) + "\n")
    print("zapisano", plik, os.path.getsize(plik) // 1024, "KB")


def zapisz_json(plik, zestawy):
    dane = {"opis": "Krój znaków polskich tablic rejestracyjnych (Dz.U. 2024 poz. 1709, zał. 12, rys. 7 i 27; "
                    "zestawy s76 i m76 - wzór 1976: M.P. 1976 nr 14 poz. 67 oraz Dz.U. 2017 poz. 2355, zał. 16). "
                    "Wymiary w mm; ścieżki SVG, y w dół, początek w lewym górnym rogu znaku.", "zestawy": {}}
    for nazwa, (lista, m) in zestawy.items():
        dane["zestawy"][nazwa] = {
            "nazwa": NAZWY[nazwa], "wysokosc": m["H"], "szerokosc_liter": m["W"], "szerokosc_cyfr": m["Wc"],
            "grubosc_liter": m["k"], "grubosc_cyfr": m["kc"],
            "znaki": {e["znak"]: {"szerokosc": e["szer"], "pole": e["pole"], "przesuniecie": e["przes"],
                                  "sciezka": sciezka(e["geom"], m["H"]),
                                  "sciezka_zaokraglona": sciezka(e["geom_z"], m["H"], tol=0.006)} for e in lista}}
    json.dump(dane, open(plik, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("zapisano", plik)


def zapisz_svg(plik, nazwa, lista, m):
    H = m["H"]
    kol = 9
    odst = H * 0.25
    komW = max(e["pole"] for e in lista) + odst
    komH = H + odst * 1.6
    wiersze = (len(lista) + kol - 1) // kol
    W_ = kol * komW + odst
    H_ = wiersze * komH + odst * 2.2
    o = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W_:.1f} {H_:.1f}" width="{W_:.1f}mm" height="{H_:.1f}mm">',
         f'<rect width="100%" height="100%" fill="#ffffff"/>',
         f'<text x="{odst:.1f}" y="{odst * 0.9:.1f}" font-family="Arial, sans-serif" font-size="{H * 0.085:.2f}" fill="#444">'
         f'Tablice rejestracyjne PL – {OPISY[nazwa]}: wys. {H:g} mm, litery szer. {m["W"]:g} / grub. {m["k"]:g} mm, '
         f'cyfry szer. {m["Wc"]:g} / grub. {m["kc"]:g} mm ({ZRODLA[nazwa]})</text>']
    for i, e in enumerate(lista):
        x = odst + (i % kol) * komW
        y = odst * 1.6 + (i // kol) * komH
        o.append(f'<rect x="{x:.2f}" y="{y:.2f}" width="{e["pole"]:.2f}" height="{H:.2f}" fill="none" stroke="#c8c8c8" stroke-width="0.25" stroke-dasharray="1.5 1"/>')
        o.append(f'<path transform="translate({x + e["przes"]:.3f} {y:.3f})" fill="#111111" fill-rule="evenodd" d="{sciezka(e["geom"], H)}"/>')
        o.append(f'<text x="{x:.2f}" y="{y + H + odst * 0.42:.2f}" font-family="Arial, sans-serif" font-size="{H * 0.07:.2f}" fill="#777">{e["znak"]}  ·  {e["szer"]:g} mm</text>')
    o.append("</svg>")
    open(plik, "w", encoding="utf-8", newline="\n").write("\n".join(o))
    print("zapisano", plik)


def zapisz_ttf(plik, nazwa, lista, m, zaokr=False):
    from fontTools.fontBuilder import FontBuilder
    from fontTools.pens.ttGlyphPen import TTGlyphPen
    H = m["H"]
    sk = 800.0 / H                      # wysokość znaku = 800 jednostek przy 1000 j./em
    odstep = {"sam": 13.0, "mot": 9.0, "mrw": 6.0, "s76": 19.0, "m76": 16.0}[nazwa]
    kolejnosc = [".notdef", "space"]
    glify, metryki, cmap = {}, {}, {32: "space", 160: "space"}
    pen = TTGlyphPen(None)
    pen.moveTo((100, 0)); pen.lineTo((100, 800)); pen.lineTo((500, 800)); pen.lineTo((500, 0)); pen.closePath()
    pen.moveTo((160, 60)); pen.lineTo((440, 60)); pen.lineTo((440, 740)); pen.lineTo((160, 740)); pen.closePath()
    glify[".notdef"] = pen.glyph(); metryki[".notdef"] = (600, 100)
    glify["space"] = TTGlyphPen(None).glyph(); metryki["space"] = (int(round((m["W"] * 0.75) * sk)), 0)
    for e in lista:
        gn = e["znak"] if e["znak"].isalpha() else {"0": "zero", "1": "one", "2": "two", "3": "three", "4": "four", "5": "five",
                                                    "6": "six", "7": "seven", "8": "eight", "9": "nine"}[e["znak"]]
        ge = (e["geom_z"] if zaokr else e["geom"]).simplify(0.004)
        x0 = e["przes"] + odstep / 2
        pen = TTGlyphPen(None)
        for pol in kroj.wielokaty(ge):
            pol = orient(pol, sign=-1.0)          # obrys zewnętrzny zgodnie z zegarem (TrueType)
            for ring in [pol.exterior] + list(pol.interiors):
                pts = [(int(round((x + x0) * sk)), int(round(y * sk))) for x, y in list(ring.coords)[:-1]]
                dedup = [pts[0]]
                for p in pts[1:]:
                    if p != dedup[-1]:
                        dedup.append(p)
                if len(dedup) > 1 and dedup[0] == dedup[-1]:
                    dedup.pop()
                if len(dedup) < 3:
                    continue
                pen.moveTo(dedup[0])
                for p in dedup[1:]:
                    pen.lineTo(p)
                pen.closePath()
        glify[gn] = pen.glyph()
        metryki[gn] = (int(round((e["pole"] + odstep) * sk)), int(round(x0 * sk)))
        kolejnosc.append(gn)
        cmap[ord(e["znak"])] = gn
        if e["znak"].isalpha():
            cmap[ord(e["znak"].lower())] = gn
    rodzina = f"Tablice Rejestracyjne PL {NAZWY[nazwa].replace('-', ' ')}" + (" Tloczone" if zaokr else "")
    fb = FontBuilder(1000, isTTF=True)
    fb.setupGlyphOrder(kolejnosc)
    fb.setupCharacterMap(cmap)
    fb.setupGlyf(glify)
    fb.setupHorizontalMetrics(metryki)
    fb.setupHorizontalHeader(ascent=900, descent=-150)
    fb.setupNameTable({"familyName": rodzina, "styleName": "Regular",
                       "uniqueFontIdentifier": rodzina.replace(" ", "") + "-1.0",
                       "fullName": rodzina, "psName": rodzina.replace(" ", "") + "-Regular", "version": "Version 1.0"})
    fb.setupOS2(sTypoAscender=900, sTypoDescender=-150, sTypoLineGap=0, usWinAscent=900, usWinDescent=150,
                sCapHeight=800, sxHeight=800)
    fb.setupPost()
    fb.save(plik)
    print("zapisano", plik)


def main():
    zrodla, czcionka = sys.argv[1], sys.argv[2]
    tu = os.path.dirname(os.path.abspath(__file__))
    os.makedirs(czcionka, exist_ok=True)
    zestawy = {n: przygotuj_zestaw(n) for n in ("sam", "mot", "mrw", "s76", "m76")}
    symbole = {
        "SYMBOL_SAMOCHOD": symbol(os.path.join(tu, "wzory", "symbol_samochod.png"), 92.0, 49.0),
        "SYMBOL_MOTOCYKL": symbol(os.path.join(tu, "wzory", "symbol_motocykl.png"), 60.0, 37.0),
    }
    zapisz_rust(os.path.join(zrodla, "src", "kroj_dane.rs"), zestawy, symbole)
    zapisz_json(os.path.join(czcionka, "tablice_pl.json"), zestawy)
    for n, (lista, m) in zestawy.items():
        zapisz_svg(os.path.join(czcionka, f"wzor_znakow_{NAZWY[n].lower()}.svg"), n, lista, m)
        zapisz_ttf(os.path.join(czcionka, f"TabliceRejestracyjnePL-{NAZWY[n]}.ttf"), n, lista, m)
    lista, m = zestawy["sam"]
    zapisz_ttf(os.path.join(czcionka, "TabliceRejestracyjnePL-Samochodowe-Tloczone.ttf"), "sam", lista, m, zaokr=True)


if __name__ == "__main__":
    main()
