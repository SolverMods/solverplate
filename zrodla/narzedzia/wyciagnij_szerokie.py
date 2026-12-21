# -*- coding: utf-8 -*-
"""Wyciąga obrysy liter i cyfr kroju niezwężonego (szerokiego) z rysunków wektorowych załącznika nr 16
do rozporządzenia MI z 11 grudnia 2017 r. (Dz.U. 2017 poz. 2355, plik D2017000235501.pdf z dziennikustaw.gov.pl).

Rysunki są w skali; każdy odcinek obrysu to cienki wypełniony pięciokąt (prostokąt z punktem pośrodku
jednego krótkiego boku). Liczby wymiarowe są zbudowane z takich samych odcinków, więc zostają tylko
spójne zespoły odcinków o wysokości całego znaku.

Uruchomienie:  python -I wyciagnij_szerokie.py <D2017000235501.pdf> <wzory/kroj_szeroki.json>
"""
import sys, json, math, collections
import pymupdf
from shapely.geometry import LineString, Polygon, Point
from shapely.ops import polygonize, unary_union

SAM = "ABCDEFGHIJKLMNOPRSTUVWXYZ1234567890"


def odcinki(strona):
    out = []
    for d in strona.get_drawings():
        if d["type"] != "f":
            continue
        pts = []
        for it in d["items"]:
            if it[0] == "l":
                for q in (it[1], it[2]):
                    p = (q.x, q.y)
                    if not pts or math.dist(pts[-1], p) > 1e-6:
                        pts.append(p)
        if len(pts) > 1 and math.dist(pts[0], pts[-1]) < 1e-6:
            pts.pop()
        n = len(pts)
        if n < 4 or n > 6:
            continue
        # wierzchołki współliniowe z sąsiadami to punkty środkowe krótkich boków (końce osi odcinka)
        pola = []
        for i in range(n):
            a, b, c = pts[i - 1], pts[i], pts[(i + 1) % n]
            pola.append((abs((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])), i))
        pola.sort()
        srodki = [i for _, i in pola]
        if n == 6:
            konce = (pts[srodki[0]], pts[srodki[1]])
        elif n == 5:
            i = srodki[0]
            p0, p1 = pts[(i + 2) % 5], pts[(i + 3) % 5]
            konce = (((p0[0] + p1[0]) / 2, (p0[1] + p1[1]) / 2), pts[i])
        elif n == 4:
            # prostokąt bez punktów środkowych: oś łączy środki dwóch krótszych boków
            d01, d12 = math.dist(pts[0], pts[1]), math.dist(pts[1], pts[2])
            if d01 < d12:
                konce = (((pts[0][0] + pts[1][0]) / 2, (pts[0][1] + pts[1][1]) / 2), ((pts[2][0] + pts[3][0]) / 2, (pts[2][1] + pts[3][1]) / 2))
            else:
                konce = (((pts[1][0] + pts[2][0]) / 2, (pts[1][1] + pts[2][1]) / 2), ((pts[3][0] + pts[0][0]) / 2, (pts[3][1] + pts[0][1]) / 2))
        else:
            continue
        if math.dist(*konce) > 1e-4:
            out.append(konce)
    return out


def zespoly(segs, tol=0.45):
    """Spójne zespoły odcinków (końce sklejane z tolerancją)."""
    klucz = lambda p: (round(p[0] / tol), round(p[1] / tol))
    siatka = collections.defaultdict(list)
    for i, (a, b) in enumerate(segs):
        for p in (a, b):
            k = klucz(p)
            for dx in (-1, 0, 1):
                for dy in (-1, 0, 1):
                    siatka[(k[0] + dx, k[1] + dy)].append(i)
    rodzic = list(range(len(segs)))

    def znajdz(x):
        while rodzic[x] != x:
            rodzic[x] = rodzic[rodzic[x]]
            x = rodzic[x]
        return x

    for i, (a, b) in enumerate(segs):
        for p in (a, b):
            for j in siatka[klucz(p)]:
                if j != i and min(math.dist(p, segs[j][0]), math.dist(p, segs[j][1])) < tol:
                    rodzic[znajdz(i)] = znajdz(j)
    grupy = collections.defaultdict(list)
    for i in range(len(segs)):
        grupy[znajdz(i)].append(segs[i])
    return list(grupy.values())


def przyciagnij(segs, tol=0.45):
    """Skleja bliskie końce odcinków do wspólnego punktu, żeby obrysy były domknięte."""
    punkty = []
    def wezel(p):
        for q in punkty:
            if math.dist(p, q) < tol:
                return q
        punkty.append(p)
        return p
    return [(wezel(a), wezel(b)) for a, b in segs]


