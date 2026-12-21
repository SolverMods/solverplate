//! Model tablicy rejestracyjnej: rodzaje, formaty, zasoby numerów oraz układ znaków
//! wg załącznika nr 12 do rozporządzenia MI z 8.11.2024 (Dz.U. 2024 poz. 1709), rys. 1 i 8-27.
//! Tablice wzoru 1976 (czarne): zarządzenie Ministra Komunikacji z 15.03.1976 (M.P. 1976 nr 14 poz. 67).

use crate::dane;
use crate::geom::*;
use crate::kroj_dane::{self as kd, Glif, Kroj};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Rodzaj {
    Zwyczajna,
    Indywidualna,
    Zabytkowa,
    Elektryczna,
    Tymczasowa,
    Badawcza,
    Sportowa,
    Profesjonalna,
    Dyplomatyczna,
    Wojskowa,
    Sluzby,
    Wzor1976,
}

/// Odmiany tablic wzoru 1976 (§ 3 i 4 zarządzenia z 15.03.1976).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Odmiana76 {
    Zwyczajna,
    Probna,
    Cudzoziemska,
    Dyplomatyczna,
}

pub const ODMIANY76: &[Odmiana76] = &[Odmiana76::Zwyczajna, Odmiana76::Probna, Odmiana76::Cudzoziemska, Odmiana76::Dyplomatyczna];

impl Odmiana76 {
    pub fn nazwa(self) -> &'static str {
        match self {
            Odmiana76::Zwyczajna => "Zwyczajna",
            Odmiana76::Probna => "Próbna",
            Odmiana76::Cudzoziemska => "Cudzoziemska",
            Odmiana76::Dyplomatyczna => "Dyplomatyczna",
        }
    }

    pub fn opis(self) -> &'static str {
        match self {
            Odmiana76::Zwyczajna => "wzór ABC 1234",
            Odmiana76::Probna => "wzór XAB 1234",
            Odmiana76::Cudzoziemska => "wzór IAB 1234",
            Odmiana76::Dyplomatyczna => "wzór WA 12 345",
        }
    }

    /// Barwy: (tło, znaki).
    pub fn barwy(self) -> ([u8; 4], [u8; 4]) {
        match self {
            Odmiana76::Zwyczajna => (CZARNY_76, BIALY_76),
            Odmiana76::Probna => (CZERWONY_76, BIALY_76),
            Odmiana76::Cudzoziemska => (ZIELONY_76, BIALY_76),
            Odmiana76::Dyplomatyczna => (NIEBIESKI_76, BIALY_76),
        }
    }

    /// Stała pierwsza litera numeru (X - znaki próbne, I - cudzoziemcy).
    pub fn przedrostek(self) -> Option<char> {
        match self {
            Odmiana76::Probna => Some('X'),
            Odmiana76::Cudzoziemska => Some('I'),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Format {
    Jedno,
    Dwu,
    Zmniejszona,
    Motocykl,
    Motorower,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pas {
    Euro,
    Flaga,
    Brak,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Nalepka {
    Brak,
    Miejsce,
    Jest,
}

pub const RODZAJE: &[Rodzaj] = &[
    Rodzaj::Zwyczajna,
    Rodzaj::Indywidualna,
    Rodzaj::Zabytkowa,
    Rodzaj::Elektryczna,
    Rodzaj::Tymczasowa,
    Rodzaj::Badawcza,
    Rodzaj::Sportowa,
    Rodzaj::Profesjonalna,
    Rodzaj::Dyplomatyczna,
    Rodzaj::Wojskowa,
    Rodzaj::Sluzby,
    Rodzaj::Wzor1976,
];

pub const BIALY: [u8; 4] = [255, 255, 255, 255];
pub const CZARNY: [u8; 4] = [18, 18, 18, 255];
pub const ZOLTY: [u8; 4] = [248, 184, 0, 255];
pub const ZIELONE_TLO: [u8; 4] = [143, 207, 152, 255];
pub const CZERWONY: [u8; 4] = [200, 22, 30, 255];
pub const ZIELONY: [u8; 4] = [0, 124, 62, 255];
pub const NIEBIESKI: [u8; 4] = [20, 80, 160, 255];
pub const NIEBIESKI_UE: [u8; 4] = [0, 51, 153, 255];
pub const ZOLTY_UE: [u8; 4] = [255, 204, 0, 255];
pub const CZERWONY_FLAGI: [u8; 4] = [220, 20, 60, 255];
pub const CZARNY_76: [u8; 4] = [20, 20, 21, 255];
pub const BIALY_76: [u8; 4] = [244, 244, 242, 255];
pub const CZERWONY_76: [u8; 4] = [178, 24, 28, 255];
pub const ZIELONY_76: [u8; 4] = [28, 104, 58, 255];
pub const NIEBIESKI_76: [u8; 4] = [22, 70, 150, 255];

impl Rodzaj {
    pub fn nazwa(self) -> &'static str {
        match self {
            Rodzaj::Zwyczajna => "Zwyczajne",
            Rodzaj::Indywidualna => "Indywidualne",
            Rodzaj::Zabytkowa => "Zabytkowe",
            Rodzaj::Elektryczna => "Elektryczne",
            Rodzaj::Tymczasowa => "Tymczasowe",
            Rodzaj::Badawcza => "Badawcze",
            Rodzaj::Sportowa => "Sportowe",
            Rodzaj::Profesjonalna => "Profesjonalne",
            Rodzaj::Dyplomatyczna => "Dyplomatyczne",
            Rodzaj::Wojskowa => "Wojskowe",
            Rodzaj::Sluzby => "Służby państwowe",
            Rodzaj::Wzor1976 => "Wzór 1976",
        }
    }

    pub fn tytul(self) -> &'static str {
        match self {
            Rodzaj::Zwyczajna => "Tablice zwyczajne",
            Rodzaj::Indywidualna => "Tablice indywidualne",
            Rodzaj::Zabytkowa => "Tablice zabytkowe",
            Rodzaj::Elektryczna => "Tablice pojazdów elektrycznych i wodorowych",
            Rodzaj::Tymczasowa => "Tablice tymczasowe",
            Rodzaj::Badawcza => "Tablice tymczasowe badawcze",
            Rodzaj::Sportowa => "Tablice dla samochodów sportowych",
            Rodzaj::Profesjonalna => "Tablice profesjonalne",
            Rodzaj::Dyplomatyczna => "Tablice dyplomatyczne",
            Rodzaj::Wojskowa => "Tablice pojazdów Sił Zbrojnych RP",
            Rodzaj::Sluzby => "Tablice służb państwowych",
            Rodzaj::Wzor1976 => "Tablice wzoru 1976",
        }
    }

    pub fn opis(self) -> &'static str {
        match self {
            Rodzaj::Zwyczajna => "Białe tło, czarne znaki. Wyróżnik powiatu i wyróżnik pojazdu z zasobów określonych w rozporządzeniu.",
            Rodzaj::Indywidualna => "Litera i cyfra województwa oraz własny wyróżnik: 3–5 liter, z których dwie ostatnie mogą być cyframi.",
            Rodzaj::Zabytkowa => "Żółte tło, czarne znaki i symbol pojazdu zabytkowego po prawej stronie.",
            Rodzaj::Elektryczna => "Jasnozielone tło, czarne znaki – wydawane od 2020 r. dla pojazdów elektrycznych i napędzanych wodorem.",
            Rodzaj::Tymczasowa => "Białe tło, czerwone znaki, okrągła nalepka z terminem ważności.",
            Rodzaj::Badawcza => "Tymczasowe z literą B – wydawane do 10 lipca 2019 r. pojazdom testowanym.",
            Rodzaj::Sportowa => "Żółte tło, czerwone znaki – tymczasowe dla samochodu przeznaczonego do zawodów sportowych (od grudnia 2024 r.).",
            Rodzaj::Profesjonalna => "Białe tło, zielone znaki – dla producentów, sprzedawców i jednostek badawczych (od lipca 2019 r.).",
            Rodzaj::Dyplomatyczna => "Niebieskie tło, białe znaki, bez eurobandu. Trzy pierwsze cyfry oznaczają państwo lub organizację.",
            Rodzaj::Wojskowa => "Pierwsza litera U, druga oznacza przeznaczenie pojazdu. Pojazdy gąsienicowe mają na końcu literę T.",
            Rodzaj::Sluzby => "Pierwsza litera H, druga oznacza służbę (HP – Policja, HW – Straż Graniczna, HC – Służba Celno-Skarbowa…).",
            Rodzaj::Wzor1976 => "Czarne tablice z lat 1976–2000: dwie litery województwa, litera serii i cztery cyfry, szeroki krój znaków.",
        }
    }

    pub fn formaty(self) -> &'static [Format] {
        use Format::*;
        match self {
            Rodzaj::Zwyczajna | Rodzaj::Zabytkowa | Rodzaj::Elektryczna | Rodzaj::Tymczasowa => &[Jedno, Dwu, Zmniejszona, Motocykl, Motorower],
            Rodzaj::Indywidualna | Rodzaj::Wojskowa | Rodzaj::Sluzby | Rodzaj::Wzor1976 => &[Jedno, Dwu, Motocykl],
            Rodzaj::Badawcza => &[Jedno, Dwu],
            Rodzaj::Sportowa => &[Jedno, Zmniejszona],
            Rodzaj::Profesjonalna | Rodzaj::Dyplomatyczna => &[Jedno, Dwu, Motocykl, Motorower],
        }
    }

    pub fn pasy(self) -> &'static [Pas] {
        match self {
            Rodzaj::Dyplomatyczna | Rodzaj::Wzor1976 => &[Pas::Brak],
            _ => &[Pas::Euro, Pas::Flaga],
        }
    }

    /// Barwy: (tło, znaki i ramka).
    pub fn barwy(self) -> ([u8; 4], [u8; 4]) {
        match self {
            Rodzaj::Zwyczajna | Rodzaj::Indywidualna | Rodzaj::Wojskowa | Rodzaj::Sluzby => (BIALY, CZARNY),
            Rodzaj::Zabytkowa => (ZOLTY, CZARNY),
            Rodzaj::Elektryczna => (ZIELONE_TLO, CZARNY),
            Rodzaj::Tymczasowa | Rodzaj::Badawcza => (BIALY, CZERWONY),
            Rodzaj::Sportowa => (ZOLTY, CZERWONY),
            Rodzaj::Profesjonalna => (BIALY, ZIELONY),
            Rodzaj::Dyplomatyczna => (NIEBIESKI, BIALY),
            Rodzaj::Wzor1976 => (CZARNY_76, BIALY_76),
        }
    }

    pub fn tymczasowa(self) -> bool {
        matches!(self, Rodzaj::Tymczasowa | Rodzaj::Badawcza | Rodzaj::Sportowa)
    }
}

