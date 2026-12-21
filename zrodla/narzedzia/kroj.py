# -*- coding: utf-8 -*-
"""Krój znaków polskich tablic rejestracyjnych - konstrukcja geometryczna.

Źródło: rozporządzenie Ministra Infrastruktury z 8 listopada 2024 r. (Dz.U. 2024 poz. 1709),
załącznik nr 12, rysunek 7 (wzory liter i cyfr) oraz rysunek 27 (prostokąty zastępcze).
Każdy znak jest zbudowany z prostych i łuków wg wymiarów z tabeli; trzy rozmiary:
  sam - tablice samochodowe   (wys. 80, litery szer. 47 / grubość 9, cyfry szer. 43 / grubość 10)
  mot - tablice motocyklowe   (wys. 45, szer. 28, grubość 7)
  mrw - tablice motorowerowe  (wys. 30, litery szer. 20, cyfry szer. 16, grubość 5)

Układ współrzędnych: x w prawo, y w górę, początek w lewym dolnym rogu prostokąta opisanego.
"""
import math
from shapely.geometry import Polygon, Point, LineString, box
from shapely.ops import unary_union
from shapely import affinity

KROK = 1.0  # stopnie na odcinek łuku


def luk(cx, cy, r, a0, a1):
    """Punkty łuku od kąta a0 do a1 (stopnie, przeciwnie do zegara gdy a1 > a0)."""
    n = max(2, int(abs(a1 - a0) / KROK) + 1)
    return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)),
             cy + r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def kolo(cx, cy, r):
    return Polygon(luk(cx, cy, r, 0, 360)[:-1])


def pierscien(cx, cy, ro, ri):
    return kolo(cx, cy, ro).difference(kolo(cx, cy, ri))


def wycinek(cx, cy, a0, a1, zasieg=400.0):
    """Klin kątowy od a0 do a1 (a1 > a0) o dużym promieniu."""
    return Polygon([(cx, cy)] + luk(cx, cy, zasieg, a0, a1))


def luk_pierscienia(cx, cy, ro, ri, a0, a1):
    return pierscien(cx, cy, ro, ri).intersection(wycinek(cx, cy, a0, a1))


def stadion(x0, y0, x1, y1, r):
    """Prostokąt (lub odcinek, punkt) poszerzony o promień r - zaokrąglone naroża."""
    if r <= 0:
        return Polygon()
    if x0 == x1 and y0 == y1:
        return kolo(x0, y0, r)
    if x0 == x1 or y0 == y1:
        return LineString([(x0, y0), (x1, y1)]).buffer(r, quad_segs=int(90 / KROK))
    return box(x0, y0, x1, y1).buffer(r, quad_segs=int(90 / KROK))


def pierscien_stadionu(x0, y0, x1, y1, r, k):
    return stadion(x0, y0, x1, y1, r).difference(stadion(x0, y0, x1, y1, r - k))


def prost(x0, y0, x1, y1):
    return box(min(x0, x1), min(y0, y1), max(x0, x1), max(y0, y1))


def suma(*g):
    u = unary_union([x for x in g if x is not None and not x.is_empty])
    # domknięcie mikroszczelin (błędy zaokrągleń na stykach łuków i prostych)
    return u.buffer(2e-5, join_style=2, mitre_limit=10).buffer(-2e-5, join_style=2, mitre_limit=10)


def polkolo(cx, cy, r, strona=1):
    """Połowa koła po prawej (strona=1) lub lewej (strona=-1) stronie pionu x=cx."""
    if r <= 0:
        return Polygon()
    return kolo(cx, cy, r).intersection(prost(cx, cy - r - 1, cx + strona * (r + 1), cy + r + 1))


def polplaszczyzna_lewa(p0, p1, zasieg=400.0):
    """Półpłaszczyzna po lewej stronie prostej skierowanej p0 -> p1."""
    dx, dy = p1[0] - p0[0], p1[1] - p0[1]
    d = math.hypot(dx, dy)
    ux, uy = dx / d, dy / d
    nx, ny = -uy, ux
    a = (p0[0] - ux * zasieg, p0[1] - uy * zasieg)
    b = (p0[0] + ux * zasieg, p0[1] + uy * zasieg)
    return Polygon([a, b, (b[0] + nx * zasieg, b[1] + ny * zasieg), (a[0] + nx * zasieg, a[1] + ny * zasieg)])


