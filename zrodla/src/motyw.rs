//! Wygląd wzorowany na menu openOMSI: płaskie grafitowe powierzchnie, jeden bursztynowy akcent
//! (barwa tablicy kierunkowej), krój Inter. Bez poświat, szkła i gradientów.

use eframe::egui::{self, pos2, vec2, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui};
use std::sync::Arc;

pub const BG: Color32 = Color32::from_rgb(18, 18, 18);
pub const SIDEBAR: Color32 = Color32::from_rgb(23, 23, 23);
pub const SURFACE: Color32 = Color32::from_rgb(28, 28, 28);
pub const SURFACE_2: Color32 = Color32::from_rgb(37, 37, 37);
pub const SURFACE_3: Color32 = Color32::from_rgb(47, 47, 47);
pub const CONTROL: Color32 = Color32::from_rgb(58, 58, 58);
pub const LINE_STRONG: Color32 = Color32::from_rgb(47, 47, 47);
pub const TEXT: Color32 = Color32::from_rgb(237, 237, 237);
pub const TEXT_2: Color32 = Color32::from_rgb(184, 184, 184);
pub const MUTED: Color32 = Color32::from_rgb(138, 138, 138);
pub const ACCENT: Color32 = Color32::from_rgb(240, 165, 17);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(243, 183, 65);
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(26, 18, 6);
pub const OK: Color32 = Color32::from_rgb(76, 183, 130);
pub const WARN: Color32 = Color32::from_rgb(224, 164, 58);
pub const DANGER: Color32 = Color32::from_rgb(229, 83, 75);
pub const SIGN_BG: Color32 = Color32::from_rgb(14, 15, 17);
pub const SIGN_FG: Color32 = Color32::from_rgb(255, 176, 46);

pub const R: u8 = 8;
pub const R_SM: u8 = 6;
pub const WYS_KONTROLKI: f32 = 36.0;

/// Bursztyn o kryciu 14 % na danym tle (odpowiednik --accent-soft).
pub fn akcent_miekki(tlo: Color32) -> Color32 {
    let m = |a: u8, b: u8| (a as f32 * 0.14 + b as f32 * 0.86).round() as u8;
    Color32::from_rgb(m(ACCENT.r(), tlo.r()), m(ACCENT.g(), tlo.g()), m(ACCENT.b(), tlo.b()))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Waga {
    Zwykla,
    Srednia,
    Polgruba,
    Gruba,
}

pub fn czcionka(rozmiar: f32, waga: Waga) -> FontId {
    let rodzina = match waga {
        Waga::Zwykla => FontFamily::Proportional,
        Waga::Srednia => FontFamily::Name("medium".into()),
        Waga::Polgruba => FontFamily::Name("semibold".into()),
        Waga::Gruba => FontFamily::Name("bold".into()),
    };
    FontId::new(rozmiar, rodzina)
}

static INTER: &[u8] = include_bytes!("../assets/InterVariable.ttf");

pub fn ustaw(ctx: &egui::Context) {
    let mut fonty = egui::FontDefinitions::empty();
    for (nazwa, waga) in [("inter", 400.0f32), ("inter-medium", 500.0), ("inter-semibold", 600.0), ("inter-bold", 700.0)] {
        let mut dane = egui::FontData::from_static(INTER);
        dane.tweak.coords = egui::epaint::text::VariationCoords::new([("wght", waga), ("opsz", 14.0)]);
        fonty.font_data.insert(nazwa.to_owned(), Arc::new(dane));
    }
    fonty.families.insert(FontFamily::Proportional, vec!["inter".to_owned()]);
    fonty.families.insert(FontFamily::Monospace, vec!["inter".to_owned()]);
    fonty.families.insert(FontFamily::Name("medium".into()), vec!["inter-medium".to_owned()]);
    fonty.families.insert(FontFamily::Name("semibold".into()), vec!["inter-semibold".to_owned()]);
    fonty.families.insert(FontFamily::Name("bold".into()), vec!["inter-bold".to_owned()]);
    ctx.set_fonts(fonty);

    ctx.global_style_mut(|s| {
        s.visuals = egui::Visuals::dark();
        s.visuals.override_text_color = Some(TEXT);
        s.visuals.panel_fill = BG;
        s.visuals.window_fill = SURFACE;
        s.visuals.extreme_bg_color = SURFACE_2;
        s.visuals.selection.bg_fill = Color32::from_rgb(112, 80, 16);
        s.visuals.selection.stroke = Stroke::new(1.0, ACCENT);
        s.visuals.text_cursor.stroke = Stroke::new(2.0, ACCENT);
        s.spacing.item_spacing = vec2(8.0, 8.0);
    });
}

/// Tekst zawijany do dostępnej szerokości.
pub fn tekst(ui: &mut Ui, t: &str, font: FontId, kolor: Color32) -> Response {
    let galley = ui.painter().layout(t.to_owned(), font, kolor, ui.available_width().max(40.0));
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, kolor);
    resp
}

pub fn szerokosc_tekstu(ui: &Ui, t: &str, font: FontId) -> f32 {
    ui.painter().layout_no_wrap(t.to_owned(), font, Color32::WHITE).size().x
}