impl Format {
    pub fn wymiary(self) -> (f32, f32) {
        match self {
            Format::Jedno => (520.0, 114.0),
            Format::Dwu => (305.0, 214.0),
            Format::Zmniejszona => (305.0, 114.0),
            Format::Motocykl => (190.0, 150.0),
            Format::Motorower => (140.0, 114.0),
        }
    }

    pub fn nazwa(self) -> &'static str {
        match self {
            Format::Jedno => "Jednorzędowa",
            Format::Dwu => "Dwurzędowa",
            Format::Zmniejszona => "Zmniejszona",
            Format::Motocykl => "Motocyklowa",
            Format::Motorower => "Motorowerowa",
        }
    }

    pub fn tytul(self) -> &'static str {
        match self {
            Format::Jedno => "Jednorzędowa samochodowa",
            Format::Dwu => "Dwurzędowa samochodowa",
            Format::Zmniejszona => "Zmniejszona samochodowa",
            Format::Motocykl => "Motocyklowa",
            Format::Motorower => "Motorowerowa",
        }
    }

    pub fn kroj(self) -> &'static Kroj {
        match self {
            Format::Jedno | Format::Dwu | Format::Zmniejszona => &kd::KROJ_SAM,
            Format::Motocykl => &kd::KROJ_MOT,
            Format::Motorower => &kd::KROJ_MRW,
        }
    }

    pub fn dwurzedowa(self) -> bool {
        matches!(self, Format::Dwu | Format::Motocykl | Format::Motorower)
    }
}

impl Pas {
    pub fn nazwa(self) -> &'static str {
        match self {
            Pas::Euro => "Euroband (UE)",
            Pas::Flaga => "Flaga PL (2000–2006)",
            Pas::Brak => "Bez pasa",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Tablica {
    pub rodzaj: Rodzaj,
    pub format: Format,
    pub pas: Pas,
    /// wyróżnik miejsca (powiatu, województwa, służby…)
    pub miejsce: String,
    /// wyróżnik pojazdu
    pub pojazd: String,
    pub nalepka: Nalepka,
    /// naroża znaków zaokrąglone jak po tłoczeniu
    pub zaokraglone: bool,
    /// cień i odblask wytłoczenia
    pub tloczenie: bool,
    /// zielone tło (pojazd elektryczny) na tablicy indywidualnej
    pub zielone: bool,
    /// wojskowy pojazd gąsienicowy (litera T na końcu)
    pub gasienicowy: bool,
    /// odmiana tablicy wzoru 1976
    pub odmiana: Odmiana76,
    /// otwory montażowe wg wzorów z 1976 r.
    pub otwory: bool,
}

// --------------------------------------------------------------------------- zasoby numerów

/// Litery dopuszczone w wyróżniku pojazdu (bez B, D, I, O, Z oraz Q).
pub const LITERY_POJAZDU: &str = "ACEFGHJKLMNPRSTUVWXY";
pub const LITERY: &str = "ABCDEFGHIJKLMNOPRSTUVWXYZ";

const ZW_2: &[&str] = &["#####", "####@", "###@@", "%@###", "%@@##"];
const ZW_3: &[&str] = &["@###", "##@@", "%@##", "##@%", "%@@%", "@@##", "#####", "####@", "###@@"];
const MOTO_2: &[&str] = &["####", "###@", "##@%", "%@##", "@###", "##@@", "%@@%", "@@##"];
const MOTO_3: &[&str] = &["@###", "##@@", "%@##", "##@%", "%@@%", "@@##", "@##@", "@%@@"];
const ZMN: &[&str] = &["###", "##@", "%@%", "@##", "%@@", "@@%", "@%@"];
const ZAB_2: &[&str] = &["##@", "###"];
const ZAB_3: &[&str] = &["%@", "##", "@%"];
const TYMCZ: &[&str] = &["####", "###@"];
const BAD: &[&str] = &["###"];
const PROF: &[&str] = &["##P##", "##P%@"];
const SLUZ: &[&str] = &["*###", "##**"];
const DYPL: &[&str] = &["######"];
const W76_ZWYCZAJNA: &[&str] = &["*####", "*###*"];
const W76_CZTERY: &[&str] = &["####"];
const W76_DYPL: &[&str] = &["#####"];
const WOJ_SAM: &[&str] = &["#####"];
const WOJ_MOT: &[&str] = &["####"];
const INDYW: &[&str] = &["*****", "****", "***", "****#", "***#", "**#", "***##", "**##", "*##", "***#*", "**#*", "*#*"];

const SLOWA: &[&str] = &[
    "HAKER", "OMSI", "BUS", "SOLAR", "TROLL", "KOT", "AUTO", "MAKS", "RAJD", "TURBO", "SZEF", "LEW", "ZUCH", "BOSS", "KROL",
    "MISTR", "PIES", "ROBOT", "SMOK", "TYGRS", "WILK", "ZEFIR", "BYK", "JAZDA", "KLASA", "LIDER", "MOTOR", "PILOT", "RAKTA",
    "SOKOL", "TRASA", "LINIA", "DIESL", "VOLT", "GAZ", "ASX", "FAN", "DRIFT", "KING", "WOZ",
];

fn pasuje(wzor: &str, tekst: &str) -> bool {
    if wzor.chars().count() != tekst.chars().count() {
        return false;
    }
    let mut same_zera = true;
    let mut sa_cyfry = false;
    for (w, c) in wzor.chars().zip(tekst.chars()) {
        let ok = match w {
            '#' => c.is_ascii_digit(),
            '%' => c.is_ascii_digit() && c != '0',
            '@' => LITERY_POJAZDU.contains(c),
            '*' => LITERY.contains(c),
            inny => inny == c,
        };
        if !ok {
            return false;
        }
        if c.is_ascii_digit() {
            sa_cyfry = true;
            if c != '0' {
                same_zera = false;
            }
        }
    }
    // numery liczone od 001: same zera nie występują (nie dotyczy pojedynczej cyfry)
    let cyfr = wzor.chars().filter(|c| *c == '#').count();
    !(sa_cyfry && same_zera && cyfr >= 2)
}

/// Prosty generator liczb pseudolosowych (xorshift64*).
pub struct Los(pub u64);

impl Los {
    pub fn z_czasu() -> Self {
        let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0x9E37_79B9);
        Los(n | 1)
    }

    pub fn nast(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn z(&mut self, n: usize) -> usize {
        ((self.nast() >> 33) as usize) % n.max(1)
    }

    fn znak(&mut self, zbior: &str) -> char {
        let b = zbior.as_bytes();
        b[self.z(b.len())] as char
    }
}

impl Tablica {
    pub fn domyslna(rodzaj: Rodzaj, format: Format) -> Self {
        use Format::*;
        let (m, p) = match (rodzaj, format) {
            (Rodzaj::Zwyczajna, Jedno | Dwu) => ("SB", "101AU"),
            (Rodzaj::Zwyczajna, Zmniejszona) => ("W", "A01"),
            (Rodzaj::Zwyczajna, Motocykl) => ("SO", "8295"),
            (Rodzaj::Zwyczajna, Motorower) => ("WSK", "CP37"),
            (Rodzaj::Indywidualna, Motocykl) => ("C1", "HAKER"),
            (Rodzaj::Indywidualna, _) => ("C1", "HAKER"),
            (Rodzaj::Zabytkowa, Zmniejszona) => ("K", "25F"),
            (Rodzaj::Zabytkowa, _) => ("KR", "25F"),
            (Rodzaj::Elektryczna, Jedno | Dwu) => ("GA", "0614E"),
            (Rodzaj::Elektryczna, Zmniejszona) => ("G", "E12"),
            (Rodzaj::Elektryczna, Motocykl) => ("GA", "12E3"),
            (Rodzaj::Elektryczna, Motorower) => ("GA", "12E3"),
            (Rodzaj::Tymczasowa | Rodzaj::Sportowa, Zmniejszona) => ("K", "339"),
            (Rodzaj::Tymczasowa, _) => ("K6", "3398"),
            (Rodzaj::Badawcza, _) => ("W1", "123"),
            (Rodzaj::Sportowa, _) => ("A1", "1234"),
            (Rodzaj::Profesjonalna, _) => ("B01", "12P34"),
            (Rodzaj::Dyplomatyczna, _) => ("W", "001234"),
            (Rodzaj::Wojskowa, Motocykl) => ("UK", "0275"),
            (Rodzaj::Wojskowa, _) => ("UA", "02757"),
            (Rodzaj::Sluzby, _) => ("HPG", "A496"),
            (Rodzaj::Wzor1976, _) => ("KW", "U2208"),
        };
        let pas = match rodzaj {
            Rodzaj::Dyplomatyczna | Rodzaj::Wzor1976 => Pas::Brak,
            Rodzaj::Wojskowa => Pas::Flaga,
            _ => Pas::Euro,
        };
        Tablica {
            rodzaj,
            format,
            pas,
            miejsce: m.to_owned(),
            pojazd: p.to_owned(),
            nalepka: Nalepka::Miejsce,
            zaokraglone: true,
            tloczenie: false,
            zielone: false,
            gasienicowy: false,
            odmiana: Odmiana76::Zwyczajna,
            otwory: false,
        }
    }

    /// Tablica wzoru 1976 danej odmiany z przykładowym numerem z wzorów zarządzenia.
    pub fn domyslna_76(odmiana: Odmiana76, format: Format) -> Self {
        let mut t = Tablica::domyslna(Rodzaj::Wzor1976, format);
        t.odmiana = odmiana;
        let (m, p) = match odmiana {
            Odmiana76::Zwyczajna => ("KW", "U2208"),
            Odmiana76::Probna => ("GD", "2400"),
            Odmiana76::Cudzoziemska => ("WA", "1234"),
            Odmiana76::Dyplomatyczna => ("WA", "06420"),
        };
        t.miejsce = m.to_owned();
        t.pojazd = p.to_owned();
        if !t.formaty().contains(&format) {
            t.format = Format::Jedno;
        }
        t
    }

    /// Wymiary tablicy w milimetrach.
    pub fn wymiary(&self) -> (f32, f32) {
        self.wymiary_formatu(self.format)
    }

    pub fn wymiary_formatu(&self, f: Format) -> (f32, f32) {
        if self.rodzaj != Rodzaj::Wzor1976 {
            return f.wymiary();
        }
        match (f, self.odmiana) {
            (Format::Dwu, Odmiana76::Dyplomatyczna) => (330.0, 230.0),
            (Format::Dwu, _) => (290.0, 230.0),
            (Format::Motocykl, _) => (190.0, 150.0),
            _ => (520.0, 120.0),
        }
    }

    /// Formaty dostępne dla tej tablicy.
    pub fn formaty(&self) -> &'static [Format] {
        if self.rodzaj == Rodzaj::Wzor1976 && matches!(self.odmiana, Odmiana76::Probna | Odmiana76::Dyplomatyczna) {
            return &[Format::Jedno, Format::Dwu];
        }
        self.rodzaj.formaty()
    }

    pub fn kroj(&self) -> &'static Kroj {
        if self.rodzaj != Rodzaj::Wzor1976 {
            return Format::kroj(self.format);
        }
        if self.format == Format::Motocykl {
            &kd::KROJ_M76
        } else {
            &kd::KROJ_S76
        }
    }