def bisekcja(f, lo, hi):
    flo = f(lo)
    for _ in range(80):
        mid = (lo + hi) / 2
        fm = f(mid)
        if (fm > 0) == (flo > 0):
            lo, flo = mid, fm
        else:
            hi = mid
    return (lo + hi) / 2


def grubosc_pozioma(k, dx_bez_t, dy):
    """Pozioma szerokość ukośnej kreski o grubości k, gdy jej krawędź biegnie o (dx_bez_t - t) na dy."""
    t = k
    for _ in range(60):
        t = k / math.cos(math.atan2(dx_bez_t - t, dy))
    return t


# --------------------------------------------------------------------------- litery

def lit_A(W, H, k, a, b):
    s = (W - a) / 2
    lewa = Polygon([(0, 0), (a, 0), (s + a, H), (s, H)])
    prawa = Polygon([(W - a, 0), (W, 0), (s + a, H), (s, H)])
    obrys = Polygon([(0, 0), (s, H), (s + a, H), (W, 0)])
    return suma(lewa, prawa, obrys.intersection(prost(0, b, W, b + k)))


def lit_V(W, H, k, a):
    s = (W - a) / 2
    return suma(Polygon([(0, H), (a, H), (s + a, 0), (s, 0)]),
                Polygon([(W - a, H), (W, H), (s + a, 0), (s, 0)]))


def lit_B(W, H, k, a, rb, rc):
    gora = suma(prost(0, H - 2 * rb, a, H), polkolo(a, H - rb, rb)).difference(
        suma(prost(k, H - 2 * rb + k, a, H - k), polkolo(a, H - rb, rb - k)))
    dol = suma(prost(0, 0, a, 2 * rc), polkolo(a, rc, rc)).difference(
        suma(prost(k, k, a, 2 * rc - k), polkolo(a, rc, rc - k)))
    return suma(gora, dol, prost(0, 0, k, H))


def lit_C(W, H, k, r):
    zew = suma(prost(0, r, 2 * r, H - r), kolo(r, H - r, r), kolo(r, r, r))
    wew = suma(prost(k, r, 2 * r - k, H - r), kolo(r, H - r, r - k), kolo(r, r, r - k))
    t = math.acos((W - r) / r)
    L = 300
    otwarcie = Polygon([(r, H - r), (r + L * math.cos(t), H - r + L * math.sin(t)),
                        (r + L * math.cos(t), r - L * math.sin(t)), (r, r)])
    return zew.difference(wew).difference(otwarcie)


def lit_D(W, H, k, r):
    cx = W - r
    zew = suma(prost(0, 0, cx, H), prost(0, r, W, H - r), polkolo(cx, H - r, r), polkolo(cx, r, r))
    ri = r - k
    wew = suma(prost(k, k, cx, H - k), prost(k, r, W - k, H - r), polkolo(cx, H - r, ri), polkolo(cx, r, ri))
    return zew.difference(wew)


def lit_E(W, H, k):
    return suma(prost(0, 0, k, H), prost(0, H - k, W, H), prost(0, (H - k) / 2, W, (H + k) / 2), prost(0, 0, W, k))


def lit_F(W, H, k, a, b):
    return suma(prost(0, 0, k, H), prost(0, H - k, W, H), prost(0, b, a, b + k))


