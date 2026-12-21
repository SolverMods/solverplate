#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Generator polskich tablic rejestracyjnych.
//! Krój znaków i układy wg rozporządzenia MI z 8.11.2024 (Dz.U. 2024 poz. 1709); wygląd jak menu openOMSI.
//! Tablice wzoru 1976: układy wg zarządzenia MK z 15.03.1976 (M.P. nr 14 poz. 67), krój szeroki wg PN-S-73200
//! (rysunki w skali z zał. 16 do Dz.U. 2017 poz. 2355).

mod dane;
mod geom;
mod kroj_dane;
mod motyw;
mod tablica;

use eframe::egui::{self, pos2, vec2, Align, Align2, Color32, CornerRadius, CursorIcon, Id, Layout, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder};
use motyw::*;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use tablica::*;

const NAZWA: &str = "Generator tablic rejestracyjnych";
/// Rozdzielczości eksportu w pikselach na milimetr.
const PX_MM: [f32; 3] = [2.0, 4.0, 8.0];

const GRUPY: &[(&str, &[Rodzaj])] = &[
    ("Cywilne", &[Rodzaj::Zwyczajna, Rodzaj::Indywidualna, Rodzaj::Zabytkowa, Rodzaj::Elektryczna]),
    ("Czasowe", &[Rodzaj::Tymczasowa, Rodzaj::Badawcza, Rodzaj::Sportowa, Rodzaj::Profesjonalna]),
    ("Specjalne", &[Rodzaj::Dyplomatyczna, Rodzaj::Wojskowa, Rodzaj::Sluzby]),
    ("Historyczne", &[Rodzaj::Wzor1976]),
];

fn main() -> eframe::Result {
    let arg: Vec<String> = std::env::args().collect();
    if arg.len() >= 3 && arg[1] == "--arkusz" {
        arkusz(&arg[2]);
        return Ok(());
    }
    if arg.len() >= 3 && arg[1] == "--ikona" {
        let i = ikona();
        if let Some(mut pm) = tiny_skia::Pixmap::new(i.width, i.height) {
            for (cel, px) in pm.data_mut().chunks_exact_mut(4).zip(i.rgba.chunks_exact(4)) {
                let c = Color32::from_rgba_unmultiplied(px[0], px[1], px[2], px[3]);
                cel.copy_from_slice(&c.to_array());
            }
            let _ = pm.save_png(&arg[2]);
        }
        return Ok(());
    }
    if arg.len() >= 7 && arg[1] == "--zapisz" {
        if let Err(e) = zapisz_z_wiersza_polecen(&arg[2..]) {
            eprintln!("{e}");
            std::process::exit(2);
        }
        return Ok(());
    }
    // rozmiar okna do testów wyglądu: GENERATOR_TABLIC_OKNO="1080x700"
    let rozmiar = std::env::var("GENERATOR_TABLIC_OKNO")
        .ok()
        .and_then(|s| s.split_once('x').and_then(|(a, b)| Some([a.parse::<f32>().ok()?, b.parse::<f32>().ok()?])))
        .unwrap_or([1320.0, 840.0]);
    let opcje = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(NAZWA)
            .with_inner_size(rozmiar)
            .with_min_inner_size([1160.0, 700.0])
            .with_icon(ikona()),
        ..Default::default()
    };
    eframe::run_native(
        NAZWA,
        opcje,
        Box::new(|cc| {
            motyw::ustaw(&cc.egui_ctx);
            Ok(Box::new(Aplikacja::nowa()))
        }),
    )
}

fn c32(k: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(k[0], k[1], k[2], k[3])
}

/// Ikona okna: mała tabliczka z pasem i literami PL.
fn ikona() -> egui::IconData {
    use geom::*;
    let mut s = Scena::nowa(48.0, 48.0);
    s.wypelnij(prostokat_zaokr(1.0, 8.0, 46.0, 32.0, 6.0), BIALY);
    s.wypelnij(prostokat_zaokr(2.0, 9.0, 14.0, 30.0, 5.0), NIEBIESKI_UE);
    s.wypelnij(prostokat(9.0, 9.0, 7.0, 30.0), NIEBIESKI_UE);
    let mut ramka = prostokat_zaokr(1.0, 8.0, 46.0, 32.0, 6.0);
    ramka.extend(prostokat_zaokr(3.4, 10.4, 41.2, 27.2, 3.8));
    s.wypelnij(ramka, CZARNY);
    let kroj = &kroj_dane::KROJ_SAM;
    let sk = 17.0 / kroj.wys;
    let mut x = 19.5;
    for z in ['P', 'L'] {
        if let Some(g) = kroj.glify.iter().find(|g| g.znak == z) {
            s.wypelnij_m(std::sync::Arc::new(parsuj(g.dz)), CZARNY, Mac::przesun_skaluj(x, 15.5, sk, sk));
        }
        x += 12.0;
    }
    for i in 0..5 {
        let kat = (i as f32 * 72.0).to_radians();
        s.wypelnij_m(std::sync::Arc::new(parsuj(kroj_dane::GWIAZDA)), ZOLTY_UE, Mac::przesun_skaluj(9.5 + 3.6 * kat.sin(), 18.5 - 3.6 * kat.cos(), 1.2, 1.2));
    }
    let pm = rasteryzuj(&s, 4.0);
    egui::IconData { rgba: rgba_niepremnozone(&pm), width: pm.width(), height: pm.height() }
}