    pub fn tytul_formatu(&self) -> &'static str {
        if self.rodzaj != Rodzaj::Wzor1976 {
            return self.format.tytul();
        }
        match self.format {
            Format::Dwu => "Dwurzędowa wz. 1976",
            Format::Motocykl => "Motocyklowa wz. 1976",
            _ => "Jednorzędowa wz. 1976",
        }
    }

    /// Szerokość pola zajmowanego przez znak (wz. 1976: własna szerokość znaku).
    pub fn szer_znaku(&self, c: char) -> f32 {
        let kroj = self.kroj();
        if self.rodzaj == Rodzaj::Wzor1976 {
            kroj.glify.iter().find(|g| g.znak == c).map_or(kroj.szer_lit, |g| g.szer)
        } else {
            szer_pola(kroj, c)
        }
    }

    /// Zakres długości wyróżnika miejsca.
    pub fn dl_miejsca(&self) -> (usize, usize) {
        if self.format == Format::Zmniejszona {
            return (1, 1);
        }
        match self.rodzaj {
            Rodzaj::Zwyczajna | Rodzaj::Zabytkowa | Rodzaj::Elektryczna => (2, 3),
            Rodzaj::Indywidualna | Rodzaj::Tymczasowa | Rodzaj::Badawcza | Rodzaj::Sportowa | Rodzaj::Wojskowa => (2, 2),
            Rodzaj::Profesjonalna | Rodzaj::Sluzby => (3, 3),
            Rodzaj::Dyplomatyczna => (1, 1),
            Rodzaj::Wzor1976 => (2, 2),
        }
    }

    /// Największa długość wyróżnika pojazdu.
    pub fn dl_pojazdu(&self) -> usize {
        if self.format == Format::Zmniejszona {
            return 3;
        }
        match self.rodzaj {
            Rodzaj::Dyplomatyczna => 6,
            Rodzaj::Wzor1976 if matches!(self.odmiana, Odmiana76::Probna | Odmiana76::Cudzoziemska) => 4,
            Rodzaj::Zabytkowa | Rodzaj::Badawcza => 3,
            Rodzaj::Tymczasowa | Rodzaj::Sportowa | Rodzaj::Sluzby => 4,
            Rodzaj::Wojskowa if self.gasienicowy || self.format == Format::Motocykl => 4,
            _ => 5,
        }
    }

    pub fn etykieta_miejsca(&self) -> &'static str {
        if self.format == Format::Zmniejszona {
            return "Województwo";
        }
        match self.rodzaj {
            Rodzaj::Zwyczajna | Rodzaj::Zabytkowa | Rodzaj::Elektryczna => "Wyróżnik powiatu",
            Rodzaj::Indywidualna | Rodzaj::Tymczasowa | Rodzaj::Badawcza | Rodzaj::Sportowa => "Województwo",
            Rodzaj::Profesjonalna => "Wyróżnik powiatu",
            Rodzaj::Dyplomatyczna => "Województwo",
            Rodzaj::Wojskowa => "Przeznaczenie",
            Rodzaj::Sluzby => "Wyróżnik służby",
            Rodzaj::Wzor1976 => "Województwo",
        }
    }

    pub fn lista_miejsc(&self) -> &'static [dane::Wyroznik] {
        if self.format == Format::Zmniejszona {
            return dane::lista_wojewodztw();
        }
        match self.rodzaj {
            Rodzaj::Zwyczajna | Rodzaj::Zabytkowa | Rodzaj::Elektryczna => dane::powiaty(),
            Rodzaj::Indywidualna | Rodzaj::Tymczasowa | Rodzaj::Badawcza | Rodzaj::Sportowa => dane::lista_woj_cyfra(),
            Rodzaj::Profesjonalna => dane::lista_profesjonalne(),
            Rodzaj::Dyplomatyczna => dane::lista_wojewodztw(),
            Rodzaj::Wojskowa => dane::lista_wojsko(),
            Rodzaj::Sluzby => dane::lista_sluzby(),
            Rodzaj::Wzor1976 => dane::lista_wojewodztw_76(),
        }
    }

    /// Opis wybranego wyróżnika miejsca (nazwa powiatu, województwa, służby) albo `None`, gdy nieznany.
    pub fn opis_miejsca(&self) -> Option<String> {
        let m = self.miejsce.as_str();
        let pierwsza = m.chars().next()?;
        if self.format == Format::Zmniejszona {
            return dane::wojewodztwo(pierwsza).filter(|_| m.len() == 1).map(|w| format!("województwo {w}"));
        }
        if self.rodzaj == Rodzaj::Wzor1976 {
            let woj = dane::znajdz(dane::lista_wojewodztw_76(), m)?;
            return Some(match self.odmiana {
                Odmiana76::Zwyczajna => woj.nazwa.clone(),
                Odmiana76::Probna => format!("znaki próbne, {}", woj.nazwa),
                Odmiana76::Cudzoziemska => format!("cudzoziemcy, {}", woj.nazwa),
                Odmiana76::Dyplomatyczna => {
                    if m == "WA" {
                        "misje dyplomatyczne".to_owned()
                    } else {
                        format!("{} (dyplomatyczne miały zawsze WA)", woj.nazwa)
                    }
                }
            });
        }
        match self.rodzaj {
            Rodzaj::Zwyczajna | Rodzaj::Zabytkowa | Rodzaj::Elektryczna => {
                dane::znajdz(dane::powiaty(), m).map(|w| format!("{}, woj. {}", w.nazwa, w.grupa))
            }
            Rodzaj::Indywidualna | Rodzaj::Tymczasowa | Rodzaj::Badawcza | Rodzaj::Sportowa => {
                let ok = m.len() == 2 && m.chars().nth(1).is_some_and(|c| c.is_ascii_digit());
                dane::wojewodztwo(pierwsza).filter(|_| ok).map(|w| format!("województwo {w}"))
            }
            Rodzaj::Profesjonalna => {
                let ok = m.len() == 3 && m.chars().skip(1).all(|c| c.is_ascii_digit());
                dane::wojewodztwo(pierwsza).filter(|_| ok).map(|w| format!("województwo {w}, powiat nr {}", &m[1..]))
            }
            Rodzaj::Dyplomatyczna => dane::wojewodztwo(pierwsza).filter(|_| m.len() == 1).map(|w| {
                if pierwsza == 'W' { "ewidencję prowadzi wojewoda mazowiecki".to_owned() } else { format!("województwo {w} (w praktyce używa się tylko W)") }
            }),
            Rodzaj::Wojskowa => {
                if let Some(w) = dane::znajdz(dane::lista_wojsko(), m) {
                    return Some(w.nazwa.clone());
                }
                let druga = m.chars().nth(1)?;
                (m.len() == 2 && pierwsza == 'U' && LITERY.contains(druga) && druga != 'O' && druga != 'U').then(|| "Siły Zbrojne RP".to_owned())
            }
            Rodzaj::Wzor1976 => None,
            Rodzaj::Sluzby => {
                if let Some(w) = dane::znajdz(dane::lista_sluzby(), m) {
                    return Some(format!("{} – {}", w.grupa, w.nazwa));
                }
                if m.len() != 3 || pierwsza != 'H' {
                    return None;
                }
                let sluzba = match m.chars().nth(1)? {
                    'A' => "Centralne Biuro Antykorupcyjne",
                    'B' => "Służba Ochrony Państwa",
                    'C' => "Służba Celno-Skarbowa",
                    'K' => "ABW / Agencja Wywiadu",
                    'M' => "SKW / SWW",
                    'P' => "Policja",
                    'W' => "Straż Graniczna",
                    'S' => "Kontrola Skarbowa (dawniej)",
                    _ => return None,
                };
                Some(sluzba.to_owned())
            }
        }
    }

    /// Wzorce wyróżnika pojazdu: # cyfra, % cyfra 1-9, @ litera z zasobu, * dowolna litera, pozostałe dosłownie.
    pub fn wzorce(&self) -> &'static [&'static str] {
        let n1 = self.miejsce.chars().count();
        if self.format == Format::Zmniejszona {
            return ZMN;
        }
        let moto = matches!(self.format, Format::Motocykl | Format::Motorower);
        match self.rodzaj {
            Rodzaj::Zwyczajna | Rodzaj::Elektryczna => match (moto, n1 >= 3) {
                (false, false) => ZW_2,
                (false, true) => ZW_3,
                (true, false) => MOTO_2,
                (true, true) => MOTO_3,
            },
            Rodzaj::Zabytkowa => {
                if n1 >= 3 {
                    ZAB_3
                } else {
                    ZAB_2
                }
            }
            Rodzaj::Indywidualna => INDYW,
            Rodzaj::Tymczasowa | Rodzaj::Sportowa => TYMCZ,
            Rodzaj::Badawcza => BAD,
            Rodzaj::Profesjonalna => PROF,
            Rodzaj::Dyplomatyczna => DYPL,
            Rodzaj::Wojskowa => {
                if self.gasienicowy || self.format == Format::Motocykl {
                    WOJ_MOT
                } else {
                    WOJ_SAM
                }
            }
            Rodzaj::Sluzby => SLUZ,
            Rodzaj::Wzor1976 => match self.odmiana {
                Odmiana76::Zwyczajna => W76_ZWYCZAJNA,
                Odmiana76::Probna | Odmiana76::Cudzoziemska => W76_CZTERY,
                Odmiana76::Dyplomatyczna => W76_DYPL,
            },
        }
    }

    /// Przykłady dozwolonych układów do podpowiedzi (np. "12345, 1234A, 123AC").
    pub fn przyklady(&self) -> String {
        let mut v: Vec<String> = Vec::new();
        for w in self.wzorce().iter().take(6) {
            let mut c = 0;
            let mut l = 0;
            let s: String = w
                .chars()
                .map(|z| match z {
                    '#' | '%' => {
                        c += 1;
                        char::from_digit(c % 10, 10).unwrap_or('1')
                    }
                    '@' | '*' => {
                        l += 1;
                        ['A', 'C', 'E', 'G', 'H'][(l - 1) % 5]
                    }
                    inny => inny,
                })
                .collect();
            v.push(s);
        }
        let mut s = v.join(", ");
        if self.wzorce().len() > 6 {
            s.push('…');
        }
        s
    }

    pub fn pojazd_zgodny(&self) -> bool {
        self.wzorce().iter().any(|w| pasuje(w, &self.pojazd))
    }

    pub fn miejsce_zgodne(&self) -> bool {
        self.opis_miejsca().is_some()
    }

    pub fn losuj(&mut self, los: &mut Los) {
        if self.rodzaj == Rodzaj::Indywidualna {
            let mut s = SLOWA[los.z(SLOWA.len())].to_owned();
            if los.z(4) == 0 && s.len() <= 3 {
                s.push(char::from_digit(1 + los.z(9) as u32, 10).unwrap_or('7'));
            }
            self.pojazd = s;
            return;
        }
        let wzorce = self.wzorce();
        let kod_panstwa: String = self.pojazd.chars().take(3).collect();
        for _ in 0..50 {
            let w = wzorce[los.z(wzorce.len())];
            let s: String = w
                .chars()
                .map(|z| match z {
                    '#' => los.znak("0123456789"),
                    '%' => los.znak("123456789"),
                    '@' => los.znak(LITERY_POJAZDU),
                    '*' => los.znak(LITERY),
                    inny => inny,
                })
                .collect();
            if pasuje(w, &s) {
                self.pojazd = s;
                break;
            }
        }
        if self.rodzaj == Rodzaj::Dyplomatyczna && kod_panstwa.len() == 3 && dane::znajdz(dane::lista_dyplomacja(), &kod_panstwa).is_some() {
            self.pojazd.replace_range(0..3, &kod_panstwa);
        }
    }

    pub fn losuj_miejsce(&mut self, los: &mut Los) {
        let lista = self.lista_miejsc();
        if !lista.is_empty() {
            self.miejsce = lista[los.z(lista.len())].kod.clone();
        }
        if !self.pojazd_zgodny() {
            self.losuj(los);
        }
    }

    /// Numer rejestracyjny do wyświetlenia, np. "SB 101AU".
    pub fn numer(&self) -> String {
        let (g1, g2) = self.grupy();
        let a: String = g1.iter().collect();
        let b: String = g2.iter().collect();
        if self.rodzaj == Rodzaj::Badawcza && b.ends_with('B') && b.len() > 1 {
            return format!("{a} {} B", &b[..b.len() - 1]);
        }
        format!("{a} {b}").trim().to_owned()
    }

    /// Dwie grupy znaków tablicy (tylko znaki mające wzór w kroju).
    pub fn grupy(&self) -> (Vec<char>, Vec<char>) {
        let czysc = |s: &str| -> Vec<char> { s.chars().map(|c| c.to_ascii_uppercase()).filter(|c| c.is_ascii_digit() || LITERY.contains(*c)).collect() };
        let g1 = czysc(&self.miejsce);
        let mut g2 = czysc(&self.pojazd);
        if self.rodzaj == Rodzaj::Wzor1976 {
            let mut g1 = g1;
            if let Some(litera) = self.odmiana.przedrostek() {
                g1.insert(0, litera);
            } else if self.odmiana == Odmiana76::Zwyczajna && g2.first().is_some_and(|c| !c.is_ascii_digit()) {
                // litera serii stoi w jednej grupie z wyróżnikiem województwa: "KWU 2208"
                g1.push(g2.remove(0));
            }
            return (g1, g2);
        }
        if self.rodzaj == Rodzaj::Badawcza {
            g2.push('B');
        }
        if self.rodzaj == Rodzaj::Wojskowa && self.gasienicowy {
            g2.truncate(4);
            g2.push('T');
        }
        (g1, g2)
    }

    pub fn barwy(&self) -> ([u8; 4], [u8; 4]) {
        if self.rodzaj == Rodzaj::Wzor1976 {
            return self.odmiana.barwy();
        }
        let (tlo, znaki) = self.rodzaj.barwy();
        if self.zielone && self.rodzaj == Rodzaj::Indywidualna {
            (ZIELONE_TLO, znaki)
        } else {
            (tlo, znaki)
        }
    }

    pub fn ma_nalepke_legalizacyjna(&self) -> bool {
        !self.rodzaj.tymczasowa() && self.rodzaj != Rodzaj::Wzor1976
    }
}