def lit_G(W, H, k, a, rb, rc, d):
    x1, x2 = rb, a

    def ksztalt(o):  # o - pomniejszenie promieni (0 obrys zewnętrzny, k wewnętrzny)
        r1, r2 = rb - o, rc - o
        lewo = suma(prost(o, rb, x1, H - rb), kolo(x1, H - rb, r1).intersection(prost(-9, H - rb, x1, H + 9)),
                    kolo(x1, rb, r1).intersection(prost(-9, -9, x1, rb)))
        srodek = prost(x1, o, x2, H - o)
        pg = kolo(x2, H - rc, r2).intersection(prost(x2, H - rc, x2 + 99, H + 9))
        pd = kolo(x2, rb, r1).intersection(prost(x2, -9, x2 + 99, rb))
        ps = prost(x2, rb, x2 + rb - o, H - rc)
        return suma(lewo, srodek, pg, pd, ps)

    obr = ksztalt(0).difference(ksztalt(k))
    t = math.acos(min(1.0, (W - x2) / rc))
    L = 300
    otwarcie = Polygon([(x2, H - rc), (x2 + L * math.cos(t), H - rc + L * math.sin(t)), (x2 + L, d), (x2, d)])
    # poprzeczka; gdy szczelina pod nią byłaby węższa niż 2 mm, zlewa się z dolnym łukiem
    poprzeczka = prost(x2, (d - k) if d - 2 * k >= 2.0 else 0, W, d).intersection(ksztalt(0))
    return suma(obr.difference(otwarcie), poprzeczka)


def lit_H(W, H, k):
    return suma(prost(0, 0, k, H), prost(W - k, 0, W, H), prost(0, (H - k) / 2, W, (H + k) / 2))


def lit_I(W, H, k):
    return prost(0, 0, k, H)


def lit_J(W, H, k, a, r):
    cx = a - r
    beta = math.degrees(math.acos(cx / r))
    return suma(prost(a - k, r, a, H), luk_pierscienia(cx, r, r, r - k, 180 + beta, 360))


def lit_K(W, H, k, a):
    fi = math.atan2(W - a, H / 2)
    t = k / math.cos(fi)
    yu = H - (W - t - k) / math.tan(fi)
    gora = Polygon([(a, H / 2), (W, H), (W - t, H), (k, yu), (k, H / 2)])
    dol = Polygon([(a, H / 2), (W, 0), (W - t, 0), (k, H - yu), (k, H / 2)])
    return suma(prost(0, 0, k, H), gora, dol)


def lit_L(W, H, k, a):
    return suma(prost(0, 0, k, H), prost(0, 0, a, k))


def lit_M(W, H, k, a, b):
    p1 = (k, H)
    p2 = ((W - a) / 2, b)
    u, v = p2[0] - p1[0], p2[1] - p1[1]
    fi = bisekcja(lambda f: -u * math.cos(f) - v * math.sin(f) - k, 0.01, 1.2)
    yn = H - (W / 2 - k) / math.tan(fi)
    ys = b + (p2[0] - k) / math.tan(fi)
    srodek = Polygon([(k, H), (W / 2, yn), (W - k, H), (W - k, ys), ((W + a) / 2, b), ((W - a) / 2, b), (k, ys)])
    return suma(prost(0, 0, k, H), prost(W - k, 0, W, H), srodek)


def lit_N(W, H, k):
    u = W - 2 * k
    fi = bisekcja(lambda f: -u * math.cos(f) + H * math.sin(f) - k, 0.01, 1.4)
    y1 = H - u / math.tan(fi)
    return suma(prost(0, 0, k, H), prost(W - k, 0, W, H), Polygon([(k, H), (W - k, y1), (W - k, 0), (k, H - y1)]))


def lit_O(W, H, k):
    r = W / 2
    return pierscien_stadionu(r, r, r, H - r, r, k)


def lit_P(W, H, k, r):
    cx = W - r
    zew = suma(prost(0, H - 2 * r, cx, H), polkolo(cx, H - r, r))
    wew = suma(prost(k, H - 2 * r + k, cx, H - k), polkolo(cx, H - r, r - k))
    return suma(prost(0, 0, k, H), zew.difference(wew))


def lit_R(W, H, k, r):
    t = grubosc_pozioma(k, W, H)
    yt = H - 2 * r + k
    xa = (W - t) * (H - yt) / H
    noga = Polygon([(xa, yt), (xa + t, yt), (W, 0), (W - t, 0)])
    return suma(lit_P(W, H, k, r), noga)