/// Zapis tablicy bez otwierania okna:
/// `--zapisz <plik.png|.svg> <rodzaj> <format> <miejsce> <pojazd> [flaga] [nalepka|bez-nalepki] [ostre] [tloczenie] [zielone] [gasienicowy] [px=4]`
/// Dla rodzaju `wzor1976`: `[probna|cudzoziemska|dyplomatyczna] [otwory]`.
fn zapisz_z_wiersza_polecen(a: &[String]) -> Result<(), String> {
    let klucz = |s: &str| normalizuj(s);
    let rodzaj = *RODZAJE
        .iter()
        .find(|r| klucz(r.nazwa()).starts_with(&klucz(&a[1])) || format!("{r:?}").to_lowercase().starts_with(&klucz(&a[1])))
        .ok_or_else(|| format!("nieznany rodzaj tablicy: {}", a[1]))?;
    let format = *rodzaj
        .formaty()
        .iter()
        .find(|f| klucz(f.nazwa()).starts_with(&klucz(&a[2])) || format!("{f:?}").to_lowercase().starts_with(&klucz(&a[2])))
        .ok_or_else(|| format!("format {} nie występuje dla tablic: {}", a[2], rodzaj.nazwa()))?;
    let mut t = Tablica::domyslna(rodzaj, format);
    t.miejsce = oczysc(&a[3], 3);
    t.pojazd = oczysc(&a[4], 6);
    let mut px = 4.0f32;
    for o in &a[5..] {
        match o.as_str() {
            "flaga" if rodzaj != Rodzaj::Dyplomatyczna => t.pas = Pas::Flaga,
            "euro" if rodzaj != Rodzaj::Dyplomatyczna => t.pas = Pas::Euro,
            "nalepka" => t.nalepka = Nalepka::Jest,
            "bez-nalepki" => t.nalepka = Nalepka::Brak,
            "ostre" => t.zaokraglone = false,
            "tloczenie" => t.tloczenie = true,
            "zielone" => t.zielone = true,
            "gasienicowy" => t.gasienicowy = true,
            "probna" if rodzaj == Rodzaj::Wzor1976 => t.odmiana = Odmiana76::Probna,
            "cudzoziemska" if rodzaj == Rodzaj::Wzor1976 => t.odmiana = Odmiana76::Cudzoziemska,
            "dyplomatyczna" if rodzaj == Rodzaj::Wzor1976 => t.odmiana = Odmiana76::Dyplomatyczna,
            "otwory" if rodzaj == Rodzaj::Wzor1976 => t.otwory = true,
            inne => match inne.strip_prefix("px=").and_then(|v| v.parse::<f32>().ok()) {
                Some(v) if (0.5..=40.0).contains(&v) => px = v,
                _ => return Err(format!("nieznana opcja: {inne}")),
            },
        }
    }
    if !t.formaty().contains(&t.format) {
        return Err(format!("format {} nie występuje dla tej odmiany tablicy", t.format.nazwa()));
    }
    let scena = t.scena();
    let plik = &a[0];
    if plik.to_lowercase().ends_with(".svg") {
        std::fs::write(plik, geom::do_svg(&scena, &format!("Tablica rejestracyjna {}", t.numer()))).map_err(|e| e.to_string())
    } else {
        geom::rasteryzuj(&scena, px).save_png(plik).map_err(|e| e.to_string())
    }
}

/// Arkusz kontrolny: wszystkie rodzaje i formaty obok siebie (sprawdzenie rysunku bez okna).
fn arkusz(plik: &str) {
    let px = 2.0f32;
    let mut obrazy = Vec::new();
    for &r in RODZAJE {
        if r == Rodzaj::Wzor1976 {
            for &o in ODMIANY76 {
                let baza = Tablica::domyslna_76(o, Format::Jedno);
                let mut wiersz = Vec::new();
                for &f in baza.formaty() {
                    let mut t = Tablica::domyslna_76(o, f);
                    wiersz.push(geom::rasteryzuj(&t.scena(), px));
                    t.otwory = true;
                    t.tloczenie = true;
                    wiersz.push(geom::rasteryzuj(&t.scena(), px));
                }
                obrazy.push(wiersz);
            }
            continue;
        }
        let mut wiersz = Vec::new();
        for &f in r.formaty() {
            for &p in r.pasy() {
                let mut t = Tablica::domyslna(r, f);
                t.pas = p;
                wiersz.push(geom::rasteryzuj(&t.scena(), px));
            }
        }
        obrazy.push(wiersz);
    }
    let odst = 16u32;
    let szer = obrazy.iter().map(|w| w.iter().map(|o| o.width() + odst).sum::<u32>()).max().unwrap_or(1) + odst;
    let wys = obrazy.iter().map(|w| w.iter().map(|o| o.height()).max().unwrap_or(0) + odst).sum::<u32>() + odst;
    let mut pm = tiny_skia::Pixmap::new(szer, wys).expect("arkusz");
    pm.fill(tiny_skia::Color::from_rgba8(28, 28, 28, 255));
    let mut y = odst as i32;
    for w in &obrazy {
        let mut x = odst as i32;
        for o in w {
            pm.draw_pixmap(x, y, o.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
            x += (o.width() + odst) as i32;
        }
        y += (w.iter().map(|o| o.height()).max().unwrap_or(0) + odst) as i32;
    }
    pm.save_png(plik).expect("zapis arkusza");
}

#[derive(Clone, Copy, PartialEq)]
enum KtoraLista {
    Miejsce,
    Panstwo,
}

struct Lista {
    ktora: KtoraLista,
    szukaj: String,
    kotwica: Rect,
    swieza: bool,
}

struct Podglad {
    klucz: u64,
    tex: egui::TextureHandle,
}

struct Aplikacja {
    t: Tablica,
    /// ustawienia zapamiętane osobno dla każdego rodzaju
    pamiec: HashMap<Rodzaj, Tablica>,
    los: Los,
    podglad: Option<Podglad>,
    lista: Option<Lista>,
    eksport: usize,
    /// (treść, czas wygaśnięcia, błąd)
    komunikat: Option<(String, f64, bool)>,
    /// test wyglądu: otwórz listę wyróżników zaraz po starcie (wartość = wpisana fraza)
    test_lista: Option<String>,
    /// test wyglądu: zapisz zrzut okna do pliku PNG po kilku klatkach i zakończ
    test_zrzut: Option<String>,
    klatka: u32,
}

fn oczysc(s: &str, max: usize) -> String {
    s.chars().map(|c| c.to_ascii_uppercase()).filter(|c| c.is_ascii_digit() || LITERY.contains(*c)).take(max).collect()
}

fn normalizuj(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            inny => inny,
        })
        .collect()
}

impl Aplikacja {
    fn nowa() -> Self {
        let mut a = Self {
            t: Tablica::domyslna(Rodzaj::Zwyczajna, Format::Jedno),
            pamiec: HashMap::new(),
            los: Los::z_czasu(),
            podglad: None,
            lista: None,
            eksport: 1,
            komunikat: None,
            test_lista: std::env::var("GENERATOR_TABLIC_LISTA").ok(),
            test_zrzut: std::env::var("GENERATOR_TABLIC_ZRZUT").ok(),
            klatka: 0,
        };
        // stan początkowy do testów wyglądu: GENERATOR_TABLIC_START="rodzaj,format[,pas[,nalepka[,tłoczenie[,odmiana 1976[,otwory]]]]]" (indeksy)
        if let Ok(s) = std::env::var("GENERATOR_TABLIC_START") {
            let n: Vec<usize> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            if let Some(&r) = n.first().and_then(|i| RODZAJE.get(*i)) {
                let f = n.get(1).and_then(|i| r.formaty().get(*i)).copied().unwrap_or(Format::Jedno);
                a.t = Tablica::domyslna(r, f);
                if let Some(&p) = n.get(2).and_then(|i| r.pasy().get(*i)) {
                    a.t.pas = p;
                }
                if let Some(&nal) = n.get(3).and_then(|i| [Nalepka::Brak, Nalepka::Miejsce, Nalepka::Jest].get(*i)) {
                    a.t.nalepka = nal;
                }
                a.t.tloczenie = n.get(4) == Some(&1);
                if r == Rodzaj::Wzor1976 {
                    if let Some(&o) = n.get(5).and_then(|i| ODMIANY76.get(*i)) {
                        let tl = a.t.tloczenie;
                        a.t = Tablica::domyslna_76(o, f);
                        a.t.tloczenie = tl;
                    }
                    a.t.otwory = n.get(6) == Some(&1);
                }
            }
        }
        a
    }