def znaki_strony(strona, min_wys):
    grupy = [g for g in zespoly(odcinki(strona))]
    wynik = []
    male = []
    for g in grupy:
        xs = [p[0] for s in g for p in s]
        ys = [p[1] for s in g for p in s]
        z = dict(segs=g, bbox=(min(xs), min(ys), max(xs), max(ys)))
        if max(ys) - min(ys) >= min_wys:
            wynik.append(z)
        elif max(ys) - min(ys) > 9.0 and max(xs) - min(xs) > 5.0:
            # kandydat na otwór znaku (np. trójkąt w A); cyfry liczb wymiarowych są dużo mniejsze
            male.append(z)
    wynik += male
    # zespoły leżące jeden w drugim (obrys zewnętrzny i otwory) łączymy w jeden znak
    wynik.sort(key=lambda z: -(z["bbox"][2] - z["bbox"][0]) * (z["bbox"][3] - z["bbox"][1]))
    znaki = []
    for z in wynik:
        b = z["bbox"]
        for zn in znaki:
            c = zn["bbox"]
            wsp = max(0.0, min(b[2], c[2]) - max(b[0], c[0])) * max(0.0, min(b[3], c[3]) - max(b[1], c[1]))
            if wsp > 0.3 * (b[2] - b[0]) * (b[3] - b[1]):     # leży w innym znaku albo w dużej części się z nim pokrywa
                zn["segs"] += z["segs"]
                zn["bbox"] = (min(b[0], c[0]), min(b[1], c[1]), max(b[2], c[2]), max(b[3], c[3]))
                break
        else:
            znaki.append(z)
    return znaki


def domknij(segs, max_przerwa=75.0):
    """Część odcinków jest w pliku przycięta (pola opisów wymiarów). Wolne końce łączymy parami:
    prostą, gdy leżą na przedłużeniu sąsiednich odcinków, w przeciwnym razie łukiem stycznym do obrysu."""
    segs = list({(min(a, b), max(a, b)) for a, b in przyciagnij(segs) if a != b})
    # drobne odstające ogonki (resztki przyciętych odcinków) przy węzłach obrysu
    for _ in range(3):
        stop = collections.Counter(p for s in segs for p in s)
        segs = [(a, b) for a, b in segs
                if not (math.dist(a, b) < 1.2 and ((stop[a] == 1 and stop[b] >= 3) or (stop[b] == 1 and stop[a] >= 3)))]
    for _ in range(8):
        stop = collections.defaultdict(list)
        for a, b in segs:
            stop[a].append(b)
            stop[b].append(a)
        wolne = [p for p, sasiedzi in stop.items() if len(sasiedzi) == 1]
        if len(wolne) < 2:
            break
        para = min(((math.dist(p, q), p, q) for i, p in enumerate(wolne) for q in wolne[i + 1:]), key=lambda t: t[0])
        d, p, q = para
        if d > max_przerwa:
            break
        # dwa wolne końce na tej samej wysokości u góry znaku to nie przerwa w obrysie, tylko brak dolnej
        # części (litera V) - tym zajmuje się odtworz_v()
        if abs(p[1] - q[1]) < 0.3 and d > 40:
            break
        def styczna(k):
            s0 = stop[k][0]
            n = math.dist(s0, k)
            return ((k[0] - s0[0]) / n, (k[1] - s0[1]) / n)      # kierunek "na zewnątrz" wolnego końca
        tp, tq = styczna(p), styczna(q)
        pq = ((q[0] - p[0]) / d, (q[1] - p[1]) / d)
        kat_p = math.degrees(math.acos(max(-1, min(1, tp[0] * pq[0] + tp[1] * pq[1]))))
        kat_q = math.degrees(math.acos(max(-1, min(1, -(tq[0] * pq[0] + tq[1] * pq[1])))))
        # łuk tylko wtedy, gdy po obu stronach przerwy biegną krótkie cięciwy (czyli brakuje kawałka łuku)
        luk_obok = math.dist(p, stop[p][0]) < 3.5 and math.dist(q, stop[q][0]) < 3.5
        if d < 1.2 or (kat_p < 2.5 and kat_q < 2.5) or not luk_obok:
            segs.append((p, q))
            continue
        # łuk styczny w p do kierunku tp, przechodzący przez q
        nx, ny = -tp[1], tp[0]
        if nx * pq[0] + ny * pq[1] < 0:
            nx, ny = -nx, -ny
        r = d / (2 * (nx * pq[0] + ny * pq[1]))
        cx, cy = p[0] + nx * r, p[1] + ny * r
        a0 = math.atan2(p[1] - cy, p[0] - cx)
        a1 = math.atan2(q[1] - cy, q[0] - cx)
        da = (a1 - a0 + math.pi) % (2 * math.pi) - math.pi
        kroki = max(2, int(abs(math.degrees(da)) / 2.0))
        pop = p
        for i in range(1, kroki + 1):
            nast = q if i == kroki else (cx + r * math.cos(a0 + da * i / kroki), cy + r * math.sin(a0 + da * i / kroki))
            segs.append((pop, nast))
            pop = nast
    return segs