// --------------------------------------------------------------------------- układ znaków

struct Pole {
    znak: char,
    x: f32,
    y: f32,
    /// ściśnięcie w poziomie (1 = wymiary nominalne)
    sk: f32,
}

struct Symbol {
    motocykl: bool,
    x: f32,
    y: f32,
    skala: f32,
    laser: bool,
}

#[derive(Default)]
struct Uklad {
    pola: Vec<Pole>,
    /// lewy górny róg oznaczenia miejsca na nalepkę legalizacyjną (18 x 30)
    nalepka: Option<(f32, f32)>,
    /// środek i średnica nalepki ważności tablicy tymczasowej
    kolo: Option<(f32, f32, f32)>,
    symbol: Option<Symbol>,
}

enum Tryb {
    Od(f32),
    Srodek,
    Do(f32),
}

fn szer_pola(kroj: &Kroj, c: char) -> f32 {
    if c.is_ascii_digit() {
        kroj.szer_cyf
    } else {
        kroj.szer_lit
    }
}

fn liter(z: &[char]) -> usize {
    z.iter().filter(|c| !c.is_ascii_digit()).count()
}

/// Układa znaki w rzędzie; `odst(i)` to odstęp przed znakiem o indeksie i. Zwraca (początek, koniec).
#[allow(clippy::too_many_arguments)]
fn uloz(u: &mut Uklad, kroj: &Kroj, znaki: &[char], y: f32, odst: &dyn Fn(usize) -> f32, tryb: Tryb, x_min: f32, x_max: f32) -> (f32, f32) {
    if znaki.is_empty() {
        let x = match tryb {
            Tryb::Od(x) => x,
            Tryb::Srodek => (x_min + x_max) / 2.0,
            Tryb::Do(x) => x,
        };
        return (x, x);
    }
    let pola: f32 = znaki.iter().map(|&c| szer_pola(kroj, c)).sum();
    let odstepy: f32 = (1..znaki.len()).map(odst).sum();
    let dost = x_max - x_min;
    let (mut ko, mut ks) = (1.0f32, 1.0f32);
    if pola + odstepy > dost {
        let min_odst = odstepy * 0.3;
        if dost - pola >= min_odst {
            ko = (dost - pola) / odstepy.max(0.001);
        } else {
            ko = 0.3;
            ks = ((dost - min_odst) / pola).max(0.2);
        }
    }
    let total = pola * ks + odstepy * ko;
    let mut x = match tryb {
        Tryb::Od(x0) => x0.min(x_max - total).max(x_min),
        Tryb::Srodek => x_min + (dost - total) / 2.0,
        Tryb::Do(xe) => (xe - total).min(x_max - total).max(x_min),
    };
    let start = x;
    for (i, &c) in znaki.iter().enumerate() {
        if i > 0 {
            x += odst(i) * ko;
        }
        u.pola.push(Pole { znak: c, x, y, sk: ks });
        x += szer_pola(kroj, c) * ks;
    }
    (start, x)
}

const NAL_W: f32 = 18.0;
const NAL_H: f32 = 30.0;