def lit_S(W, H, k, a, rb, rc):
    t = math.degrees(math.acos((W - a) / rc))
    return suma(
        luk_pierscienia(rb, H - rb, rb, rb - k, 90, 270),
        prost(rb, H - k, a, H),
        luk_pierscienia(a, H - rc, rc, rc - k, t, 90),
        prost(rb, H - 2 * rb, W - rb, H - 2 * rb + k),
        luk_pierscienia(W - rb, rb, rb, rb - k, -90, 90),
        prost(W - a, 0, W - rb, k),
        luk_pierscienia(W - a, rc, rc, rc - k, 180 + t, 270),
    )


def lit_T(W, H, k, a):
    return suma(prost(0, H - k, a, H), prost((a - k) / 2, 0, (a + k) / 2, H))


def lit_U(W, H, k):
    r = W / 2
    return suma(prost(0, r, k, H), prost(W - k, r, W, H), luk_pierscienia(r, r, r, r - k, 180, 360))


def lit_W(W, H, k, a, b, c):
    x0 = (W - c) / 2
    xs = (W - a) / 2
    lewa = Polygon([(0, H), (a, H), (x0 + a, 0), (x0, 0)])
    lsr = Polygon([(x0, 0), (x0 + a, 0), (xs + a, H - b), (xs, H - b)])
    psr = Polygon([(W - x0 - a, 0), (W - x0, 0), (xs + a, H - b), (xs, H - b)])
    prawa = Polygon([(W - a, H), (W, H), (W - x0, 0), (W - x0 - a, 0)])
    return suma(lewa, lsr, psr, prawa)


def lit_X(W, H, k):
    t = grubosc_pozioma(k, W, H)
    return suma(Polygon([(0, H), (t, H), (W, 0), (W - t, 0)]), Polygon([(W - t, H), (W, H), (t, 0), (0, 0)]))


def lit_Y(W, H, k, a):
    fi = math.atan2((W - k) / 2, H - a)
    t = k / math.cos(fi)
    yn = H - (W / 2 - t) / math.tan(fi)
    ramiona = Polygon([(0, H), (t, H), (W / 2, yn), (W - t, H), (W, H), ((W + k) / 2, a), ((W - k) / 2, a)])
    return suma(prost((W - k) / 2, 0, (W + k) / 2, a), ramiona)


def lit_Z(W, H, k):
    t = grubosc_pozioma(k, W, H - 2 * k)
    return suma(prost(0, H - k, W, H), prost(0, 0, W, k), Polygon([(W - t, H - k), (W, H - k), (t, k), (0, k)]))


# --------------------------------------------------------------------------- cyfry

def cyf_0(W, H, k):
    return lit_O(W, H, k)


def cyf_1(W, H, k, a, b):
    p0, p1 = (a - k, H), (0, b)
    dx, dy = p0[0] - p1[0], p0[1] - p1[1]
    d = math.hypot(dx, dy)
    nx, ny = dy / d * k, -dx / d * k
    choragiewka = Polygon([p0, p1, (p1[0] + nx, p1[1] + ny), (p0[0] + nx, p0[1] + ny)])
    return suma(prost(a - k, 0, a, H), choragiewka.intersection(prost(-1, 0, a, H)))


def cyf_2(W, H, k, r):
    cx, cy = W - r, H - r
    ri = r - k
    px, py = 0.0, k
    d = math.hypot(cx - px, cy - py)
    kier = math.atan2(cy - py, cx - px) - math.asin(ri / d)
    ux, uy = math.cos(kier), math.sin(kier)
    dl = math.sqrt(d * d - ri * ri)
    ti = (px + dl * ux, py + dl * uy)
    kat = math.degrees(math.atan2(ti[1] - cy, ti[0] - cx))
    to = (cx + r * math.cos(math.radians(kat)), cy + r * math.sin(math.radians(kat)))
    ukos = Polygon([(px, py), ti, to, (px + uy * k, py - ux * k)])
    kt = 180 - math.degrees(math.acos(cx / r))
    return suma(luk_pierscienia(cx, cy, r, ri, kat, kt), ukos, prost(0, 0, W, k))