pub fn tytul_sekcji(ui: &mut Ui, t: &str) {
    tekst(ui, t, czcionka(13.0, Waga::Polgruba), MUTED);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Styl {
    Zwykly,
    Glowny,
    Duch,
}

/// Przycisk: tło powierzchni, bursztynowy dla głównego działania.
pub fn przycisk(ui: &mut Ui, etykieta: &str, styl: Styl, szer: Option<f32>, wys: f32) -> Response {
    let duzy = wys > 40.0;
    let font = czcionka(if duzy { 15.0 } else { 14.0 }, if styl == Styl::Glowny { Waga::Polgruba } else { Waga::Srednia });
    let w = szer.unwrap_or_else(|| szerokosc_tekstu(ui, etykieta, font.clone()) + if duzy { 44.0 } else { 28.0 });
    let (rect, resp) = ui.allocate_exact_size(vec2(w, wys), Sense::click());
    let h = resp.hovered();
    let (tlo, kolor) = match styl {
        Styl::Glowny => (if h { ACCENT_HOVER } else { ACCENT }, ACCENT_TEXT),
        Styl::Zwykly => (if h { SURFACE_3 } else { SURFACE_2 }, TEXT),
        Styl::Duch => (if h { SURFACE_2 } else { Color32::TRANSPARENT }, if h { TEXT } else { TEXT_2 }),
    };
    ui.painter().rect_filled(rect, CornerRadius::same(R_SM), tlo);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, etykieta, font, kolor);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Wybór segmentowy na całą szerokość; zwraca indeks klikniętej opcji.
pub fn segmenty(ui: &mut Ui, opcje: &[&str], wybrany: usize) -> Option<usize> {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, 34.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(R_SM), SURFACE_2);
    let n = opcje.len().max(1) as f32;
    let wew = rect.shrink(3.0);
    let sw = (wew.width() - 2.0 * (n - 1.0)) / n;
    let mut klik = None;
    for (i, o) in opcje.iter().enumerate() {
        let r = Rect::from_min_size(pos2(wew.min.x + i as f32 * (sw + 2.0), wew.min.y), vec2(sw, wew.height()));
        let resp = ui.interact(r, ui.scope_id().with(("seg", *o, i)), Sense::click());
        let on = i == wybrany;
        if on {
            ui.painter().rect_filled(r, CornerRadius::same(4), CONTROL);
        }
        let kolor = if on || resp.hovered() { TEXT } else { TEXT_2 };
        ui.painter().with_clip_rect(r).text(r.center(), Align2::CENTER_CENTER, *o, czcionka(13.0, Waga::Srednia), kolor);
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() && !on {
            klik = Some(i);
        }
    }
    klik
}

/// Przełącznik z tytułem i opisem; zwraca true po zmianie.
pub fn przelacznik(ui: &mut Ui, wart: &mut bool, tytul: &str, opis: &str) -> bool {
    let w = ui.available_width();
    let wys = if opis.is_empty() { 30.0 } else { 40.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, wys), Sense::click());
    let tor = Rect::from_min_size(pos2(rect.min.x, rect.center().y - 10.0), vec2(36.0, 20.0));
    let t = ui.ctx().animate_bool(resp.id, *wart);
    let mieszaj = |a: Color32, b: Color32| {
        let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
        Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
    };
    ui.painter().rect_filled(tor, CornerRadius::same(10), mieszaj(CONTROL, ACCENT));
    ui.painter().circle_filled(pos2(tor.min.x + 10.0 + 16.0 * t, tor.center().y), 8.0, mieszaj(TEXT_2, ACCENT_TEXT));
    let x = tor.max.x + 12.0;
    if opis.is_empty() {
        ui.painter().text(pos2(x, rect.center().y), Align2::LEFT_CENTER, tytul, czcionka(14.0, Waga::Srednia), TEXT);
    } else {
        ui.painter().text(pos2(x, rect.min.y + 11.0), Align2::LEFT_CENTER, tytul, czcionka(14.0, Waga::Srednia), TEXT);
        ui.painter().with_clip_rect(rect).text(pos2(x, rect.min.y + 29.0), Align2::LEFT_CENTER, opis, czcionka(12.0, Waga::Zwykla), MUTED);
    }
    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        *wart = !*wart;
        return true;
    }
    false
}

/// Tło pola tekstowego / listy: powierzchnia 2, przy aktywności 3 z miękką bursztynową obwódką.
pub fn tlo_pola(ui: &Ui, rect: Rect, aktywne: bool) {
    ui.painter().rect_filled(rect, CornerRadius::same(R_SM), if aktywne { SURFACE_3 } else { SURFACE_2 });
    if aktywne {
        ui.painter().rect_stroke(rect, CornerRadius::same(R_SM), Stroke::new(2.0, akcent_miekki(SURFACE)), StrokeKind::Outside);
    }
}

/// Strzałka listy rozwijanej.
pub fn strzalka(ui: &Ui, srodek: Pos2, kolor: Color32) {
    let s = Stroke::new(1.8, kolor);
    ui.painter().line_segment([pos2(srodek.x - 4.0, srodek.y - 2.0), pos2(srodek.x, srodek.y + 2.0)], s);
    ui.painter().line_segment([pos2(srodek.x, srodek.y + 2.0), pos2(srodek.x + 4.0, srodek.y - 2.0)], s);
}

pub fn kropka(ui: &Ui, srodek: Pos2, kolor: Color32) {
    ui.painter().circle_filled(srodek, 4.0, kolor);
}

/// Karta: zaokrąglona powierzchnia.
pub fn karta(ui: &Ui, rect: Rect) {
    ui.painter().rect_filled(rect, CornerRadius::same(R), SURFACE);
}