    fn zmien_rodzaj(&mut self, r: Rodzaj) {
        if r == self.t.rodzaj {
            return;
        }
        self.pamiec.insert(self.t.rodzaj, self.t.clone());
        let mut n = self.pamiec.get(&r).cloned().unwrap_or_else(|| Tablica::domyslna(r, Format::Jedno));
        n.zaokraglone = self.t.zaokraglone;
        n.tloczenie = self.t.tloczenie;
        n.nalepka = self.t.nalepka;
        self.t = n;
        self.lista = None;
    }

    fn zmien_format(&mut self, f: Format) {
        if f == self.t.format {
            return;
        }
        let poprzedni = self.t.format;
        self.t.format = f;
        if f == Format::Zmniejszona && poprzedni != Format::Zmniejszona {
            self.t.miejsce = self.t.miejsce.chars().take(1).collect();
        }
        let wzor = if self.t.rodzaj == Rodzaj::Wzor1976 { Tablica::domyslna_76(self.t.odmiana, f) } else { Tablica::domyslna(self.t.rodzaj, f) };
        if !self.t.miejsce_zgodne() {
            self.t.miejsce = wzor.miejsce.clone();
        }
        if self.t.format == Format::Motocykl || !self.t.gasienicowy {
            self.t.gasienicowy = self.t.gasienicowy && f != Format::Motocykl;
        }
        if !self.t.pojazd_zgodny() {
            self.t.pojazd = wzor.pojazd;
            if !self.t.pojazd_zgodny() {
                self.t.losuj(&mut self.los);
            }
        }
        self.lista = None;
    }

    fn zmien_odmiane(&mut self, o: Odmiana76) {
        if o == self.t.odmiana {
            return;
        }
        let mut n = Tablica::domyslna_76(o, self.t.format);
        n.zaokraglone = self.t.zaokraglone;
        n.tloczenie = self.t.tloczenie;
        n.otwory = self.t.otwory;
        // wyróżnik województwa zostaje (dyplomatyczne miały zawsze WA)
        if o != Odmiana76::Dyplomatyczna && self.t.odmiana != Odmiana76::Dyplomatyczna && self.t.miejsce_zgodne() {
            n.miejsce = self.t.miejsce.clone();
        }
        self.t = n;
        self.lista = None;
    }

    fn info(&mut self, ctx: &egui::Context, tresc: String, blad: bool) {
        let teraz = ctx.input(|i| i.time);
        self.komunikat = Some((tresc, teraz + 4.5, blad));
    }

    fn zapisz_png(&mut self, ctx: &egui::Context) {
        let nazwa = format!("{}.png", self.t.numer());
        let Some(sciezka) = rfd::FileDialog::new().set_title("Zapisz tablicę jako PNG").set_file_name(&nazwa).add_filter("Obraz PNG", &["png"]).save_file() else {
            return;
        };
        let pm = geom::rasteryzuj(&self.t.scena(), PX_MM[self.eksport]);
        match pm.save_png(&sciezka) {
            Ok(()) => self.info(ctx, format!("Zapisano {} ({} × {} px)", sciezka.display(), pm.width(), pm.height()), false),
            Err(e) => self.info(ctx, format!("Nie udało się zapisać pliku: {e}"), true),
        }
    }

    fn zapisz_svg(&mut self, ctx: &egui::Context) {
        let nazwa = format!("{}.svg", self.t.numer());
        let Some(sciezka) = rfd::FileDialog::new().set_title("Zapisz tablicę jako SVG").set_file_name(&nazwa).add_filter("Grafika wektorowa SVG", &["svg"]).save_file() else {
            return;
        };
        let svg = geom::do_svg(&self.t.scena(), &format!("Tablica rejestracyjna {}", self.t.numer()));
        match std::fs::write(&sciezka, svg) {
            Ok(()) => self.info(ctx, format!("Zapisano {}", sciezka.display()), false),
            Err(e) => self.info(ctx, format!("Nie udało się zapisać pliku: {e}"), true),
        }
    }

    fn kopiuj(&mut self, ctx: &egui::Context) {
        let pm = geom::rasteryzuj(&self.t.scena(), PX_MM[self.eksport]);
        let obraz = arboard::ImageData { width: pm.width() as usize, height: pm.height() as usize, bytes: std::borrow::Cow::Owned(geom::rgba_niepremnozone(&pm)) };
        match arboard::Clipboard::new().and_then(|mut s| s.set_image(obraz)) {
            Ok(()) => self.info(ctx, format!("Skopiowano obraz do schowka ({} × {} px)", pm.width(), pm.height()), false),
            Err(e) => self.info(ctx, format!("Schowek niedostępny: {e}"), true),
        }
    }

    // ----------------------------------------------------------------------- pasek boczny