def cyf_3(W, H, k, xl, xr, r1, r2, prosta=0.0):
    """r1 - promień łuków prawych (środek xr), r2 - promień łuku lewego górnego (środek xl),
    prosta - pionowy odcinek prosty brzuszka (motorower)."""
    def brzuszek(o):
        yc = H - r1 - prosta
        prawy = stadion(xr, yc, xr, H - r1, r1 - o) if prosta > 0 else kolo(xr, H - r1, r1 - o)
        lewy = kolo(xl, H - r2, r2 - o).intersection(prost(-99, H - r2, xl, H + 9))
        lacznik = prost(xl, H - 2 * r1 - prosta + o, xr, H - o) if xr > xl else None
        return suma(prawy, lewy, lacznik)

    gora = brzuszek(0).difference(brzuszek(k))
    dol = affinity.scale(gora, 1, -1, origin=(0, H / 2))
    kt = math.radians(180 - math.degrees(math.acos(xl / r2)))
    L = 300
    yg = H - r2
    yd = H - yg
    ciecie = Polygon([(xl, yg), (xl + L * math.cos(kt), yg + L * math.sin(kt)), (-L, H / 2),
                      (xl + L * math.cos(kt), yd - L * math.sin(kt)), (xl, yd)])
    return suma(gora, dol).difference(ciecie)


def cyf_4(W, H, k, a):
    p0, p1 = (0, a + k), (W - k, H)
    dx, dy = p1[0] - p0[0], p1[1] - p0[1]
    d = math.hypot(dx, dy)
    nx, ny = dy / d * k, -dx / d * k
    pas = Polygon([p0, p1, (p1[0] + nx, p1[1] + ny), (p0[0] + nx, p0[1] + ny)])
    return suma(prost(W - k, 0, W, H), prost(0, a, W, a + k), pas.intersection(prost(0, a, W, H)))


def cyf_5(W, H, k, r, x0, trzon, yb=None, xb=None, prosta=0.0):
    """r - promień brzuszka, x0 - odsunięcie trzonu i belki od krawędzi, trzon - długość trzonu od góry,
    yb / xb - punkt styku ścięcia z łukiem wewnętrznym (wysokość albo odległość od lewej)."""
    cx, cy = W - r, r
    ri = r - k
    obr = pierscien_stadionu(cx, cy, cx, cy + prosta, r, k)
    cyg = cy + prosta
    if xb is not None:
        b = (xb, cyg + math.sqrt(ri * ri - (cx - xb) ** 2))
    else:
        b = (cx - math.sqrt(ri * ri - (yb - cyg) ** 2), yb)
    a = (x0, H - trzon)
    afar = (b[0] + (a[0] - b[0]) * 60, b[1] + (a[1] - b[1]) * 60)
    kt = math.radians(180 + math.degrees(math.acos(cx / r)))
    L = 300
    ciecie = Polygon([(cx, cy), (cx + L * math.cos(kt), cy + L * math.sin(kt)), (-L, cy), (-L, L), afar, b, (cx, cyg)])
    lacznik = Polygon([a, (x0 + k, H - trzon), b])
    return suma(prost(x0, H - k, W - x0, H), prost(x0, H - trzon, x0 + k, H), obr.difference(ciecie).difference(prost(-L, cy, x0, L)), lacznik)


def cyf_6(W, H, k, a, ru=None):
    r = W / 2
    petla = pierscien_stadionu(r, r, r, a, r, k)
    cx, cy = r, a
    t = k
    for _ in range(80):
        px, py = W - t, H
        d = math.hypot(cx - px, cy - py)
        kier = math.atan2(cy - py, cx - px) - math.asin(r / d)   # styczna po lewej stronie pętli
        fi = math.atan2(abs(math.cos(kier)), abs(math.sin(kier)))  # kąt od pionu
        t = k / math.cos(fi)
    dl = math.sqrt(d * d - r * r)
    tz = (px + dl * math.cos(kier), py + dl * math.sin(kier))
    ogon = Polygon([tz, (px, py), (W, H), (tz[0] + t, tz[1])])
    return suma(petla, ogon)