impl Tablica {
    fn uklad(&self) -> Uklad {
        if self.rodzaj == Rodzaj::Wzor1976 {
            return self.uklad_1976();
        }
        let (g1, g2) = self.grupy();
        let kroj = self.kroj();
        let mut u = Uklad::default();
        let n1 = g1.len();
        let n2 = g2.len();
        let nl = liter(&g2);
        let razem: Vec<char> = g1.iter().chain(g2.iter()).copied().collect();
        let r = self.rodzaj;
        let (w, _h) = self.wymiary();
        let bez_pasa = self.pas == Pas::Brak;

        match self.format {
            // ------------------------------------------------------------ 520 x 114
            Format::Jedno => {
                let y = 17.0;
                let x_min = if bez_pasa { 14.0 } else { 53.0 };
                let x_max = w - 13.0;
                match r {
                    Rodzaj::Indywidualna => {
                        let (a, mut b, c) = match n2 {
                            0..=3 => (90.0, 20.0, 85.0),
                            4 => (75.0, 16.0, 55.0),
                            _ => (65.0, 13.0, 44.0),
                        };
                        if n2 == 5 && g2[3].is_ascii_digit() && g2[4].is_ascii_digit() {
                            b = 14.0;
                        }
                        let odst = move |i: usize| if i == n1 { c } else { b };
                        uloz(&mut u, kroj, &razem, y, &odst, Tryb::Od(a), x_min, x_max);
                        self.nalepka_w_przerwie(&mut u, n1, 42.0);
                    }
                    Rodzaj::Zabytkowa => {
                        let odst = move |i: usize| if i == n1 { 40.0 } else { 12.0 };
                        let (_, kon) = uloz(&mut u, kroj, &razem, y, &odst, Tryb::Od(66.0), x_min, 373.0);
                        u.symbol = Some(Symbol { motocykl: false, x: kon + 24.0, y: 32.5, skala: 1.0, laser: false });
                        self.nalepka_w_przerwie(&mut u, n1, 42.0);
                    }
                    Rodzaj::Tymczasowa | Rodzaj::Sportowa | Rodzaj::Badawcza => {
                        let bad = r == Rodzaj::Badawcza;
                        let ost = razem.len().saturating_sub(1);
                        let odst = move |i: usize| {
                            if i == n1 {
                                100.0
                            } else if i < n1 {
                                16.0
                            } else if bad && i == ost {
                                30.0
                            } else if bad {
                                10.0
                            } else {
                                13.0
                            }
                        };
                        uloz(&mut u, kroj, &razem, y, &odst, Tryb::Od(67.0), x_min, x_max);
                        if n1 > 0 && n1 < u.pola.len() {
                            let p = &u.pola[n1 - 1];
                            let koniec = p.x + szer_pola(kroj, p.znak) * p.sk;
                            let srodek = (koniec + u.pola[n1].x) / 2.0;
                            u.kolo = Some((srodek, 57.0, (u.pola[n1].x - koniec - 12.0).clamp(20.0, 44.0)));
                        }
                    }
                    Rodzaj::Dyplomatyczna => {
                        let odst = move |i: usize| if i == n1 { 50.0 } else { 20.0 };
                        uloz(&mut u, kroj, &razem, y, &odst, Tryb::Od(32.0), x_min, x_max);
                        self.nalepka_w_przerwie(&mut u, n1, 42.0);
                    }
                    _ => {
                        let (a, b, c, d) = match (n1, n2) {
                            (0..=2, 0..=5) => (68.0, 14.0, 42.0, 14.0 - nl.min(2) as f32),
                            (3, 0..=4) if nl <= 1 => (68.0, 12.0, 42.0, 13.0),
                            (3, 0..=4) => (68.0, 12.0, 40.0, 12.0),
                            _ => (55.0, 8.0, 35.0, 10.0 - nl.min(2) as f32),
                        };
                        let odst = move |i: usize| if i < n1 { b } else if i == n1 { c } else { d };
                        uloz(&mut u, kroj, &razem, y, &odst, Tryb::Od(a), x_min, x_max);
                        self.nalepka_w_przerwie(&mut u, n1, 42.0);
                    }
                }
            }
            // ------------------------------------------------------------ 305 x 114
            Format::Zmniejszona => {
                let y = 17.0;
                let x_max = w - 13.0;
                let odst = move |i: usize| if i == n1 { 35.0 } else { 7.0 };
                uloz(&mut u, kroj, &razem, y, &odst, Tryb::Od(54.0), 53.0, x_max);
                if n1 > 0 && n1 < u.pola.len() {
                    let p = &u.pola[n1 - 1];
                    let koniec = p.x + szer_pola(kroj, p.znak) * p.sk;
                    let pocz = u.pola[n1].x;
                    let srodek = (koniec + pocz) / 2.0;
                    if r == Rodzaj::Zabytkowa {
                        // symbol nanoszony laserowo: szerokość 25 mm, linia kół 19 mm od dolnej krawędzi
                        let sk = 25.0 / kd::SYMBOL_SAMOCHOD_WYM.0;
                        u.symbol = Some(Symbol { motocykl: false, x: srodek - 12.5, y: 114.0 - 19.0 - kd::SYMBOL_SAMOCHOD_WYM.1 * sk, skala: sk, laser: true });
                    } else if r.tymczasowa() {
                        u.kolo = Some((srodek, 57.0, (pocz - koniec - 4.0).clamp(16.0, 44.0)));
                    } else if pocz - koniec >= NAL_W + 4.0 {
                        u.nalepka = Some((srodek - NAL_W / 2.0, 42.0));
                    }
                }
            }
            // ------------------------------------------------------------ 305 x 214
            Format::Dwu => {
                let (yg, yd) = (17.0, 117.0);
                let (x_min, x_max) = (14.0, w - 14.0);
                let xg_min = if bez_pasa { 14.0 } else { 53.0 };
                match r {
                    Rodzaj::Indywidualna => {
                        let (_, kon) = uloz(&mut u, kroj, &g1, yg, &|_| 18.0, Tryb::Od(98.0), xg_min, x_max);
                        let b = match n2 {
                            0..=3 => 26.0,
                            4 => 22.0,
                            _ => 8.0,
                        };
                        uloz(&mut u, kroj, &g2, yd, &move |_| b, Tryb::Srodek, x_min, x_max);
                        u.nalepka = Some(((kon + (w - 7.0)) / 2.0 - NAL_W / 2.0, 42.0));
                    }
                    Rodzaj::Zabytkowa => {
                        let kon = self.gorny_rzad_zwyczajny(&mut u, kroj, &g1, yg, 96.0, 20.0, 70.0, 12.0, xg_min, x_max);
                        let (a, b, do_symbolu) = if n1 <= 2 {
                            (19.0, 12.0, if nl >= 1 { 17.0 } else { 20.0 })
                        } else {
                            (38.0, 20.0, if nl >= 1 { 26.0 } else { 30.0 })
                        };
                        let (_, k2) = uloz(&mut u, kroj, &g2, yd, &move |_| b, Tryb::Od(a), x_min, 181.0);
                        u.symbol = Some(Symbol { motocykl: false, x: k2 + do_symbolu, y: 214.0 - 32.0 - kd::SYMBOL_SAMOCHOD_WYM.1, skala: 1.0, laser: false });
                        u.nalepka = Some(((kon + (w - 7.0)) / 2.0 - NAL_W / 2.0, 42.0));
                    }
                    Rodzaj::Tymczasowa | Rodzaj::Badawcza | Rodzaj::Sportowa => {
                        let (_, kon) = uloz(&mut u, kroj, &g1, yg, &|_| 18.0, Tryb::Od(75.0), xg_min, x_max);
                        let b = if nl == 0 { 20.0 } else { 19.0 };
                        uloz(&mut u, kroj, &g2, yd, &move |_| b, Tryb::Od(36.0), x_min, x_max);
                        u.kolo = Some(((kon + 58.0).min(w - 7.0 - 26.0), 57.0, 44.0));
                    }
                    Rodzaj::Dyplomatyczna => {
                        let ile = n2.min(2);
                        let gora: Vec<char> = g1.iter().chain(g2[..ile].iter()).copied().collect();
                        let odst = move |i: usize| if i == n1 { 55.0 } else { 20.0 };
                        uloz(&mut u, kroj, &gora, yg, &odst, Tryb::Od(48.0), x_min, x_max);
                        self.nalepka_w_przerwie(&mut u, n1, 42.0);
                        uloz(&mut u, kroj, &g2[ile..], yd, &|_| 20.0, Tryb::Od(36.0), x_min, x_max);
                    }
                    _ => {
                        let kon = self.gorny_rzad_zwyczajny(&mut u, kroj, &g1, yg, 96.0, 20.0, 70.0, 12.0, xg_min, x_max);
                        let uklad_1c2l2c = n2 == 5 && g2[0].is_ascii_digit() && !g2[1].is_ascii_digit() && !g2[2].is_ascii_digit() && g2[3].is_ascii_digit();
                        match n2 {
                            5 => {
                                let (c, d) = if uklad_1c2l2c { (17.0, 12.0) } else { (19.0, 13.0 - nl.min(2) as f32) };
                                uloz(&mut u, kroj, &g2, yd, &move |_| d, Tryb::Od(c), x_min, x_max);
                            }
                            4 => {
                                let c = if nl <= 1 { 34.0 } else { 32.0 };
                                uloz(&mut u, kroj, &g2, yd, &|_| 20.0, Tryb::Od(c), x_min, x_max);
                            }
                            _ => {
                                uloz(&mut u, kroj, &g2, yd, &|_| 13.0, Tryb::Srodek, x_min, x_max);
                            }
                        }
                        u.nalepka = Some(((kon + (w - 7.0)) / 2.0 - NAL_W / 2.0, 42.0));
                    }
                }
            }
            // ------------------------------------------------------------ 190 x 150
            Format::Motocykl => {
                let (yg, yd) = (20.0, 85.0);
                let (x_min, x_max) = (12.0, w - 10.0);
                let xg_min = if bez_pasa { 12.0 } else { 46.0 };
                match r {
                    Rodzaj::Indywidualna => {
                        let (_, kon) = uloz(&mut u, kroj, &g1, yg, &|_| 18.0, Tryb::Od(67.0), xg_min, x_max);
                        let (a, b) = match n2 {
                            0..=3 => (32.0, 20.0),
                            4 => (23.0, 10.0),
                            _ => (13.0, 6.0),
                        };
                        uloz(&mut u, kroj, &g2, yd, &move |_| b, Tryb::Od(a), x_min, x_max);
                        u.nalepka = Some(((kon + (w - 7.0)) / 2.0 - NAL_W / 2.0, 35.0));
                    }
                    Rodzaj::Zabytkowa => {
                        let kon = self.gorny_rzad_zwyczajny(&mut u, kroj, &g1, yg, 63.0, 14.0, 50.0, 8.0, xg_min, x_max);
                        let (a, b, do_symbolu) = if n1 <= 2 { (14.0, 6.0, 7.0) } else { (22.0, 15.0, 15.0) };
                        let (_, k2) = uloz(&mut u, kroj, &g2, yd, &move |_| b, Tryb::Od(a), x_min, 110.0);
                        u.symbol = Some(Symbol { motocykl: true, x: k2 + do_symbolu, y: 150.0 - 20.0 - kd::SYMBOL_MOTOCYKL_WYM.1, skala: 1.0, laser: false });
                        u.nalepka = Some(((kon + (w - 7.0)) / 2.0 - NAL_W / 2.0, 35.0));
                    }
                    Rodzaj::Tymczasowa | Rodzaj::Badawcza | Rodzaj::Sportowa => {
                        let (_, kon) = uloz(&mut u, kroj, &g1, yg, &|_| 12.0, Tryb::Od(55.0), xg_min, x_max);
                        uloz(&mut u, kroj, &g2, yd, &|_| 14.0, Tryb::Od(18.0), x_min, x_max);
                        u.kolo = Some((kon + 30.0, 42.5, 44.0));
                    }
                    Rodzaj::Dyplomatyczna => {
                        let ile = n2.min(2);
                        let gora: Vec<char> = g1.iter().chain(g2[..ile].iter()).copied().collect();
                        let odst = move |i: usize| if i == n1 { 42.0 } else { 14.0 };
                        uloz(&mut u, kroj, &gora, yg, &odst, Tryb::Od(24.0), x_min, x_max);
                        self.nalepka_w_przerwie(&mut u, n1, 35.0);
                        uloz(&mut u, kroj, &g2[ile..], yd, &|_| 14.0, Tryb::Od(18.0), x_min, x_max);
                    }
                    _ => {
                        let kon = self.gorny_rzad_zwyczajny(&mut u, kroj, &g1, yg, 63.0, 14.0, 50.0, 8.0, xg_min, x_max);
                        match n2 {
                            0..=4 => uloz(&mut u, kroj, &g2, yd, &|_| 14.0, Tryb::Od(18.0), x_min, x_max),
                            _ => uloz(&mut u, kroj, &g2, yd, &|_| 6.0, Tryb::Od(13.0), x_min, x_max),
                        };
                        u.nalepka = Some(((kon + (w - 7.0)) / 2.0 - NAL_W / 2.0, 35.0));
                    }
                }
            }
            // ------------------------------------------------------------ 140 x 114
            Format::Motorower => {
                let (yg, yd) = (17.5, 66.5);
                let (x_min, x_max) = (11.0, w - 10.0);
                let xg_min = if bez_pasa { 11.0 } else { 40.0 };
                match r {
                    Rodzaj::Zabytkowa => {
                        let sk = 30.0 / kd::SYMBOL_MOTOCYKL_WYM.0;
                        let ys = 114.0 - 17.5 - kd::SYMBOL_MOTOCYKL_WYM.1 * sk;
                        if n1 <= 2 {
                            uloz(&mut u, kroj, &g1, yg, &|_| 8.0, Tryb::Od(47.0), xg_min, 100.0);
                            uloz(&mut u, kroj, &g2, yd, &|_| 7.0, Tryb::Do(81.0), 13.0, 86.0);
                            u.nalepka = Some((105.0, 17.5));
                        } else {
                            uloz(&mut u, kroj, &g1, yg, &|_| 8.0, Tryb::Od(47.0), xg_min, x_max);
                            uloz(&mut u, kroj, &g2, yd, &|_| 7.0, Tryb::Do(83.0), 36.0, 88.0);
                            u.nalepka = Some((14.0, 66.5));
                        }
                        u.symbol = Some(Symbol { motocykl: true, x: 93.0, y: ys, skala: sk, laser: true });
                    }
                    Rodzaj::Tymczasowa | Rodzaj::Badawcza | Rodzaj::Sportowa => {
                        uloz(&mut u, kroj, &g1, yg, &|_| 8.0, Tryb::Od(46.0), xg_min, 92.0);
                        let (a, b) = if nl == 0 { (23.0, 10.0) } else { (22.0, 9.0) };
                        uloz(&mut u, kroj, &g2, yd, &move |_| b, Tryb::Od(a), x_min, x_max);
                        u.kolo = Some((113.0, 32.5, 37.0));
                    }
                    Rodzaj::Dyplomatyczna => {
                        let ile = n2.min(2);
                        let gora: Vec<char> = g1.iter().chain(g2[..ile].iter()).copied().collect();
                        let odst = move |i: usize| if i == n1 { 40.0 } else { 10.0 };
                        uloz(&mut u, kroj, &gora, yg, &odst, Tryb::Od(19.0), x_min, x_max);
                        self.nalepka_w_przerwie(&mut u, n1, 17.5);
                        uloz(&mut u, kroj, &g2[ile..], yd, &|_| 10.0, Tryb::Od(23.0), x_min, x_max);
                    }
                    _ => {
                        self.gorny_rzad_zwyczajny(&mut u, kroj, &g1, yg, 58.0, 12.0, 47.0, 8.0, xg_min, x_max);
                        let (kon, d) = match (n2, nl) {
                            (0..=4, 3..) => (126.0, 6.0),
                            (0..=4, _) => (125.0, 7.0),
                            _ => (126.0, 4.0),
                        };
                        // pięć znaków (profesjonalne) zajmuje cały rząd - bez miejsca na nalepkę
                        let lewy = if n2 >= 5 { 11.0 } else { 28.0 };
                        let (pocz, _) = uloz(&mut u, kroj, &g2, yd, &move |_| d, Tryb::Do(kon), lewy, x_max);
                        if pocz - 7.0 >= NAL_W + 2.0 {
                            u.nalepka = Some((7.0 + (pocz - 7.0 - NAL_W) / 2.0, 66.5));
                        }
                    }
                }
            }
        }
        if !self.ma_nalepke_legalizacyjna() {
            u.nalepka = None;
        }
        u
    }