    fn pasek_boczny(&mut self, ui: &mut Ui, obszar: Rect) {
        ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
        ui.add_space(18.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
        // znak: tabliczka
        let tb = Rect::from_min_size(pos2(r.min.x + 8.0, r.center().y - 10.0), vec2(30.0, 20.0));
        ui.painter().rect_filled(tb, CornerRadius::same(4), Color32::WHITE);
        ui.painter().rect_filled(Rect::from_min_size(tb.min, vec2(9.0, 20.0)), CornerRadius { nw: 4, sw: 4, ne: 0, se: 0 }, c32(NIEBIESKI_UE));
        ui.painter().rect_stroke(tb, CornerRadius::same(4), Stroke::new(1.6, Color32::from_rgb(16, 16, 16)), StrokeKind::Inside);
        ui.painter().rect_filled(Rect::from_min_size(pos2(tb.min.x + 13.0, tb.center().y - 2.0), vec2(12.0, 4.0)), CornerRadius::same(1), Color32::from_rgb(16, 16, 16));
        ui.painter().text(pos2(r.min.x + 48.0, r.min.y + 10.0), Align2::LEFT_CENTER, "Generator tablic", czcionka(17.0, Waga::Gruba), TEXT);
        ui.painter().text(pos2(r.min.x + 48.0, r.min.y + 28.0), Align2::LEFT_CENTER, "rejestracyjnych", czcionka(11.5, Waga::Srednia), MUTED);
        ui.add_space(14.0);

        for (i, (tytul, rodzaje)) in GRUPY.iter().enumerate() {
            if i > 0 {
                ui.add_space(12.0);
            }
            let (tr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
            ui.painter().text(pos2(tr.min.x + 10.0, tr.center().y), Align2::LEFT_CENTER, *tytul, czcionka(12.0, Waga::Polgruba), MUTED);
            for &r in *rodzaje {
                self.pozycja_nawigacji(ui, r);
            }
        }

        let stopka = pos2(obszar.min.x + 22.0, obszar.max.y - 34.0);
        let zrodlo = if self.t.rodzaj == Rodzaj::Wzor1976 { "M.P. 1976 nr 14 poz. 67, PN-S-73200" } else { "Dz.U. 2024 poz. 1709, zał. 12" };
        ui.painter().text(stopka, Align2::LEFT_CENTER, "Krój i układ znaków:", czcionka(11.5, Waga::Zwykla), MUTED);
        ui.painter().text(stopka + vec2(0.0, 16.0), Align2::LEFT_CENTER, zrodlo, czcionka(11.5, Waga::Srednia), TEXT_2);
    }

    fn pozycja_nawigacji(&mut self, ui: &mut Ui, r: Rodzaj) {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
        let on = self.t.rodzaj == r;
        let h = resp.hovered();
        if on {
            ui.painter().rect_filled(rect, CornerRadius::same(R_SM), SURFACE_3);
        } else if h {
            ui.painter().rect_filled(rect, CornerRadius::same(R_SM), SURFACE_2);
        }
        let (tlo, znaki) = r.barwy();
        let sw = Rect::from_min_size(pos2(rect.min.x + 10.0, rect.center().y - 7.0), vec2(26.0, 14.0));
        ui.painter().rect_filled(sw, CornerRadius::same(3), c32(tlo));
        let bez_pasa = r == Rodzaj::Dyplomatyczna || r == Rodzaj::Wzor1976;
        if !bez_pasa {
            ui.painter().rect_filled(Rect::from_min_size(sw.min, vec2(6.0, 14.0)), CornerRadius { nw: 3, sw: 3, ne: 0, se: 0 }, c32(NIEBIESKI_UE));
        }
        ui.painter().rect_stroke(sw, CornerRadius::same(3), Stroke::new(1.2, c32(znaki)), StrokeKind::Inside);
        let kx = if bez_pasa { sw.min.x + 6.0 } else { sw.min.x + 10.0 };
        ui.painter().rect_filled(Rect::from_min_max(pos2(kx, sw.center().y - 1.5), pos2(sw.max.x - 5.0, sw.center().y + 1.5)), CornerRadius::same(1), c32(znaki));
        let kolor = if on || h { TEXT } else { TEXT_2 };
        ui.painter().text(pos2(rect.min.x + 48.0, rect.center().y), Align2::LEFT_CENTER, r.nazwa(), czcionka(14.0, Waga::Srednia), kolor);
        if on {
            ui.painter().circle_filled(pos2(rect.max.x - 14.0, rect.center().y), 3.0, ACCENT);
        }
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            self.zmien_rodzaj(r);
        }
    }

    // ----------------------------------------------------------------------- panel ustawień

    fn panel(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
        let r = self.t.rodzaj;
        tekst(ui, r.tytul(), czcionka(20.0, Waga::Gruba), TEXT);
        tekst(ui, r.opis(), czcionka(13.0, Waga::Zwykla), MUTED);

        ui.add_space(10.0);
        tytul_sekcji(ui, "Format tablicy");
        self.kafelki_formatu(ui);

        if r == Rodzaj::Wzor1976 {
            ui.add_space(10.0);
            tytul_sekcji(ui, "Odmiana");
            self.kafelki_odmiany(ui);
        }

        if r.pasy().len() > 1 {
            ui.add_space(10.0);
            tytul_sekcji(ui, "Oznaczenie kraju");
            let pasy = r.pasy();
            let nazwy: Vec<&str> = pasy.iter().map(|p| p.nazwa()).collect();
            let wyb = pasy.iter().position(|p| *p == self.t.pas).unwrap_or(0);
            if let Some(i) = segmenty(ui, &nazwy, wyb) {
                self.t.pas = pasy[i];
            }
        }

        ui.add_space(10.0);
        tytul_sekcji(ui, "Numer rejestracyjny");
        self.pola_numeru(ui);

        ui.add_space(10.0);
        tytul_sekcji(ui, "Wygląd");
        if r == Rodzaj::Wzor1976 {
            przelacznik(ui, &mut self.t.otwory, "Otwory montażowe", "cztery otwory 9 × 7 mm jak na wzorach z 1976 r.");
        } else {
            let etykieta = if r.tymczasowa() { "Nalepka ważności" } else { "Nalepka legalizacyjna" };
            tekst(ui, etykieta, czcionka(12.5, Waga::Srednia), TEXT_2);
            let wyb = match self.t.nalepka {
                Nalepka::Brak => 0,
                Nalepka::Miejsce => 1,
                Nalepka::Jest => 2,
            };
            if let Some(i) = segmenty(ui, &["Brak", "Miejsce", "Naklejona"], wyb) {
                self.t.nalepka = [Nalepka::Brak, Nalepka::Miejsce, Nalepka::Jest][i];
            }
            ui.add_space(2.0);
        }
        przelacznik(ui, &mut self.t.zaokraglone, "Zaokrąglone naroża znaków", "jak po tłoczeniu; wyłącz, aby uzyskać ostry wzór");
        przelacznik(ui, &mut self.t.tloczenie, "Efekt tłoczenia", if r == Rodzaj::Wzor1976 { "cień i odblask wypukłych znaków oraz obrzeża" } else { "cień i odblask wypukłych znaków oraz ramki" });
        if r == Rodzaj::Indywidualna {
            przelacznik(ui, &mut self.t.zielone, "Zielone tło", "pojazd elektryczny lub napędzany wodorem");
        }
        if r == Rodzaj::Wojskowa && self.t.format != Format::Motocykl {
            if przelacznik(ui, &mut self.t.gasienicowy, "Pojazd gąsienicowy", "cztery cyfry i litera T na końcu") {
                if self.t.gasienicowy {
                    self.t.pojazd = self.t.pojazd.chars().filter(|c| c.is_ascii_digit()).take(4).collect();
                }
                if !self.t.pojazd_zgodny() {
                    self.t.losuj(&mut self.los);
                }
            }
        }
        ui.add_space(6.0);
    }

    /// Odmiany tablic wzoru 1976: barwa tła i układ numeru.
    fn kafelki_odmiany(&mut self, ui: &mut Ui) {
        let szer = ((ui.available_width() - 8.0) / 2.0).floor();
        let mut klik = None;
        for para in ODMIANY76.chunks(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                for &o in para {
                    let (rect, resp) = ui.allocate_exact_size(vec2(szer, 50.0), Sense::click());
                    let on = self.t.odmiana == o;
                    let tlo = if on { akcent_miekki(SURFACE) } else if resp.hovered() { SURFACE_3 } else { SURFACE_2 };
                    ui.painter().rect_filled(rect, CornerRadius::same(R_SM), tlo);
                    if on {
                        ui.painter().rect_stroke(rect, CornerRadius::same(R_SM), Stroke::new(2.0, ACCENT), StrokeKind::Inside);
                    }
                    let (barwa_tla, barwa_znakow) = o.barwy();
                    let mini = Rect::from_center_size(pos2(rect.min.x + 30.0, rect.center().y), vec2(36.0, 12.0));
                    ui.painter().rect_filled(mini, CornerRadius::same(2), c32(barwa_tla));
                    ui.painter().rect_stroke(mini, CornerRadius::same(2), Stroke::new(1.0, Color32::from_gray(96)), StrokeKind::Outside);
                    ui.painter().rect_filled(Rect::from_min_max(pos2(mini.min.x + 5.0, mini.center().y - 1.5), pos2(mini.max.x - 5.0, mini.center().y + 1.5)), CornerRadius::same(1), c32(barwa_znakow));
                    ui.painter().text(pos2(rect.min.x + 56.0, rect.min.y + 17.0), Align2::LEFT_CENTER, o.nazwa(), czcionka(14.0, Waga::Polgruba), TEXT);
                    ui.painter().with_clip_rect(rect).text(pos2(rect.min.x + 56.0, rect.min.y + 34.0), Align2::LEFT_CENTER, o.opis(), czcionka(12.0, Waga::Zwykla), MUTED);
                    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        klik = Some(o);
                    }
                }
            });
        }
        if let Some(o) = klik {
            self.zmien_odmiane(o);
        }
    }

    fn kafelki_formatu(&mut self, ui: &mut Ui) {
        let formaty = self.t.formaty();
        let szer = ((ui.available_width() - 8.0) / 2.0).floor();
        let mut klik = None;
        for para in formaty.chunks(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                for &f in para {
                    let (rect, resp) = ui.allocate_exact_size(vec2(szer, 50.0), Sense::click());
                    let on = self.t.format == f;
                    let h = resp.hovered();
                    let tlo = if on { akcent_miekki(SURFACE) } else if h { SURFACE_3 } else { SURFACE_2 };
                    ui.painter().rect_filled(rect, CornerRadius::same(R_SM), tlo);
                    if on {
                        ui.painter().rect_stroke(rect, CornerRadius::same(R_SM), Stroke::new(2.0, ACCENT), StrokeKind::Inside);
                    }
                    // miniatura w proporcjach tablicy
                    let (wmm, hmm) = self.t.wymiary_formatu(f);
                    let sk = (36.0 / wmm).min(24.0 / hmm);
                    let mini = Rect::from_center_size(pos2(rect.min.x + 30.0, rect.center().y), vec2(wmm * sk, hmm * sk));
                    let km = if on { ACCENT } else { TEXT_2 };
                    ui.painter().rect_stroke(mini, CornerRadius::same(2), Stroke::new(1.5, km), StrokeKind::Inside);
                    let kreska = |y: f32, lewy: f32| {
                        ui.painter().rect_filled(Rect::from_min_max(pos2(mini.min.x + lewy, y - 1.0), pos2(mini.max.x - 3.5, y + 1.0)), CornerRadius::ZERO, km);
                    };
                    if f.dwurzedowa() {
                        kreska(mini.min.y + mini.height() * 0.34, 8.0);
                        kreska(mini.min.y + mini.height() * 0.68, 3.5);
                    } else {
                        kreska(mini.center().y, 8.0);
                    }
                    ui.painter().text(pos2(rect.min.x + 56.0, rect.min.y + 17.0), Align2::LEFT_CENTER, f.nazwa(), czcionka(14.0, Waga::Polgruba), TEXT);
                    ui.painter().text(pos2(rect.min.x + 56.0, rect.min.y + 34.0), Align2::LEFT_CENTER, format!("{wmm:.0} × {hmm:.0} mm"), czcionka(12.0, Waga::Zwykla), MUTED);
                    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        klik = Some(f);
                    }
                }
            });
        }
        if let Some(f) = klik {
            self.zmien_format(f);
        }
    }

    fn pola_numeru(&mut self, ui: &mut Ui) {
        let font_pola = czcionka(17.0, Waga::Polgruba);
        let (_, max_m) = self.t.dl_miejsca();
        let max_p = self.t.dl_pojazdu();

        // etykiety nad polami
        let szer_m = 132.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
            let (a, _) = ui.allocate_exact_size(vec2(szer_m, 16.0), Sense::hover());
            ui.painter().text(a.left_center(), Align2::LEFT_CENTER, self.t.etykieta_miejsca(), czcionka(12.5, Waga::Srednia), TEXT_2);
            let (b, _) = ui.allocate_exact_size(vec2(ui.available_width().max(10.0), 16.0), Sense::hover());
            ui.painter().text(b.left_center(), Align2::LEFT_CENTER, "Wyróżnik pojazdu", czcionka(12.5, Waga::Srednia), TEXT_2);
        });

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
            // --- wyróżnik miejsca z listą
            let (rect, _) = ui.allocate_exact_size(vec2(szer_m, WYS_KONTROLKI), Sense::hover());
            let id = Id::unique("pole_miejsce");
            let otwarta = matches!(self.lista, Some(Lista { ktora: KtoraLista::Miejsce, .. }));
            tlo_pola(ui, rect, ui.memory(|m| m.has_focus(id)) || otwarta);
            let strz = Rect::from_min_max(pos2(rect.max.x - 32.0, rect.min.y), rect.max);
            let pole = Rect::from_min_max(pos2(rect.min.x + 11.0, rect.min.y), pos2(strz.min.x, rect.max.y));
            let mut bufor = self.t.miejsce.clone();
            let mut d = ui.new_child(UiBuilder::new().max_rect(pole).layout(Layout::left_to_right(Align::Center)));
            let wynik = egui::TextEdit::singleline(&mut bufor)
                .id(id)
                .frame(egui::Frame::NONE)
                .margin(egui::Margin::ZERO)
                .desired_width(pole.width())
                .font(font_pola.clone())
                .text_color(TEXT)
                .char_limit(max_m)
                .show(&mut d);
            if wynik.response.changed() {
                self.t.miejsce = oczysc(&bufor, max_m);
            }
            let rs = ui.interact(strz, Id::unique("strzalka_miejsce"), Sense::click());
            strzalka(ui, strz.center(), if rs.hovered() || otwarta { TEXT } else { MUTED });
            if rs.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.lista = if otwarta { None } else { Some(Lista { ktora: KtoraLista::Miejsce, szukaj: String::new(), kotwica: rect, swieza: true }) };
            }
            if let Some(fraza) = self.test_lista.take() {
                self.lista = Some(Lista { ktora: KtoraLista::Miejsce, szukaj: fraza, kotwica: rect, swieza: true });
            }

            // --- wyróżnik pojazdu
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width().max(60.0), WYS_KONTROLKI), Sense::hover());
            let id = Id::unique("pole_pojazd");
            tlo_pola(ui, rect, ui.memory(|m| m.has_focus(id)));
            let dopisek = match self.t.rodzaj {
                Rodzaj::Badawcza => "+ B",
                Rodzaj::Wojskowa if self.t.gasienicowy => "+ T",
                _ => "",
            };
            let prawy = if dopisek.is_empty() { 11.0 } else { 46.0 };
            let pole = Rect::from_min_max(pos2(rect.min.x + 11.0, rect.min.y), pos2(rect.max.x - prawy, rect.max.y));
            let mut bufor = self.t.pojazd.clone();
            let mut d = ui.new_child(UiBuilder::new().max_rect(pole).layout(Layout::left_to_right(Align::Center)));
            let wynik = egui::TextEdit::singleline(&mut bufor)
                .id(id)
                .frame(egui::Frame::NONE)
                .margin(egui::Margin::ZERO)
                .desired_width(pole.width())
                .font(font_pola.clone())
                .text_color(TEXT)
                .char_limit(max_p)
                .show(&mut d);
            if wynik.response.changed() {
                self.t.pojazd = oczysc(&bufor, max_p);
            }
            if !dopisek.is_empty() {
                ui.painter().text(pos2(rect.max.x - 12.0, rect.center().y), Align2::RIGHT_CENTER, dopisek, czcionka(14.0, Waga::Polgruba), MUTED);
            }
        });

        // --- opis wyróżnika i zgodność z zasobami
        match self.t.opis_miejsca() {
            Some(o) => tekst(ui, &o, czcionka(12.5, Waga::Zwykla), TEXT_2),
            None => tekst(ui, "Nieznany wyróżnik – tablica zostanie narysowana jako fikcyjna.", czcionka(12.5, Waga::Zwykla), WARN),
        };
        if self.t.rodzaj == Rodzaj::Dyplomatyczna {
            self.pole_panstwa(ui);
        }
        let przyklady = self.t.przyklady();
        if self.t.pojazd_zgodny() {
            tekst(ui, &format!("Układy z zasobów: {przyklady}"), czcionka(12.5, Waga::Zwykla), MUTED);
        } else {
            tekst(ui, &format!("Układ spoza zasobów – taki numer nie zostałby wydany. Dozwolone: {przyklady}"), czcionka(12.5, Waga::Zwykla), WARN);
        }

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
            if przycisk(ui, "Losuj numer", Styl::Zwykly, None, WYS_KONTROLKI).clicked() {
                self.t.losuj(&mut self.los);
            }
            if self.t.rodzaj != Rodzaj::Dyplomatyczna && przycisk(ui, "Losuj wszystko", Styl::Duch, None, WYS_KONTROLKI).clicked() {
                self.t.losuj_miejsce(&mut self.los);
                self.t.losuj(&mut self.los);
            }
        });
    }

    /// Wybór państwa lub organizacji (pierwsze trzy cyfry numeru dyplomatycznego).
    fn pole_panstwa(&mut self, ui: &mut Ui) {
        tekst(ui, "Państwo lub organizacja", czcionka(12.5, Waga::Srednia), TEXT_2);
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), WYS_KONTROLKI), Sense::click());
        let otwarta = matches!(self.lista, Some(Lista { ktora: KtoraLista::Panstwo, .. }));
        tlo_pola(ui, rect, otwarta);
        let kod: String = self.t.pojazd.chars().take(3).collect();
        let opis = match dane::znajdz(dane::lista_dyplomacja(), &kod) {
            Some(w) => format!("{}  ·  {}", w.kod, w.nazwa),
            None => "kod spoza wykazu".to_owned(),
        };
        ui.painter().with_clip_rect(rect.shrink2(vec2(11.0, 0.0))).text(pos2(rect.min.x + 11.0, rect.center().y), Align2::LEFT_CENTER, opis, czcionka(14.0, Waga::Zwykla), TEXT);
        strzalka(ui, pos2(rect.max.x - 16.0, rect.center().y), if resp.hovered() || otwarta { TEXT } else { MUTED });
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            self.lista = if otwarta { None } else { Some(Lista { ktora: KtoraLista::Panstwo, szukaj: String::new(), kotwica: rect, swieza: true }) };
        }
        if let Ok(nr) = self.t.pojazd.chars().skip(3).collect::<String>().parse::<u32>() {
            let p = dane::przeznaczenie_dyplomatyczne(nr);
            if !p.is_empty() && self.t.pojazd.len() == 6 {
                tekst(ui, &format!("Przeznaczenie: {p}"), czcionka(12.5, Waga::Zwykla), TEXT_2);
            }
        }
    }

    // ----------------------------------------------------------------------- lista rozwijana

    fn rysuj_liste(&mut self, ui: &mut Ui) {
        let Some(lista) = &mut self.lista else { return };
        let ctx = ui.ctx().clone();
        let pozycje: &'static [dane::Wyroznik] = match lista.ktora {
            KtoraLista::Miejsce => self.t.lista_miejsc(),
            KtoraLista::Panstwo => dane::lista_dyplomacja(),
        };
        let aktualny: String = match lista.ktora {
            KtoraLista::Miejsce => self.t.miejsce.clone(),
            KtoraLista::Panstwo => self.t.pojazd.chars().take(3).collect(),
        };
        let szer = lista.kotwica.width().max(380.0);
        let ekran = ctx.content_rect();
        let wys_listy = 318.0;
        let nad = lista.kotwica.max.y + wys_listy + 30.0 > ekran.max.y;
        let (poz, zaczep) = if nad {
            (pos2(lista.kotwica.min.x, lista.kotwica.min.y - 4.0), Align2::LEFT_BOTTOM)
        } else {
            (pos2(lista.kotwica.min.x, lista.kotwica.max.y + 4.0), Align2::LEFT_TOP)
        };
        let swieza = lista.swieza;
        let mut wybor: Option<String> = None;
        let odp = egui::Area::new(Id::unique("lista_rozwijana")).order(egui::Order::Foreground).pivot(zaczep).fixed_pos(poz).constrain(true).show(&ctx, |ui| {
            egui::Frame::new()
                .fill(SURFACE)
                .stroke(Stroke::new(1.0, LINE_STRONG))
                .corner_radius(CornerRadius::same(R_SM))
                .inner_margin(egui::Margin::same(4))
                .shadow(egui::epaint::Shadow { offset: [0, 10], blur: 30, spread: 0, color: Color32::from_black_alpha(110) })
                .show(ui, |ui| {
                    ui.set_width(szer);
                    ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
                    // pole szukania
                    let (r, _) = ui.allocate_exact_size(vec2(szer, 34.0), Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius::same(4), SURFACE_2);
                    let pole = r.shrink2(vec2(10.0, 0.0));
                    let mut d = ui.new_child(UiBuilder::new().max_rect(pole).layout(Layout::left_to_right(Align::Center)));
                    let id = Id::unique("lista_szukaj");
                    let wynik = egui::TextEdit::singleline(&mut lista.szukaj)
                        .id(id)
                        .frame(egui::Frame::NONE)
                        .margin(egui::Margin::ZERO)
                        .desired_width(pole.width())
                        .font(czcionka(14.0, Waga::Zwykla))
                        .text_color(TEXT)
                        .hint_text("Szukaj kodu lub nazwy…")
                        .show(&mut d);
                    if swieza {
                        wynik.response.request_focus();
                    }
                    ui.add_space(2.0);
                    let q = normalizuj(lista.szukaj.trim());
                    let widoczne: Vec<&dane::Wyroznik> = pozycje
                        .iter()
                        .filter(|w| q.is_empty() || normalizuj(&w.kod).starts_with(&q) || normalizuj(&w.nazwa).contains(&q) || normalizuj(&w.grupa).contains(&q))
                        .collect();
                    if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        if let Some(w) = widoczne.first() {
                            wybor = Some(w.kod.clone());
                        }
                    }
                    if widoczne.is_empty() {
                        let (r, _) = ui.allocate_exact_size(vec2(szer, 40.0), Sense::hover());
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, "Brak wyników", czcionka(13.0, Waga::Zwykla), MUTED);
                    }
                    egui::ScrollArea::vertical().max_height(wys_listy - 40.0).auto_shrink([false, true]).show_rows(ui, 30.0, widoczne.len(), |ui, zakres| {
                        for i in zakres {
                            let w = widoczne[i];
                            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                            if resp.hovered() {
                                ui.painter().rect_filled(r, CornerRadius::same(4), SURFACE_3);
                            }
                            let akt = w.kod == aktualny;
                            let p = ui.painter().with_clip_rect(r.shrink2(vec2(8.0, 0.0)));
                            p.text(pos2(r.min.x + 10.0, r.center().y), Align2::LEFT_CENTER, &w.kod, czcionka(14.0, Waga::Polgruba), if akt { ACCENT } else { TEXT });
                            let x_nazwy = r.min.x + 58.0;
                            let mut prawy = r.max.x - 10.0;
                            if !w.grupa.is_empty() {
                                let g = p.text(pos2(r.max.x - 10.0, r.center().y), Align2::RIGHT_CENTER, &w.grupa, czcionka(12.0, Waga::Zwykla), MUTED);
                                prawy = g.min.x - 10.0;
                            }
                            ui.painter()
                                .with_clip_rect(Rect::from_min_max(pos2(x_nazwy, r.min.y), pos2(prawy, r.max.y)))
                                .text(pos2(x_nazwy, r.center().y), Align2::LEFT_CENTER, &w.nazwa, czcionka(13.5, Waga::Zwykla), TEXT_2);
                            if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                wybor = Some(w.kod.clone());
                            }
                        }
                    });
                });
        });
        lista.swieza = false;
        let ktora = lista.ktora;
        let mut zamknij = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if !swieza && odp.response.clicked_elsewhere() {
            zamknij = true;
        }
        if let Some(kod) = wybor {
            match ktora {
                KtoraLista::Miejsce => {
                    self.t.miejsce = kod;
                    if !self.t.pojazd_zgodny() {
                        self.t.losuj(&mut self.los);
                    }
                }
                KtoraLista::Panstwo => {
                    let reszta: String = self.t.pojazd.chars().skip(3).filter(|c| c.is_ascii_digit()).take(3).collect();
                    self.t.pojazd = format!("{kod}{reszta:0<3}");
                    if !self.t.pojazd_zgodny() {
                        self.t.pojazd = format!("{kod}001");
                    }
                }
            }
            zamknij = true;
        }
        if zamknij {
            self.lista = None;
        }
    }

    // ----------------------------------------------------------------------- podgląd

    fn scena(&mut self, ui: &mut Ui, rect: Rect) {
        let (wmm, hmm) = self.t.wymiary();
        let dost = Rect::from_min_max(pos2(rect.min.x + 36.0, rect.min.y + 76.0), pos2(rect.max.x - 36.0, rect.max.y - 56.0));
        let skala = (dost.width() / wmm).min(dost.height() / hmm).clamp(0.4, 3.6);
        let ppp = ui.ctx().pixels_per_point();
        // rozmiar w całych pikselach ekranu - podgląd bez rozmycia
        let (pw, ph) = ((wmm * skala * ppp).round().max(8.0), (hmm * skala * ppp).round().max(8.0));
        let rozm = vec2(pw / ppp, ph / ppp);
        let lewy_gorny = dost.center() - rozm / 2.0;
        let lewy_gorny = pos2((lewy_gorny.x * ppp).round() / ppp, (lewy_gorny.y * ppp).round() / ppp);
        let pr = Rect::from_min_size(lewy_gorny, rozm);

        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.t.hash(&mut h);
        (pw as u32, ph as u32).hash(&mut h);
        let klucz = h.finish();
        if self.podglad.as_ref().is_none_or(|p| p.klucz != klucz) {
            let pm = geom::rasteryzuj(&self.t.scena(), pw / wmm);
            let obraz = egui::ColorImage::from_rgba_premultiplied([pm.width() as usize, pm.height() as usize], pm.data());
            let tex = ui.ctx().load_texture("podglad", obraz, egui::TextureOptions::LINEAR);
            self.podglad = Some(Podglad { klucz, tex });
        }

        // cień pod tablicą
        let naroze = (10.0 * skala).round();
        for i in 0..7 {
            let e = i as f32 * 2.2;
            ui.painter().rect_filled(pr.translate(vec2(0.0, 7.0)).expand(e), CornerRadius::same((naroze + e).min(255.0) as u8), Color32::from_black_alpha(13));
        }
        if let Some(p) = &self.podglad {
            ui.painter().image(p.tex.id(), pr, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }

        // podpis
        let kroj = self.t.kroj();
        ui.painter().text(pos2(rect.min.x + 20.0, rect.min.y + 26.0), Align2::LEFT_CENTER, self.t.tytul_formatu(), czcionka(16.0, Waga::Polgruba), TEXT);
        ui.painter().text(
            pos2(rect.min.x + 20.0, rect.min.y + 47.0),
            Align2::LEFT_CENTER,
            format!("{wmm:.0} × {hmm:.0} mm  ·  znaki {:.0} mm", kroj.wys),
            czcionka(12.5, Waga::Zwykla),
            MUTED,
        );

        // stan zgodności
        let zgodna = self.t.miejsce_zgodne() && self.t.pojazd_zgodny();
        let (kolor, opis) = if zgodna { (OK, "Numer zgodny z zasobami") } else { (WARN, "Numer spoza zasobów – tablica fikcyjna") };
        let y = rect.max.y - 26.0;
        kropka(ui, pos2(rect.min.x + 24.0, y), kolor);
        ui.painter().text(pos2(rect.min.x + 36.0, y), Align2::LEFT_CENTER, opis, czcionka(12.5, Waga::Zwykla), TEXT_2);
        let px = PX_MM[self.eksport];
        ui.painter().text(pos2(rect.max.x - 20.0, y), Align2::RIGHT_CENTER, format!("PNG {:.0} × {:.0} px", wmm * px, hmm * px), czcionka(12.0, Waga::Zwykla), MUTED);

        // szerokość eksportowanego obrazu
        let etykiety: Vec<String> = PX_MM.iter().map(|p| format!("{:.0} px", wmm * p)).collect();
        let et: Vec<&str> = etykiety.iter().map(|s| s.as_str()).collect();
        let sr = Rect::from_min_size(pos2(rect.max.x - 16.0 - 228.0, rect.min.y + 18.0), vec2(228.0, 34.0));
        let mut ds = ui.new_child(UiBuilder::new().max_rect(sr).layout(Layout::top_down(Align::Min)));
        if let Some(i) = segmenty(&mut ds, &et, self.eksport) {
            self.eksport = i;
        }
    }

    // ----------------------------------------------------------------------- pasek dolny

    fn pasek_dolny(&mut self, ui: &mut Ui, rect: Rect) {
        let ctx = ui.ctx().clone();
        let wew = rect.shrink2(vec2(16.0, 15.0));
        let mut d = ui.new_child(UiBuilder::new().max_rect(wew).layout(Layout::right_to_left(Align::Center)));
        d.spacing_mut().item_spacing = vec2(10.0, 0.0);
        if przycisk(&mut d, "Zapisz PNG", Styl::Glowny, None, 48.0).clicked() {
            self.zapisz_png(&ctx);
        }
        if przycisk(&mut d, "SVG", Styl::Zwykly, Some(64.0), 48.0).clicked() {
            self.zapisz_svg(&ctx);
        }
        if przycisk(&mut d, "Kopiuj", Styl::Zwykly, Some(82.0), 48.0).clicked() {
            self.kopiuj(&ctx);
        }
        // tablica kierunkowa: numer i opis wyróżnika, jak wyświetlacz linii w menu openOMSI
        let lewa_akcji = d.min_rect().min.x - 14.0;
        let znak = Rect::from_min_max(wew.min, pos2(lewa_akcji, wew.max.y));
        if znak.width() < 96.0 {
            return;
        }
        ui.painter().rect_filled(znak, CornerRadius::same(R_SM), SIGN_BG);
        let p = ui.painter().with_clip_rect(znak.shrink2(vec2(12.0, 0.0)));
        let r1 = p.text(pos2(znak.min.x + 16.0, znak.center().y), Align2::LEFT_CENTER, self.t.numer(), czcionka(20.0, Waga::Gruba), SIGN_FG);
        let pod = self.t.opis_miejsca().unwrap_or_else(|| "wyróżnik spoza wykazu".to_owned());
        p.text(pos2(r1.max.x + 16.0, znak.center().y + 1.0), Align2::LEFT_CENTER, pod, czcionka(13.0, Waga::Srednia), SIGN_FG.gamma_multiply(0.62));
    }

    fn rysuj_komunikat(&mut self, ui: &mut Ui, caly: Rect) {
        let Some((tresc, koniec, blad)) = self.komunikat.clone() else { return };
        let teraz = ui.ctx().input(|i| i.time);
        if teraz > koniec {
            self.komunikat = None;
            return;
        }
        ui.ctx().request_repaint_after_secs(0.25);
        let p = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::unique("komunikat")));
        let font = czcionka(13.5, Waga::Srednia);
        let g = p.layout(tresc, font, TEXT, 460.0);
        let rozm = g.size() + vec2(48.0, 24.0);
        let r = Rect::from_min_size(pos2(caly.max.x - rozm.x - 22.0, caly.max.y - rozm.y - 112.0), rozm);
        for i in 0..5 {
            p.rect_filled(r.translate(vec2(0.0, 6.0)).expand(i as f32 * 2.0), CornerRadius::same(R + i * 2), Color32::from_black_alpha(16));
        }
        p.rect_filled(r, CornerRadius::same(R), SURFACE_2);
        p.circle_filled(pos2(r.min.x + 18.0, r.center().y), 4.0, if blad { DANGER } else { OK });
        p.galley(pos2(r.min.x + 34.0, r.min.y + 12.0), g, TEXT);
    }
}