def cyf_7(W, H, k, x0):
    t = grubosc_pozioma(k, W - x0, H - k)
    return suma(prost(0, H - k, W, H), Polygon([(W - t, H - k), (W, H - k), (x0 + t, 0), (x0, 0)]))


def cyf_8(W, H, k, gora, dol):
    return suma(pierscien_stadionu(*gora, k), pierscien_stadionu(*dol, k))


def cyf_9(W, H, k, a):
    return affinity.rotate(cyf_6(W, H, k, a), 180, origin=(W / 2, H / 2))


# --------------------------------------------------------------------------- zestawy

def zestaw(nazwa):
    if nazwa == "sam":
        H, W, k, Wc, kc = 80.0, 47.0, 9.0, 43.0, 10.0
        p = dict(A=(9.25, 15), B=(23, 21, 23.5), C=25, D=26, F=(38, 35.5), G=(24.5, 22.5, 23, 28), J=(30, 19),
                 K=14, L=43, M=(9, 18), PR=22.5, S=(24.75, 22.25, 25.5), T=47, V=9.25, W=(9, 18, 37), Y=40)
        c = dict(c1=(25, 56), c2=22, c3=(20.5, 20.5, 22.5, 22.5, 0), c4=20, c5=dict(r=26, x0=2.5, trzon=32.2, xb=9),
                 c6=29.5, c7=0.0, c8=((21.5, 58, 21.5, 60, 20), (21.5, 21.5, 21.5, 26.5, 21.5)))
    elif nazwa == "mot":
        H, W, k, Wc, kc = 45.0, 28.0, 7.0, 28.0, 7.0
        p = dict(A=(7.2, 8.5), B=(14, 12.5, 13.5), C=15, D=15, F=(23, 19), G=(15, 13, 13.5, 15), J=(21, 13),
                 K=11, L=28, M=(7, 14), PR=13, S=(15, 13, 14), T=28, V=7.2, W=(6, 14, 22), Y=22.5)
        c = dict(c1=(16, 31), c2=14.5, c3=(13, 15, 13, 14, 0), c4=11, c5=dict(r=15, x0=1.5, trzon=19, yb=20.5),
                 c6=16, c7=0.0, c8=((13.5, 32.5, 14.5, 32.5, 12.5), (13.5, 13.5, 14.5, 13.5, 13.5)))
    elif nazwa == "mrw":
        H, W, k, Wc, kc = 30.0, 20.0, 5.0, 16.0, 5.0
        p = dict(A=(5.2, 5.5), B=(9.5, 8.5, 9), C=10.4, D=11, F=(16, 12.5), G=(10.4, 9.4, 10, 9.4), J=(13, 8),
                 K=9, L=17, M=(5, 10), PR=9, S=(12, 8.75, 8.75), T=18, V=5.2, W=(4, 10, 17), Y=15)
        c = dict(c1=(12, 19), c2=8.2, c3=(7.7, 7.7, 8.3, 8.3, 0.9), c4=6, c5=dict(r=9, x0=1, trzon=14, yb=12.8, prosta=0.6),
                 c6=11, c7=0.0, c8=((8, 21, 8, 22, 8), (8, 8, 8, 10, 8)))
    else:
        raise ValueError(nazwa)

    g = {}
    g["A"] = lit_A(W, H, k, *p["A"])
    g["B"] = lit_B(W, H, k, *p["B"])
    g["C"] = lit_C(W, H, k, p["C"])
    g["D"] = lit_D(W, H, k, p["D"])
    g["E"] = lit_E(W, H, k)
    g["F"] = lit_F(W, H, k, *p["F"])
    g["G"] = lit_G(W, H, k, *p["G"])
    g["H"] = lit_H(W, H, k)
    g["I"] = lit_I(W, H, k)
    g["J"] = lit_J(W, H, k, *p["J"])
    g["K"] = lit_K(W, H, k, p["K"])
    g["L"] = lit_L(W, H, k, p["L"])
    g["M"] = lit_M(W, H, k, *p["M"])
    g["N"] = lit_N(W, H, k)
    g["O"] = lit_O(W, H, k)
    g["P"] = lit_P(W, H, k, p["PR"])
    g["R"] = lit_R(W, H, k, p["PR"])
    g["S"] = lit_S(W, H, k, *p["S"])
    g["T"] = lit_T(W, H, k, p["T"])
    g["U"] = lit_U(W, H, k)
    g["V"] = lit_V(W, H, k, p["V"])
    g["W"] = lit_W(W, H, k, *p["W"])
    g["X"] = lit_X(W, H, k)
    g["Y"] = lit_Y(W, H, k, p["Y"])
    g["Z"] = lit_Z(W, H, k)
    g["0"] = cyf_0(Wc, H, kc)
    g["1"] = cyf_1(Wc, H, kc, *c["c1"])
    g["2"] = cyf_2(Wc, H, kc, c["c2"])
    xl, xr, r1, r2, pr = c["c3"]
    g["3"] = cyf_3(Wc, H, kc, xl, xr, r1, r2, pr)
    g["4"] = cyf_4(Wc, H, kc, c["c4"])
    g["5"] = cyf_5(Wc, H, kc, **c["c5"])
    g["6"] = cyf_6(Wc, H, kc, c["c6"])
    g["7"] = cyf_7(Wc, H, kc, c["c7"])
    g["8"] = cyf_8(Wc, H, kc, *c["c8"])
    g["9"] = cyf_9(Wc, H, kc, c["c6"])

    # prostokąty zastępcze (rys. 27): przesunięcie znaku w polu o szerokości nominalnej
    zast = {
        "sam": {"I": 19, "J": 7, "L": 2, "1": 6},
        "mot": {"I": 10.5, "J": 2, "1": 4},
        "mrw": {"I": 7.5, "J": 2, "L": 3, "T": 1, "1": 1},
    }[nazwa]
    meta = dict(H=H, W=W, k=k, Wc=Wc, kc=kc, zast=zast)
    return g, meta