def odtworz_v(segs, wys_pt):
    """W literze V plik nie zawiera zewnętrznych krawędzi ramion ani dolnego ścięcia. Krawędzie zewnętrzne
    są równoległe do wewnętrznych i biegną od górnych narożników do linii podstawy."""
    segs = list({(min(a, b), max(a, b)) for a, b in przyciagnij(segs) if a != b})
    ys = [p[1] for s in segs for p in s]
    gora, szczyt = min(ys), max(ys)
    pkt = sorted({p for s in segs for p in s if abs(p[1] - gora) < 0.5})          # cztery punkty górnej krawędzi
    wierzch = [p for s in segs for p in s if abs(p[1] - szczyt) < 0.5][0]            # wewnętrzny wierzchołek
    lewy_zew, lewy_wew, prawy_wew, prawy_zew = pkt[0], pkt[1], pkt[-2], pkt[-1]
    dol = gora + wys_pt
    nach = (wierzch[0] - lewy_wew[0]) / (wierzch[1] - lewy_wew[1])
    dl = (lewy_zew[0] + nach * (dol - gora), dol)
    dp = (prawy_zew[0] - nach * (dol - gora), dol)
    return segs + [(lewy_zew, dl), (dl, dp), (dp, prawy_zew)]


def wielokat(segs):
    linie = [LineString(s) for s in domknij(segs)]
    sciany = list(polygonize(unary_union(linie)))
    pierscienie = [Polygon(s.exterior) for s in sciany]
    wybrane = []
    for s in sciany:
        p = s.representative_point()
        ile = sum(1 for r in pierscienie if r.contains(p))
        if ile % 2 == 1:
            wybrane.append(s)
    return unary_union(wybrane)


def porzadek(znaki):
    """Kolejność czytania: wiersze od góry, w wierszu od lewej."""
    srodek = lambda z: (z["bbox"][1] + z["bbox"][3]) / 2
    znaki.sort(key=srodek)
    wiersze = []
    for z in znaki:
        if wiersze and abs(srodek(wiersze[-1][0]) - srodek(z)) < 45:
            wiersze[-1].append(z)
        else:
            wiersze.append([z])
    out = []
    for w in wiersze:
        out += sorted(w, key=lambda z: z["bbox"][0])
    return out


def zestaw(doc, strony, wys_mm, min_wys):
    znaki = []
    for pn in strony:
        znaki += porzadek(znaki_strony(doc[pn - 1], min_wys))
    wys = sorted(z["bbox"][3] - z["bbox"][1] for z in znaki)
    skala = wys[len(wys) // 2] / wys_mm          # punkty na milimetr
    wynik = {}
    print(f"  znaków: {len(znaki)}, skala {skala:.4f} pt/mm")
    for nazwa, z in zip(SAM, znaki):
        if nazwa == "V":
            z["segs"] = odtworz_v(z["segs"], wys_mm * skala)
        g = wielokat(z["segs"])
        if g.is_empty or g.geom_type not in ("Polygon", "MultiPolygon"):
            print(f"   {nazwa}: OBRYS NIEDOMKNIĘTY")
            continue
        x0, y0, x1, y1 = g.bounds
        pol = []
        for p in (g.geoms if g.geom_type == "MultiPolygon" else [g]):
            pier = [[(round((x - x0) / skala, 3), round((y1 - y) / skala, 3)) for x, y in r.coords] for r in [p.exterior] + list(p.interiors)]
            pol.append(pier)
        wynik[nazwa] = dict(szer=round((x1 - x0) / skala, 2), wys=round((y1 - y0) / skala, 2), wielokaty=pol)
        if (y1 - y0) / skala < 0.9 * wys_mm:
            print(f"   {nazwa}: UWAGA - znak niepełny (wysokość {(y1 - y0) / skala:.1f} mm)")
        print(f"   {nazwa}: {wynik[nazwa]['szer']:6.2f} x {wynik[nazwa]['wys']:5.2f} mm, pierścieni {sum(len(p) for p in pol)}")
    return wynik


def main():
    doc = pymupdf.open(sys.argv[1])
    dane = {"zrodlo": "Dz.U. 2017 poz. 2355, załącznik nr 16 (rysunki 1 i 2)", "sam": None, "mot": None}
    print("samochodowe (str. 97-98):")
    dane["sam"] = zestaw(doc, (97, 98), 80.0, 60)
    print("motocyklowe (str. 99):")
    dane["mot"] = zestaw(doc, (99,), 45.0, 30)
    json.dump(dane, open(sys.argv[2], "w", encoding="utf-8"))
    print("zapisano", sys.argv[2])


if __name__ == "__main__":
    main()