    /// Górny rząd tablic dwurzędowych: wyróżnik dwu- lub trzyliterowy. Zwraca koniec rzędu.
    #[allow(clippy::too_many_arguments)]
    fn gorny_rzad_zwyczajny(&self, u: &mut Uklad, kroj: &Kroj, g1: &[char], y: f32, a2: f32, b2: f32, a3: f32, b3: f32, x_min: f32, x_max: f32) -> f32 {
        let (a, b) = if g1.len() <= 2 { (a2, b2) } else { (a3, b3) };
        uloz(u, kroj, g1, y, &move |_| b, Tryb::Od(a), x_min, x_max).1
    }

    /// Nalepka legalizacyjna symetrycznie w przerwie między grupami znaków (przed polem o indeksie n1).
    fn nalepka_w_przerwie(&self, u: &mut Uklad, n1: usize, y: f32) {
        if n1 == 0 || n1 >= u.pola.len() {
            return;
        }
        let kroj = self.kroj();
        let p = &u.pola[n1 - 1];
        let koniec = p.x + szer_pola(kroj, p.znak) * p.sk;
        let pocz = u.pola[n1].x;
        if pocz - koniec >= NAL_W + 4.0 {
            u.nalepka = Some(((koniec + pocz) / 2.0 - NAL_W / 2.0, y));
        }
    }
}

// --------------------------------------------------------------------------- rysowanie

fn klucz_kroju(k: &Kroj) -> usize {
    k as *const Kroj as usize
}

fn glif(kroj: &'static Kroj, znak: char, zaokr: bool) -> Option<(Sciezka, &'static Glif)> {
    static PAMIEC: OnceLock<Mutex<HashMap<(usize, char, bool), Sciezka>>> = OnceLock::new();
    let g = kroj.glify.iter().find(|g| g.znak == znak)?;
    let mut mapa = PAMIEC.get_or_init(|| Mutex::new(HashMap::new())).lock().ok()?;
    let s = mapa.entry((klucz_kroju(kroj), znak, zaokr)).or_insert_with(|| Arc::new(parsuj(if zaokr { g.dz } else { g.d }))).clone();
    Some((s, g))
}

fn stala_sciezka(d: &'static str) -> Sciezka {
    static PAMIEC: OnceLock<Mutex<HashMap<usize, Sciezka>>> = OnceLock::new();
    let mut mapa = PAMIEC.get_or_init(|| Mutex::new(HashMap::new())).lock().expect("pamięć ścieżek");
    mapa.entry(d.as_ptr() as usize).or_insert_with(|| Arc::new(parsuj(d))).clone()
}

fn rok_dwucyfrowy() -> u32 {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    ((1970 + s / 31_556_952) % 100) as u32
}

struct ParametryPasa {
    koniec: f32,
    dol: Option<f32>,
    pl: (f32, f32),
    kolo: (f32, f32, f32),
}

impl Tablica {
    fn parametry_pasa(&self) -> ParametryPasa {
        // rys. 8: a - średnica okręgu gwiazd, b - szerokość pola, c - wysokość pola, d, e, f, g
        match self.format {
            Format::Jedno | Format::Zmniejszona => ParametryPasa { koniec: 47.0, dol: None, pl: (13.5, 70.0), kolo: (27.0, 35.0, 30.0) },
            Format::Dwu => ParametryPasa { koniec: 47.0, dol: Some(107.0), pl: (13.5, 70.0), kolo: (27.0, 35.0, 30.0) },
            Format::Motocykl => ParametryPasa { koniec: 42.0, dol: Some(77.0), pl: (11.0, 49.0), kolo: (24.5, 28.0, 26.0) },
            Format::Motorower => ParametryPasa { koniec: 37.0, dol: Some(62.0), pl: (8.5, 37.0), kolo: (22.0, 22.0, 22.5) },
        }
    }