impl eframe::App for Aplikacja {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let caly = ui.max_rect();
        ui.painter().rect_filled(caly, CornerRadius::ZERO, BG);

        let sb = Rect::from_min_max(caly.min, pos2(caly.min.x + 232.0, caly.max.y));
        ui.painter().rect_filled(sb, CornerRadius::ZERO, SIDEBAR);
        {
            let mut d = ui.new_child(UiBuilder::new().max_rect(sb.shrink2(vec2(12.0, 0.0))).layout(Layout::top_down(Align::Min)));
            d.set_clip_rect(sb);
            self.pasek_boczny(&mut d, sb);
        }

        let gl = Rect::from_min_max(pos2(sb.max.x, caly.min.y), caly.max).shrink2(vec2(20.0, 16.0));
        let pw = (gl.width() * 0.37).clamp(376.0, 430.0);
        let panel = Rect::from_min_size(gl.min, vec2(pw, gl.height()));
        let prawa = Rect::from_min_max(pos2(panel.max.x + 16.0, gl.min.y), gl.max);
        let pasek_h = 78.0;
        let scena = Rect::from_min_max(prawa.min, pos2(prawa.max.x, prawa.max.y - pasek_h - 16.0));
        let pasek = Rect::from_min_max(pos2(prawa.min.x, prawa.max.y - pasek_h), prawa.max);
        karta(ui, panel);
        karta(ui, scena);
        karta(ui, pasek);

