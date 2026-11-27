//! Geometria: ścieżki, scena w milimetrach oraz dwa wyjścia - raster (tiny-skia) i SVG.

use std::fmt::Write as _;
use std::sync::Arc;
use tiny_skia as sk;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    M(f32, f32),
    L(f32, f32),
    C(f32, f32, f32, f32, f32, f32),
    Z,
}

pub type Sciezka = Arc<Vec<Seg>>;

/// Parser prostych ścieżek SVG (polecenia bezwzględne M, L, C, Z).
pub fn parsuj(d: &str) -> Vec<Seg> {
    let mut segs = Vec::new();
    let mut liczby: Vec<f32> = Vec::with_capacity(6);
    let mut polecenie = ' ';
    let b = d.as_bytes();
    let mut i = 0;
    let wypchnij = |polecenie: char, liczby: &mut Vec<f32>, segs: &mut Vec<Seg>| {
        match polecenie {
            'M' if liczby.len() >= 2 => {
                segs.push(Seg::M(liczby[0], liczby[1]));
                for p in liczby[2..].chunks_exact(2) {
                    segs.push(Seg::L(p[0], p[1]));
                }
            }
            'L' => {
                for p in liczby.chunks_exact(2) {
                    segs.push(Seg::L(p[0], p[1]));
                }
            }
            'C' => {
                for p in liczby.chunks_exact(6) {
                    segs.push(Seg::C(p[0], p[1], p[2], p[3], p[4], p[5]));
                }
            }
            _ => {}
        }
        liczby.clear();
    };
    while i < b.len() {
        let c = b[i] as char;
        if c.is_ascii_alphabetic() {
            wypchnij(polecenie, &mut liczby, &mut segs);
            if c == 'Z' || c == 'z' {
                segs.push(Seg::Z);
                polecenie = ' ';
            } else {
                polecenie = c.to_ascii_uppercase();
            }
            i += 1;
        } else if c == '-' || c == '.' || c.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < b.len() && ((b[i] as char).is_ascii_digit() || b[i] == b'.') {
                i += 1;
            }
            if let Ok(v) = d[start..i].parse::<f32>() {
                liczby.push(v);
            }
        } else {
            i += 1;
        }
    }
    wypchnij(polecenie, &mut liczby, &mut segs);
    segs
}

pub fn prostokat(x: f32, y: f32, w: f32, h: f32) -> Vec<Seg> {
    vec![Seg::M(x, y), Seg::L(x + w, y), Seg::L(x + w, y + h), Seg::L(x, y + h), Seg::Z]
}

const KAPPA: f32 = 0.552_284_8;

pub fn prostokat_zaokr(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<Seg> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    if r <= 0.0 {
        return prostokat(x, y, w, h);
    }
    let k = r * KAPPA;
    let (x1, y1) = (x + w, y + h);
    vec![
        Seg::M(x + r, y),
        Seg::L(x1 - r, y),
        Seg::C(x1 - r + k, y, x1, y + r - k, x1, y + r),
        Seg::L(x1, y1 - r),
        Seg::C(x1, y1 - r + k, x1 - r + k, y1, x1 - r, y1),
        Seg::L(x + r, y1),
        Seg::C(x + r - k, y1, x, y1 - r + k, x, y1 - r),
        Seg::L(x, y + r),
        Seg::C(x, y + r - k, x + r - k, y, x + r, y),
        Seg::Z,
    ]
}

pub fn okrag(cx: f32, cy: f32, r: f32) -> Vec<Seg> {
    let k = r * KAPPA;
    vec![
        Seg::M(cx + r, cy),
        Seg::C(cx + r, cy + k, cx + k, cy + r, cx, cy + r),
        Seg::C(cx - k, cy + r, cx - r, cy + k, cx - r, cy),
        Seg::C(cx - r, cy - k, cx - k, cy - r, cx, cy - r),
        Seg::C(cx + k, cy - r, cx + r, cy - k, cx + r, cy),
        Seg::Z,
    ]
}