    /// Pełny rysunek tablicy w milimetrach.
    pub fn scena(&self) -> Scena {
        let (w, h) = self.wymiary();
        let mut s = Scena::nowa(w, h);
        let (tlo, barwa) = self.barwy();
        let u = self.uklad();
        let kroj = self.kroj();

        let stara = self.rodzaj == Rodzaj::Wzor1976;
        s.wypelnij(prostokat_zaokr(0.0, 0.0, w, h, if stara { 6.0 } else { 10.0 }), tlo);

        // --- pas z symbolem UE albo flagą i znakiem PL
        if self.pas != Pas::Brak {
            let p = self.parametry_pasa();
            let dol = p.dol.unwrap_or(h - 2.5);
            s.wypelnij(prostokat_zaokr(2.5, 2.5, 26.0, 30.0, 7.5), NIEBIESKI_UE);
            s.wypelnij(prostokat(12.0, 2.5, p.koniec - 12.0, dol - 2.5), NIEBIESKI_UE);
            if p.dol.is_none() {
                s.wypelnij(prostokat_zaokr(2.5, h - 32.5, 26.0, 30.0, 7.5), NIEBIESKI_UE);
                s.wypelnij(prostokat(2.5, 12.0, 12.0, h - 24.0), NIEBIESKI_UE);
            } else {
                s.wypelnij(prostokat(2.5, 12.0, 12.0, dol - 12.0), NIEBIESKI_UE);
            }
            let (kx, ky, kd_) = p.kolo;
            match self.pas {
                Pas::Euro => {
                    let gw = stala_sciezka(kd::GWIAZDA);
                    let rg = kd_ / 12.0; // średnica gwiazdy = a/6
                    for i in 0..12 {
                        let kat = (i as f32 * 30.0).to_radians();
                        let (x, y) = (kx + kd_ / 2.0 * kat.sin(), ky - kd_ / 2.0 * kat.cos());
                        s.wypelnij_m(gw.clone(), ZOLTY_UE, Mac::przesun_skaluj(x, y, rg, rg));
                    }
                }
                Pas::Flaga => {
                    let fw = kd_ * 0.9;
                    let fh = fw * 5.0 / 8.0;
                    s.wypelnij(prostokat(kx - fw / 2.0, ky - fh / 2.0, fw, fh / 2.0), BIALY);
                    s.wypelnij(prostokat(kx - fw / 2.0, ky, fw, fh / 2.0), CZERWONY_FLAGI);
                }
                Pas::Brak => {}
            }
            s.wypelnij_m(stala_sciezka(kd::ZNAK_PL), BIALY, Mac::przesun(p.pl.0, p.pl.1));
        }

        // --- ramka obrzeża: pokrycie barwne o szerokości 4 mm
        let (ramka, barwa_ramki) = if stara {
            // tablice wz. 1976 nie mają barwnej ramki - tylko wytłoczone obrzeże w kolorze tła
            let mut r = prostokat_zaokr(1.2, 1.2, w - 2.4, h - 2.4, 4.8);
            r.extend(prostokat_zaokr(4.2, 4.2, w - 8.4, h - 8.4, 2.2));
            let jasniej = |v: u8| v.saturating_add(16);
            (r, [jasniej(tlo[0]), jasniej(tlo[1]), jasniej(tlo[2]), 255])
        } else {
            let mut r = prostokat_zaokr(1.0, 1.0, w - 2.0, h - 2.0, 9.0);
            r.extend(prostokat_zaokr(5.0, 5.0, w - 10.0, h - 10.0, 5.0));
            (r, barwa)
        };
        let ramka: Sciezka = Arc::new(ramka);
        if self.tloczenie {
            self.cien(&mut s, &ramka, Mac::JEDN, tlo);
        }
        s.wypelnij_m(ramka, barwa_ramki, Mac::JEDN);

        // --- otwory montażowe (wzory nr 1-7 z 1976 r.: 9 x 7 mm, 10 mm od krawędzi)
        if stara && self.otwory {
            for (x, y) in self.otwory_76() {
                s.wypelnij(prostokat_zaokr(x - 4.5, y - 3.5, 9.0, 7.0, 3.5), [6, 6, 6, 255]);
                s.obrysuj(prostokat_zaokr(x - 4.5, y - 3.5, 9.0, 7.0, 3.5), [96, 96, 96, 255], 0.5, None);
            }
        }

        // --- miejsce na nalepkę legalizacyjną
        if let Some((x, y)) = u.nalepka {
            match self.nalepka {
                Nalepka::Brak => {}
                Nalepka::Miejsce => {
                    let kol = if tlo == NIEBIESKI { [235, 240, 250, 200] } else { [70, 70, 70, 170] };
                    s.obrysuj(prostokat_zaokr(x, y, NAL_W, NAL_H, 3.0), kol, 0.3, None);
                }
                Nalepka::Jest => {
                    let otok = if tlo == ZIELONE_TLO { [200, 30, 40, 255] } else { [120, 128, 140, 255] };
                    s.wypelnij(prostokat_zaokr(x, y, NAL_W, NAL_H, 3.0), [206, 211, 218, 255]);
                    s.wypelnij(prostokat_zaokr(x + 1.6, y + 1.6, NAL_W - 3.2, NAL_H - 3.2, 1.8), [236, 239, 243, 255]);
                    s.wypelnij(vec![Seg::M(x + 3.0, y + 13.0), Seg::L(x + 12.0, y + 2.4), Seg::L(x + 15.0, y + 2.4), Seg::L(x + 3.0, y + 16.6), Seg::Z], [255, 255, 255, 170]);
                    s.wypelnij(prostokat_zaokr(x + 3.4, y + 19.5, NAL_W - 6.8, 1.3, 0.5), [95, 102, 112, 255]);
                    s.wypelnij(prostokat_zaokr(x + 3.4, y + 22.6, NAL_W - 6.8, 1.3, 0.5), [95, 102, 112, 255]);
                    s.wypelnij(prostokat_zaokr(x + 5.0, y + 25.7, NAL_W - 10.0, 1.1, 0.5), [140, 147, 157, 255]);
                    s.obrysuj(prostokat_zaokr(x, y, NAL_W, NAL_H, 3.0), otok, if tlo == ZIELONE_TLO { 1.0 } else { 0.4 }, None);
                }
            }
        }

        // --- nalepka ważności tablicy tymczasowej
        if let Some((cx, cy, d)) = u.kolo {
            match self.nalepka {
                Nalepka::Brak => {}
                Nalepka::Miejsce => s.obrysuj(okrag(cx, cy, d / 2.0), [70, 70, 70, 170], 0.3, Some((2.2, 1.6))),
                Nalepka::Jest => {
                    let cz = CZERWONY;
                    s.wypelnij(okrag(cx, cy, d / 2.0), [255, 255, 255, 235]);
                    s.obrysuj(okrag(cx, cy, d / 2.0 - 0.5), cz, 1.0, None);
                    s.obrysuj(okrag(cx, cy, d * 0.27), cz, 0.6, None);
                    for i in 0..12 {
                        let kat = (i as f32 * 30.0 + 15.0).to_radians();
                        let (sn, cs) = kat.sin_cos();
                        s.obrysuj(odcinek(cx + d * 0.27 * sn, cy - d * 0.27 * cs, cx + (d / 2.0 - 0.5) * sn, cy - (d / 2.0 - 0.5) * cs), cz, 0.5, None);
                    }
                    // rok ważności - cyfry wzoru samochodowego w pomniejszeniu
                    let rok = rok_dwucyfrowy();
                    let cyfry = [char::from_digit(rok / 10, 10).unwrap_or('2'), char::from_digit(rok % 10, 10).unwrap_or('6')];
                    let wys = d * 0.24;
                    let sk = wys / kd::KROJ_SAM.wys;
                    let szer = kd::KROJ_SAM.szer_cyf * sk;
                    let odst = szer * 0.22;
                    let mut x = cx - (2.0 * szer + odst) / 2.0;
                    for c in cyfry {
                        if let Some((sc, g)) = glif(&kd::KROJ_SAM, c, false) {
                            s.wypelnij_m(sc, cz, Mac::przesun_skaluj(x + g.przes * sk, cy - wys / 2.0, sk, sk));
                        }
                        x += szer + odst;
                    }
                }
            }
        }

        // --- symbol pojazdu zabytkowego
        if let Some(sym) = &u.symbol {
            let d = if sym.motocykl { kd::SYMBOL_MOTOCYKL } else { kd::SYMBOL_SAMOCHOD };
            let sc = stala_sciezka(d);
            let m = Mac::przesun_skaluj(sym.x, sym.y, sym.skala, sym.skala);
            if sym.laser {
                s.wypelnij_m(sc, [60, 50, 20, 150], m);
            } else {
                if self.tloczenie {
                    self.cien(&mut s, &sc, m, tlo);
                }
                s.wypelnij_m(sc, barwa, m);
            }
        }

        // --- znaki
        for p in &u.pola {
            let Some((sc, g)) = glif(kroj, p.znak, self.zaokraglone) else { continue };
            let m = Mac::przesun_skaluj(p.x + g.przes * p.sk, p.y, p.sk, 1.0);
            if self.tloczenie {
                self.cien(&mut s, &sc, m, tlo);
            }
            s.wypelnij_m(sc, barwa, m);
        }
        s
    }

    /// Cień i odblask wytłoczenia pod kształtem.
    fn cien(&self, s: &mut Scena, sc: &Sciezka, m: Mac, tlo: [u8; 4]) {
        let mut a = m;
        a.0[4] += 0.7;
        a.0[5] += 0.8;
        let jasne_tlo = tlo[0] as u32 + tlo[1] as u32 + tlo[2] as u32 > 380;
        s.wypelnij_m(sc.clone(), [0, 0, 0, if jasne_tlo { 46 } else { 90 }], a);
        let mut b = m;
        b.0[4] -= 0.45;
        b.0[5] -= 0.5;
        s.wypelnij_m(sc.clone(), [255, 255, 255, if jasne_tlo { 150 } else { 40 }], b);
    }

    /// Układ znaków na tablicach wzoru 1976, zmierzony z wzorów nr 1-7 zarządzenia z 15.03.1976.
    /// Znaki stoją w stałych polach (np. litery od 20 do 220 mm, cyfry od 273 do 500 mm na tablicy
    /// jednorzędowej); odstęp maleje, gdy w grupie jest szersza litera M lub W.
    fn uklad_1976(&self) -> Uklad {
        let (g1, g2) = self.grupy();
        let mut u = Uklad::default();
        let szer = |c: char| self.szer_znaku(c);
        // (znaki, początek, dostępna szerokość, największy odstęp, y)
        let mut rzad = |znaki: &[char], x0: f32, zakres: f32, odst_max: f32, y: f32| {
            let n = znaki.len();
            if n == 0 {
                return;
            }
            let suma: f32 = znaki.iter().map(|&c| szer(c)).sum();
            let mut odst = if n > 1 { ((zakres - suma) / (n - 1) as f32).min(odst_max) } else { 0.0 };
            let mut sk = 1.0;
            if n > 1 && odst < 5.0 {
                odst = 5.0;
                let dost = zakres - odst * (n - 1) as f32;
                if suma > dost {
                    sk = dost / suma;
                }
            } else if n == 1 && suma > zakres {
                sk = zakres / suma;
            }
            let mut x = x0;
            for &c in znaki {
                u.pola.push(Pole { znak: c, x, y, sk });
                x += szer(c) * sk + odst;
            }
        };
        let dypl = self.odmiana == Odmiana76::Dyplomatyczna;
        let ile = g2.len().min(2);
        match self.format {
            Format::Dwu if dypl => {
                // wzór nr 4 (330 x 230): "GD 06" / "420"
                rzad(&g1, 24.0, 129.0, 21.0, 20.0);
                rzad(&g2[..ile], 198.0, 108.0, 22.0, 20.0);
                rzad(&g2[ile..], 54.0, 222.0, 23.5, 130.0);
            }
            Format::Dwu => {
                // wzory nr 2 i 7 (290 x 230)
                rzad(&g1, 26.0, 238.0, 22.5, 20.0);
                rzad(&g2, 26.0, 238.0, 22.0, 130.0);
            }
            Format::Motocykl => {
                // wzór nr 5 (190 x 150)
                rzad(&g1, 15.0, 160.0, 16.5, 20.0);
                rzad(&g2, 15.0, 160.0, 16.0, 85.0);
            }
            _ if dypl => {
                // wzór nr 3: "GD 06 420" - kod państwa oddzielony od numeru
                rzad(&g1, 20.0, 126.0, 18.0, 20.0);
                rzad(&g2[..ile], 199.0, 104.0, 18.0, 20.0);
                rzad(&g2[ile..], 335.0, 165.0, 18.0, 20.0);
            }
            _ => {
                // wzory nr 1 i 6 (520 x 120)
                rzad(&g1, 20.0, 200.0, 19.0, 20.0);
                rzad(&g2, 273.0, 227.0, 19.0, 20.0);
            }
        }
        u
    }