        {
            let wew = Rect::from_min_max(pos2(panel.min.x + 16.0, panel.min.y + 6.0), pos2(panel.max.x - 4.0, panel.max.y - 6.0));
            let mut d = ui.new_child(UiBuilder::new().max_rect(wew).layout(Layout::top_down(Align::Min)));
            d.set_clip_rect(wew);
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(&mut d, |ui| {
                ui.set_width(ui.available_width() - 14.0);
                ui.add_space(12.0);
                self.panel(ui);
            });
        }
        self.scena(ui, scena);
        self.pasek_dolny(ui, pasek);
        self.rysuj_liste(ui);
        self.rysuj_komunikat(ui, caly);

        if let Some(plik) = self.test_zrzut.clone() {
            self.klatka += 1;
            ui.ctx().request_repaint();
            if self.klatka == 12 {
                ui.ctx().request_screenshot(move |obraz| {
                    let [w, h] = obraz.size;
                    if let Some(mut pm) = tiny_skia::Pixmap::new(w as u32, h as u32) {
                        for (cel, px) in pm.data_mut().chunks_exact_mut(4).zip(obraz.pixels.iter()) {
                            cel.copy_from_slice(&px.to_array());
                        }
                        let _ = pm.save_png(&plik);
                    }
                    std::process::exit(0);
                });
            }
        }
    }
}