def zaokraglij(geom, r):
    """Zaokrąglenie naroży wypukłych i wklęsłych promieniem r (rys. 5: dopuszczalne po tłoczeniu)."""
    q = int(90 / 3)
    a = geom.buffer(-r, quad_segs=q).buffer(r, quad_segs=q)       # naroża wypukłe
    return a.buffer(r, quad_segs=q).buffer(-r, quad_segs=q)       # naroża wklęsłe


def wielokaty(geom):
    if geom.is_empty:
        return []
    if geom.geom_type == "Polygon":
        return [geom]
    return [x for x in geom.geoms if x.geom_type == "Polygon" and x.area > 1e-6]


def sciezka(geom, H, dokl=3, tol=0.004):
    """Ścieżka SVG (y w dół, początek w lewym górnym rogu pola znaku)."""
    geom = geom.simplify(tol)
    out = []
    for pol in wielokaty(geom):
        for ring in [pol.exterior] + list(pol.interiors):
            pts = list(ring.coords)[:-1]
            s = "M" + " L".join(f"{round(x, dokl):g} {round(H - y, dokl):g}" for x, y in pts) + " Z"
            out.append(s.replace("M", "M", 1))
    return " ".join(out)


# --------------------------------------------------------------------------- krój wz. 1976 (szeroki)
#
# Tablice czarne z lat 1976-2000 miały znaki wg normy PN-S-73200. Te same wzory - jako "czcionka
# niebędąca czcionką zwężoną" - są narysowane w skali w załączniku nr 16 do rozporządzenia
# Dz.U. 2017 poz. 2355 (wyciąga je wyciagnij_szerokie.py -> wzory/kroj_szeroki.json).
# Wyjątkiem są litery M i W: od 1999 r. (Dz.U. 1999 nr 59 poz. 632, tablice 5 i 6) zmieszczono je
# w 54 mm, a w 2002 r. zmieniono ponownie. Na wzorach z 1976 r. (M.P. 1976 nr 14 poz. 67) litera M
# ma około 60 mm szerokości, a jej środek sięga podstawy; W jest jej odpowiednikiem (środek do góry).