    /// Środki otworów montażowych wg wzorów z 1976 r.
    fn otwory_76(&self) -> Vec<(f32, f32)> {
        let (w, h) = self.wymiary();
        match (self.format, self.odmiana) {
            (Format::Motocykl, _) => vec![(95.0, 10.0), (95.0, h - 10.0)],
            (Format::Dwu, Odmiana76::Dyplomatyczna) => vec![(31.0, 10.0), (w - 31.0, 10.0), (31.0, h - 10.0), (w - 31.0, h - 10.0)],
            (Format::Dwu, _) => vec![(11.0, 10.0), (w - 11.0, 10.0), (11.0, h - 10.0), (w - 11.0, h - 10.0)],
            _ => vec![(126.0, 10.0), (w - 126.0, 10.0), (126.0, h - 10.0), (w - 126.0, h - 10.0)],
        }
    }

    /// Prawa krawędź ostatniego znaku każdego rzędu (do testów układu).
    #[cfg(test)]
    fn konce(&self) -> Vec<f32> {
        let u = self.uklad();
        let mut v: Vec<(f32, f32)> = Vec::new();
        for p in &u.pola {
            let k = p.x + self.szer_znaku(p.znak) * p.sk;
            match v.iter_mut().find(|(y, _)| (*y - p.y).abs() < 0.1) {
                Some(e) => e.1 = e.1.max(k),
                None => v.push((p.y, k)),
            }
        }
        v.into_iter().map(|(_, k)| k).collect()
    }
}

#[cfg(test)]
mod testy {
    use super::*;

    fn t(r: Rodzaj, f: Format, m: &str, p: &str) -> Tablica {
        let mut t = Tablica::domyslna(r, f);
        t.miejsce = m.to_owned();
        t.pojazd = p.to_owned();
        t
    }

    #[test]
    fn zwyczajna_jednorzedowa_wg_rysunku_9() {
        // 2L+3C,2L: a=68 b=14 c=42 d=12 -> 68+47+14+47+42+3*43+2*47+4*12 = 489
        assert!((t(Rodzaj::Zwyczajna, Format::Jedno, "SB", "101AU").konce()[0] - 489.0).abs() < 0.01);
        // 3L+5C: a=55 b=8 c=35 d=10 -> 55+141+16+35+215+40 = 502
        assert!((t(Rodzaj::Zwyczajna, Format::Jedno, "WGM", "12345").konce()[0] - 502.0).abs() < 0.01);
        // 3L+1L,3C: 68+141+24+42+47+129+39 = 490
        assert!((t(Rodzaj::Zwyczajna, Format::Jedno, "WSK", "C123").konce()[0] - 490.0).abs() < 0.01);
    }

    #[test]
    fn dwurzedowa_wg_rysunku_11() {
        let k = t(Rodzaj::Zwyczajna, Format::Dwu, "SB", "12345").konce();
        assert!((k[0] - (96.0 + 47.0 + 20.0 + 47.0)).abs() < 0.01);
        assert!((k[1] - 286.0).abs() < 0.01);
    }

    #[test]
    fn motorowerowa_konczy_sie_na_125() {
        assert!((t(Rodzaj::Zwyczajna, Format::Motorower, "SO", "1234").konce()[1] - 125.0).abs() < 0.01);
        assert!((t(Rodzaj::Zwyczajna, Format::Motorower, "WSK", "CP37").konce()[1] - 125.0).abs() < 0.01);
    }

    #[test]
    fn zasoby() {
        assert!(t(Rodzaj::Zwyczajna, Format::Jedno, "SB", "101AU").pojazd_zgodny());
        assert!(!t(Rodzaj::Zwyczajna, Format::Jedno, "SB", "101BD").pojazd_zgodny());
        assert!(!t(Rodzaj::Zwyczajna, Format::Jedno, "SB", "00000").pojazd_zgodny());
        assert!(t(Rodzaj::Profesjonalna, Format::Jedno, "B01", "12P34").pojazd_zgodny());
        assert!(t(Rodzaj::Indywidualna, Format::Jedno, "C1", "HAKER").pojazd_zgodny());
        assert!(t(Rodzaj::Sluzby, Format::Jedno, "HPG", "A496").pojazd_zgodny());
        assert!(t(Rodzaj::Zwyczajna, Format::Jedno, "SB", "101AU").miejsce_zgodne());
        assert!(!t(Rodzaj::Zwyczajna, Format::Jedno, "QQ", "101AU").miejsce_zgodne());
    }

    #[test]
    fn wzor_1976_wg_wzorow_zarzadzenia() {
        // wzór nr 1: litery w polu 20-220 mm, cyfry w polu 273-500 mm
        let tab = Tablica::domyslna_76(Odmiana76::Zwyczajna, Format::Jedno);
        assert_eq!(tab.numer(), "KWU 2208");
        assert_eq!(tab.wymiary(), (520.0, 120.0));
        let u = tab.uklad();
        assert!((u.pola[0].x - 20.0).abs() < 0.01 && (u.pola[3].x - 273.0).abs() < 0.01);
        assert!((tab.konce()[0] - 500.0).abs() < 0.01);
        // litera W ma 60 mm - odstępy maleją, pole liter kończy się nadal na 220 mm
        assert!((u.pola[2].x + tab.szer_znaku('U') - 220.0).abs() < 0.6);
        // znaki próbne i cudzoziemskie mają stałą pierwszą literę
        assert_eq!(Tablica::domyslna_76(Odmiana76::Probna, Format::Jedno).numer(), "XGD 2400");
        assert_eq!(Tablica::domyslna_76(Odmiana76::Cudzoziemska, Format::Dwu).numer(), "IWA 1234");
        // dyplomatyczna dwurzędowa jest szersza: 330 x 230
        let d = Tablica::domyslna_76(Odmiana76::Dyplomatyczna, Format::Dwu);
        assert_eq!(d.wymiary(), (330.0, 230.0));
        assert_eq!(d.uklad().pola.iter().filter(|p| p.y < 100.0).count(), 4);
        // tablica państwowa: trzy cyfry i litera
        let mut p = Tablica::domyslna_76(Odmiana76::Zwyczajna, Format::Jedno);
        p.pojazd = "A234C".to_owned();
        assert!(p.pojazd_zgodny());
        assert_eq!(p.numer(), "KWA 234C");
        assert!((p.konce()[0] - 500.0).abs() < 0.01);
    }

    #[test]
    fn kazda_kombinacja_daje_poprawny_rysunek() {
        let mut los = Los(12345);
        let mut wzorce: Vec<Tablica> = Vec::new();
        for &r in RODZAJE {
            if r == Rodzaj::Wzor1976 {
                for &o in ODMIANY76 {
                    let baza = Tablica::domyslna_76(o, Format::Jedno);
                    for &f in baza.formaty() {
                        let mut t = Tablica::domyslna_76(o, f);
                        wzorce.push(t.clone());
                        t.otwory = true;
                        wzorce.push(t);
                    }
                }
                continue;
            }
            for &f in r.formaty() {
                for &p in r.pasy() {
                    let mut t = Tablica::domyslna(r, f);
                    t.pas = p;
                    wzorce.push(t);
                }
            }
        }
        for wzor in wzorce {
            let (r, f) = (wzor.rodzaj, wzor.format);
            {
                {
                    for nal in [Nalepka::Brak, Nalepka::Miejsce, Nalepka::Jest] {
                        let mut tab = wzor.clone();
                        tab.nalepka = nal;
                        tab.tloczenie = nal == Nalepka::Jest;
                        assert!(tab.miejsce_zgodne(), "{r:?} {f:?}: miejsce {}", tab.miejsce);
                        assert!(tab.pojazd_zgodny(), "{r:?} {f:?}: pojazd {}", tab.pojazd);
                        for _ in 0..12 {
                            tab.losuj(&mut los);
                            assert!(tab.pojazd_zgodny(), "{r:?} {f:?}: wylosowano {}", tab.pojazd);
                            let (w, h) = tab.wymiary();
                            let u = tab.uklad();
                            let (g1, g2) = tab.grupy();
                            assert_eq!(u.pola.len(), g1.len() + g2.len());
                            for pole in &u.pola {
                                assert!((pole.sk - 1.0).abs() < 1e-4, "{r:?} {f:?} {}: ściśnięte znaki", tab.numer());
                                assert!(pole.x >= 7.0 && pole.x + tab.szer_znaku(pole.znak) <= w - 7.0, "{r:?} {f:?} {}: znak poza tablicą", tab.numer());
                                assert!(pole.y >= 7.0 && pole.y + tab.kroj().wys <= h - 7.0);
                            }
                            // znaki nie mogą na siebie nachodzić
                            for a in 0..u.pola.len() {
                                for b in a + 1..u.pola.len() {
                                    let (pa, pb) = (&u.pola[a], &u.pola[b]);
                                    if (pa.y - pb.y).abs() < 1.0 {
                                        assert!(pb.x >= pa.x + tab.szer_znaku(pa.znak) + 3.9, "{r:?} {f:?} {}: znaki za blisko", tab.numer());
                                    }
                                }
                            }
                            let sc = tab.scena();
                            assert!(sc.ksztalty.len() > u.pola.len());
                            let pm = rasteryzuj(&sc, 1.0);
                            assert_eq!((pm.width(), pm.height()), (w as u32, h as u32));
                            assert!(do_svg(&sc, &tab.numer()).len() > 500);
                        }
                    }
                }
            }
        }
    }
}