pub fn odcinek(x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<Seg> {
    vec![Seg::M(x0, y0), Seg::L(x1, y1)]
}

/// Przekształcenie afiniczne jak `matrix(a b c d e f)` w SVG.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mac(pub [f32; 6]);

impl Mac {
    pub const JEDN: Mac = Mac([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    pub fn przesun(x: f32, y: f32) -> Mac {
        Mac([1.0, 0.0, 0.0, 1.0, x, y])
    }

    /// Przesunięcie i skala (osobno w poziomie i pionie).
    pub fn przesun_skaluj(x: f32, y: f32, sx: f32, sy: f32) -> Mac {
        Mac([sx, 0.0, 0.0, sy, x, y])
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kreska {
    pub grubosc: f32,
    pub przerywana: Option<(f32, f32)>,
}

#[derive(Clone)]
pub struct Ksztalt {
    pub segs: Sciezka,
    pub kolor: [u8; 4],
    pub m: Mac,
    /// `None` - wypełnienie (reguła parzysty-nieparzysty); `Some` - sam obrys.
    pub kreska: Option<Kreska>,
}

#[derive(Clone, Default)]
pub struct Scena {
    pub w: f32,
    pub h: f32,
    pub ksztalty: Vec<Ksztalt>,
}

impl Scena {
    pub fn nowa(w: f32, h: f32) -> Self {
        Self { w, h, ksztalty: Vec::new() }
    }

    pub fn wypelnij(&mut self, segs: Vec<Seg>, kolor: [u8; 4]) {
        self.ksztalty.push(Ksztalt { segs: Arc::new(segs), kolor, m: Mac::JEDN, kreska: None });
    }

    pub fn wypelnij_m(&mut self, segs: Sciezka, kolor: [u8; 4], m: Mac) {
        self.ksztalty.push(Ksztalt { segs, kolor, m, kreska: None });
    }

    pub fn obrysuj(&mut self, segs: Vec<Seg>, kolor: [u8; 4], grubosc: f32, przerywana: Option<(f32, f32)>) {
        self.ksztalty.push(Ksztalt { segs: Arc::new(segs), kolor, m: Mac::JEDN, kreska: Some(Kreska { grubosc, przerywana }) });
    }
}

fn sciezka_sk(segs: &[Seg]) -> Option<sk::Path> {
    let mut pb = sk::PathBuilder::new();
    for s in segs {
        match *s {
            Seg::M(x, y) => pb.move_to(x, y),
            Seg::L(x, y) => pb.line_to(x, y),
            Seg::C(a, b, c, d, e, f) => pb.cubic_to(a, b, c, d, e, f),
            Seg::Z => pb.close(),
        }
    }
    pb.finish()
}

/// Rasteryzacja sceny; `px_mm` - piksele na milimetr. Tło pozostaje przezroczyste.
pub fn rasteryzuj(s: &Scena, px_mm: f32) -> sk::Pixmap {
    let w = (s.w * px_mm).round().max(1.0) as u32;
    let h = (s.h * px_mm).round().max(1.0) as u32;
    let mut pm = sk::Pixmap::new(w, h).expect("rozmiar obrazu");
    let skala_x = w as f32 / s.w;
    let skala_y = h as f32 / s.h;
    for k in &s.ksztalty {
        let Some(path) = sciezka_sk(&k.segs) else { continue };
        let mut paint = sk::Paint::default();
        paint.set_color_rgba8(k.kolor[0], k.kolor[1], k.kolor[2], k.kolor[3]);
        paint.anti_alias = true;
        let m = k.m.0;
        let tr = sk::Transform::from_row(m[0], m[1], m[2], m[3], m[4], m[5]).post_scale(skala_x, skala_y);
        match k.kreska {
            None => pm.fill_path(&path, &paint, sk::FillRule::EvenOdd, tr, None),
            Some(kr) => {
                let stroke = sk::Stroke {
                    width: kr.grubosc,
                    line_cap: sk::LineCap::Butt,
                    line_join: sk::LineJoin::Round,
                    dash: kr.przerywana.and_then(|(a, b)| sk::StrokeDash::new(vec![a, b], 0.0)),
                    ..Default::default()
                };
                pm.stroke_path(&path, &paint, &stroke, tr, None);
            }
        }
    }
    pm
}

fn liczba(out: &mut String, v: f32) {
    let s = format!("{:.3}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    out.push_str(if s.is_empty() || s == "-0" { "0" } else { s });
}

fn sciezka_svg(segs: &[Seg]) -> String {
    let mut d = String::with_capacity(segs.len() * 12);
    for s in segs {
        match *s {
            Seg::M(x, y) => {
                d.push('M');
                liczba(&mut d, x);
                d.push(' ');
                liczba(&mut d, y);
            }
            Seg::L(x, y) => {
                d.push('L');
                liczba(&mut d, x);
                d.push(' ');
                liczba(&mut d, y);
            }
            Seg::C(a, b, c, e, f, g) => {
                d.push('C');
                for (i, v) in [a, b, c, e, f, g].into_iter().enumerate() {
                    if i > 0 {
                        d.push(' ');
                    }
                    liczba(&mut d, v);
                }
            }
            Seg::Z => d.push('Z'),
        }
    }
    d
}

/// Zapis sceny jako samodzielny plik SVG (jednostki: milimetry).
pub fn do_svg(s: &Scena, tytul: &str) -> String {
    let mut o = String::new();
    let _ = writeln!(
        o,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}mm" height="{h}mm">
<title>{t}</title>"#,
        w = s.w,
        h = s.h,
        t = tytul.replace('&', "&amp;").replace('<', "&lt;")
    );
    for k in &s.ksztalty {
        let kolor = format!("#{:02x}{:02x}{:02x}", k.kolor[0], k.kolor[1], k.kolor[2]);
        let mut atr = String::new();
        if k.m != Mac::JEDN {
            let m = k.m.0;
            atr.push_str(" transform=\"matrix(");
            for (i, v) in m.into_iter().enumerate() {
                if i > 0 {
                    atr.push(' ');
                }
                liczba(&mut atr, v);
            }
            atr.push_str(")\"");
        }
        let krycie = k.kolor[3] as f32 / 255.0;
        match k.kreska {
            None => {
                let _ = write!(atr, " fill=\"{kolor}\" fill-rule=\"evenodd\"");
                if k.kolor[3] < 255 {
                    let _ = write!(atr, " fill-opacity=\"{krycie:.3}\"");
                }
            }
            Some(kr) => {
                let _ = write!(atr, " fill=\"none\" stroke=\"{kolor}\" stroke-width=\"{}\" stroke-linejoin=\"round\"", kr.grubosc);
                if let Some((a, b)) = kr.przerywana {
                    let _ = write!(atr, " stroke-dasharray=\"{a} {b}\"");
                }
                if k.kolor[3] < 255 {
                    let _ = write!(atr, " stroke-opacity=\"{krycie:.3}\"");
                }
            }
        }
        let _ = writeln!(o, "<path{atr} d=\"{}\"/>", sciezka_svg(&k.segs));
    }
    o.push_str("</svg>\n");
    o
}

/// Obraz RGBA o niepremnożonej alfie (do schowka i ikony okna).
pub fn rgba_niepremnozone(pm: &sk::Pixmap) -> Vec<u8> {
    let mut out = Vec::with_capacity(pm.data().len());
    for p in pm.pixels() {
        let c = p.demultiply();
        out.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    out
}

#[cfg(test)]
mod testy {
    use super::*;

    #[test]
    fn parser_czyta_polecenia() {
        let s = parsuj("M0 0L10 0L10 5.5ZM1 1L2 2L-3 4Z");
        assert_eq!(s.len(), 8);
        assert_eq!(s[2], Seg::L(10.0, 5.5));
        assert_eq!(s[6], Seg::L(-3.0, 4.0));
        assert_eq!(s[7], Seg::Z);
    }

    #[test]
    fn svg_zawiera_sciezki() {
        let mut sc = Scena::nowa(10.0, 5.0);
        sc.wypelnij(prostokat(0.0, 0.0, 10.0, 5.0), [255, 0, 0, 255]);
        let svg = do_svg(&sc, "test");
        assert!(svg.contains("viewBox=\"0 0 10 5\""));
        assert!(svg.contains("fill=\"#ff0000\""));
    }
}