import os as _os
import json as _json


def _wczytaj_szeroki():
    sciezka = _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), "wzory", "kroj_szeroki.json")
    with open(sciezka, encoding="utf-8") as f:
        return _json.load(f)


def _z_json(g):
    return unary_union([Polygon(p[0], p[1:]) for p in g["wielokaty"]]).buffer(0)


def _normalizuj(geom, H, szer_nom, tol):
    """Rysunki poszczególnych znaków mają w pliku nieco różną skalę - sprowadzamy do wymiarów nominalnych."""
    minx, miny, maxx, maxy = geom.bounds
    geom = affinity.translate(geom, -minx, -miny)
    sy = H / (maxy - miny)
    szer = (maxx - minx) * sy
    sx = sy * (szer_nom / szer) if abs(szer - szer_nom) <= tol else sy
    return affinity.scale(geom, sx, sy, origin=(0, 0))


def lit_M76(W, H, k, a):
    """M wz. 1976: środkowe V sięga linii podstawy (ścięcie o szerokości a)."""
    return lit_M(W, H, k, a, 0.0)


def lit_W76(W, H, k, e, g, f):
    """W wz. 1976: ramiona zewnętrzne pochylone (rozstaw u dołu f), środek sięga górnej krawędzi
    (ścięcie g), stopki o szerokości e."""
    x0 = (W - f) / 2
    xs = (W - g) / 2
    lewa = Polygon([(0, H), (e, H), (x0 + e, 0), (x0, 0)])
    lsr = Polygon([(x0, 0), (x0 + e, 0), (xs + g, H), (xs, H)])
    psr = Polygon([(W - x0 - e, 0), (W - x0, 0), (xs + g, H), (xs, H)])
    prawa = Polygon([(W - e, H), (W, H), (W - x0, 0), (W - x0 - e, 0)])
    return suma(lewa, lsr, psr, prawa)


def zestaw_1976(nazwa):
    dane = _wczytaj_szeroki()
    if nazwa == "s76":
        src, H, W, Wc, k = dane["sam"], 80.0, 54.0, 43.0, 10.0
        tol_l, tol_c = 1.6, 1.2
        mw = dict(W=60.0, a=8.0, e=10.15, g=9.0, f=49.0)
    else:
        src, H, W, Wc, k = dane["mot"], 45.0, 32.0, 28.0, 7.0
        tol_l, tol_c = 1.0, 0.9
        mw = dict(W=36.0, a=6.0, e=7.1, g=6.0, f=27.0)
    g = {}
    for z, opis in src.items():
        cyfra = z.isdigit()
        g[z] = _normalizuj(_z_json(opis), H, Wc if cyfra else W, tol_c if cyfra else tol_l)
    if nazwa == "m76":
        # w rysunku motocyklowym cyfra 9 i prawa strona litery K są przycięte
        g["9"] = affinity.rotate(g["6"], 180, origin=(g["6"].bounds[2] / 2, H / 2))
        ks = _normalizuj(_z_json(dane["sam"]["K"]), 80.0, 54.0, 1.6)
        # punkt styku ramion litery K w kroju samochodowym -> ta sama proporcja w motocyklowym
        a_sam = min(x for x, y in ks.exterior.coords if abs(y - 40.0) < 0.6 and x > 12)
        g["K"] = lit_K(W, H, k, a_sam / 54.0 * W)
    g["M"] = lit_M76(mw["W"], H, k, mw["a"])
    g["W"] = lit_W76(mw["W"], H, k, mw["e"], mw["g"], mw["f"])
    meta = dict(H=H, W=W, k=k, Wc=Wc, kc=k, zast={}, pola_wg_znaku=True)
    return g, meta


_zestaw_2000 = zestaw


def zestaw(nazwa):  # noqa: F811 - rozszerzenie o zestawy wz. 1976
    if nazwa in ("s76", "m76"):
        return zestaw_1976(nazwa)
    return _zestaw_2000(nazwa)
