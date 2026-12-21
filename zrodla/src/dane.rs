//! Dane słownikowe: wyróżniki powiatów, województw, służb, wojska i kody dyplomatyczne.

use std::sync::OnceLock;

pub struct Wyroznik {
    pub kod: String,
    pub nazwa: String,
    pub grupa: String,
}

static WYROZNIKI_TXT: &str = include_str!("../assets/wyrozniki.txt");

/// Wyróżniki powiatów i miast na prawach powiatu (kod, nazwa, województwo).
pub fn powiaty() -> &'static [Wyroznik] {
    static L: OnceLock<Vec<Wyroznik>> = OnceLock::new();
    L.get_or_init(|| {
        WYROZNIKI_TXT
            .lines()
            .filter_map(|l| {
                let mut p = l.split(';');
                Some(Wyroznik { kod: p.next()?.to_owned(), nazwa: p.next()?.to_owned(), grupa: p.next()?.to_owned() })
            })
            .collect()
    })
}

/// Litery województw (tablice zmniejszone, indywidualne, tymczasowe, profesjonalne).
pub const WOJEWODZTWA: &[(char, &str)] = &[
    ('A', "mazowieckie"),
    ('B', "podlaskie"),
    ('C', "kujawsko-pomorskie"),
    ('D', "dolnośląskie"),
    ('E', "łódzkie"),
    ('F', "lubuskie"),
    ('G', "pomorskie"),
    ('I', "śląskie"),
    ('J', "małopolskie"),
    ('K', "małopolskie"),
    ('L', "lubelskie"),
    ('M', "wielkopolskie"),
    ('N', "warmińsko-mazurskie"),
    ('O', "opolskie"),
    ('P', "wielkopolskie"),
    ('R', "podkarpackie"),
    ('S', "śląskie"),
    ('T', "świętokrzyskie"),
    ('V', "dolnośląskie"),
    ('W', "mazowieckie"),
    ('X', "pomorskie"),
    ('Y', "podkarpackie"),
    ('Z', "zachodniopomorskie"),
];

pub fn wojewodztwo(litera: char) -> Option<&'static str> {
    WOJEWODZTWA.iter().find(|(l, _)| *l == litera).map(|(_, n)| *n)
}

pub fn lista_wojewodztw() -> &'static [Wyroznik] {
    static L: OnceLock<Vec<Wyroznik>> = OnceLock::new();
    L.get_or_init(|| {
        WOJEWODZTWA.iter().map(|(l, n)| Wyroznik { kod: l.to_string(), nazwa: format!("województwo {n}"), grupa: String::new() }).collect()
    })
}

/// Litera województwa z cyfrą (tablice indywidualne, tymczasowe, sportowe, badawcze).
pub fn lista_woj_cyfra() -> &'static [Wyroznik] {
    static L: OnceLock<Vec<Wyroznik>> = OnceLock::new();
    L.get_or_init(|| {
        let mut v = Vec::new();
        for (l, n) in WOJEWODZTWA {
            for c in 0..10 {
                v.push(Wyroznik { kod: format!("{l}{c}"), nazwa: format!("województwo {n}"), grupa: String::new() });
            }
        }
        v
    })
}

/// Litera województwa z dwiema cyframi (tablice profesjonalne).
pub fn lista_profesjonalne() -> &'static [Wyroznik] {
    static L: OnceLock<Vec<Wyroznik>> = OnceLock::new();
    L.get_or_init(|| {
        let mut v = Vec::new();
        for (l, n) in WOJEWODZTWA {
            if matches!(l, 'A' | 'I' | 'J' | 'M' | 'V' | 'X' | 'Y') {
                continue;
            }
            for c in 1..=20 {
                v.push(Wyroznik { kod: format!("{l}{c:02}"), nazwa: format!("województwo {n}"), grupa: String::new() });
            }
        }
        v
    })
}

const WOJSKO: &[(&str, &str)] = &[
    ("UA", "samochody osobowe i osobowo-terenowe; czołgi (seria …T)"),
    ("UB", "transportery opancerzone"),
    ("UC", "samochody dostawcze; bojowe wozy piechoty (seria …T)"),
    ("UD", "autobusy"),
    ("UE", "samochody ciężarowe; wozy zabezpieczenia technicznego (seria …T)"),
    ("UF", "wyrzutnie rakiet (seria …T)"),
    ("UG", "pojazdy specjalne na podwoziu ciężarowym; mosty czołgowe (seria …T)"),
    ("UH", "działa samobieżne (seria …T)"),
    ("UI", "przyczepy transportowe; wozy inżynieryjne (seria …T)"),
    ("UJ", "przyczepy specjalne; wozy ewakuacji medycznej (seria …T)"),
    ("UK", "motocykle"),
    ("UL", "pojazdy z mobilizacji; wozy dowodzenia (seria …T)"),
    ("UN", "samobieżne działa przeciwlotnicze (seria …T)"),
    ("UR", "wozy rozpoznawcze (seria …T)"),
];

pub fn lista_wojsko() -> &'static [Wyroznik] {
    static L: OnceLock<Vec<Wyroznik>> = OnceLock::new();
    L.get_or_init(|| WOJSKO.iter().map(|(k, n)| Wyroznik { kod: (*k).to_owned(), nazwa: (*n).to_owned(), grupa: "Siły Zbrojne RP".to_owned() }).collect())
}

const SLUZBY: &[(&str, &str, &str)] = &[
    ("HAA", "Centralne Biuro Antykorupcyjne", "CBA"),
    ("HBA", "Służba Ochrony Państwa", "SOP"),
    ("HBB", "Służba Ochrony Państwa", "SOP"),
    ("HCA", "Izba Administracji Skarbowej w Olsztynie", "Służba Celno-Skarbowa"),
    ("HCB", "Izba Administracji Skarbowej w Białymstoku", "Służba Celno-Skarbowa"),
    ("HCC", "Izba Administracji Skarbowej w Lublinie", "Służba Celno-Skarbowa"),
    ("HCD", "Izba Administracji Skarbowej w Rzeszowie", "Służba Celno-Skarbowa"),
    ("HCE", "Izba Administracji Skarbowej w Krakowie", "Służba Celno-Skarbowa"),
    ("HCF", "Izba Administracji Skarbowej w Katowicach", "Służba Celno-Skarbowa"),
    ("HCG", "Izba Administracji Skarbowej we Wrocławiu", "Służba Celno-Skarbowa"),
    ("HCH", "Izba Administracji Skarbowej w Zielonej Górze", "Służba Celno-Skarbowa"),
    ("HCJ", "Izba Administracji Skarbowej w Szczecinie", "Służba Celno-Skarbowa"),
    ("HCK", "Izba Administracji Skarbowej w Gdańsku", "Służba Celno-Skarbowa"),
    ("HCL", "Izba Administracji Skarbowej w Warszawie", "Służba Celno-Skarbowa"),
    ("HCM", "Izba Administracji Skarbowej w Bydgoszczy", "Służba Celno-Skarbowa"),
    ("HCN", "Izba Administracji Skarbowej w Łodzi", "Służba Celno-Skarbowa"),
    ("HCO", "Izba Administracji Skarbowej w Poznaniu", "Służba Celno-Skarbowa"),
    ("HCP", "Izba Administracji Skarbowej w Opolu", "Służba Celno-Skarbowa"),
    ("HCR", "Izba Administracji Skarbowej w Kielcach", "Służba Celno-Skarbowa"),
    ("HKA", "Agencja Bezpieczeństwa Wewnętrznego i Agencja Wywiadu", "ABW / AW"),
    ("HMA", "Służba Kontrwywiadu Wojskowego i Służba Wywiadu Wojskowego", "SKW / SWW"),
    ("HPA", "Komenda Główna Policji", "Policja"),
    ("HPB", "KWP we Wrocławiu", "Policja"),
    ("HPC", "KWP w Bydgoszczy", "Policja"),
    ("HPD", "KWP w Lublinie", "Policja"),
    ("HPE", "KWP w Gorzowie Wielkopolskim", "Policja"),
    ("HPF", "KWP w Łodzi", "Policja"),
    ("HPG", "KWP w Krakowie", "Policja"),
    ("HPH", "KWP z siedzibą w Radomiu", "Policja"),
    ("HPJ", "KWP w Opolu", "Policja"),
    ("HPK", "KWP w Rzeszowie", "Policja"),
    ("HPL", "szkoły Policji (Szczytno, Piła, Słupsk, Legionowo, Katowice)", "Policja"),
    ("HPM", "KWP w Białymstoku", "Policja"),
    ("HPN", "KWP w Gdańsku", "Policja"),
    ("HPP", "KWP w Katowicach", "Policja"),
    ("HPS", "KWP w Kielcach", "Policja"),
    ("HPT", "KWP w Olsztynie", "Policja"),
    ("HPU", "KWP w Poznaniu", "Policja"),
    ("HPW", "KWP w Szczecinie", "Policja"),
    ("HPZ", "Komenda Stołeczna Policji", "Policja"),
    ("HWA", "Straż Graniczna", "Straż Graniczna"),
    ("HWB", "Straż Graniczna", "Straż Graniczna"),
    ("HWK", "Straż Graniczna", "Straż Graniczna"),
];

pub fn lista_sluzby() -> &'static [Wyroznik] {
    static L: OnceLock<Vec<Wyroznik>> = OnceLock::new();
    L.get_or_init(|| SLUZBY.iter().map(|(k, n, g)| Wyroznik { kod: (*k).to_owned(), nazwa: (*n).to_owned(), grupa: (*g).to_owned() }).collect())
}

/// Kody państw i organizacji na tablicach dyplomatycznych (pierwsze trzy cyfry numeru).
const DYPLOMACJA: &[(u16, &str)] = &[
    (1, "Stany Zjednoczone"), (2, "Wielka Brytania"), (3, "Francja"), (4, "Kanada"), (5, "Niemcy"), (6, "Holandia"),
    (7, "Włochy"), (8, "Austria"), (9, "Japonia"), (10, "Turcja"), (11, "Belgia"), (12, "Dania"), (13, "Norwegia"),
    (14, "Grecja"), (15, "Australia"), (16, "Algieria"), (17, "Afganistan"), (18, "Argentyna"), (19, "Brazylia"),
    (20, "Bangladesz (do 2002)"), (21, "Egipt"), (22, "Ekwador"), (23, "Finlandia"), (24, "Hiszpania"), (25, "Irak"),
    (26, "Iran"), (27, "Indie"), (28, "Indonezja"), (29, "Kolumbia"), (30, "Malezja"), (31, "Libia"), (32, "Maroko"),
    (33, "Meksyk"), (34, "Nigeria"), (35, "Pakistan"), (36, "Portugalia"), (37, "Palestyna"), (38, "Syria"),
    (39, "Szwecja"), (40, "Szwajcaria"), (41, "Tunezja"), (42, "Tajlandia"), (43, "Wenezuela"), (44, "Urugwaj"),
    (45, "Peru"), (46, "Jemen"), (47, "Kostaryka"), (48, "Demokratyczna Republika Konga"), (49, "Izrael"),
    (50, "Nikaragua"), (51, "Chile"), (52, "Watykan"), (53, "Korea Południowa"),
    (54, "Przedstawicielstwo Komisji Europejskiej"), (55, "Irlandia"), (56, "Bank Światowy"),
    (57, "Międzynarodowy Fundusz Walutowy"), (58, "Filipiny"), (59, "Międzynarodowa Korporacja Finansowa"),
    (60, "Południowa Afryka"), (61, "ODIHR OBWE"), (62, "Cypr"), (63, "Kuwejt"), (64, "Organizacja Narodów Zjednoczonych"),
    (65, "Rosja"), (66, "Słowacja"), (67, "Czechy"), (68, "Bułgaria"), (69, "Węgry"), (70, "Rumunia"), (71, "Wietnam"),
    (72, "Serbia"), (73, "Korea Północna"), (74, "Kuba"), (75, "Albania"), (76, "Chiny"), (77, "Mongolia"),
    (78, "Międzynarodowa Organizacja Pracy"), (79, "Organizacja Współpracy Kolei"), (80, "Klub Dyplomatyczny"),
    (81, "Laos"), (82, "Angola"), (83, "Ukraina"), (84, "Europejski Bank Odbudowy i Rozwoju"), (85, "Litwa"),
    (86, "Białoruś"), (87, "Łotwa"), (88, "Chorwacja"), (89, "Liban"), (90, "Słowenia"), (91, "Gwatemala"),
    (92, "Estonia"), (93, "Macedonia Północna"), (94, "Mołdawia"), (95, "Izrael (jedna tablica)"), (96, "Armenia"),
    (97, "Sri Lanka"), (98, "Kazachstan"), (99, "Arabia Saudyjska"), (100, "Gruzja"), (101, "Uzbekistan"),
    (102, "Międzynarodowa Organizacja ds. Migracji"), (103, "Nowa Zelandia"), (104, "Azerbejdżan"),
    (105, "Suwerenny Wojskowy Zakon Maltański"), (106, "Kambodża"), (107, "Frontex"), (108, "Luksemburg"),
    (109, "Bośnia i Hercegowina"), (110, "Panama"), (111, "Katar"), (112, "Malta"),
    (113, "Zjednoczone Emiraty Arabskie"), (114, "Czarnogóra"), (115, "Senegal"), (116, "Bangladesz"), (117, "Rwanda"),
    (118, "Islandia"), (119, "UNICEF"), (120, "Światowa Organizacja Zdrowia"), (121, "Kosowo"),
];

pub fn lista_dyplomacja() -> &'static [Wyroznik] {
    static L: OnceLock<Vec<Wyroznik>> = OnceLock::new();
    L.get_or_init(|| DYPLOMACJA.iter().map(|(k, n)| Wyroznik { kod: format!("{k:03}"), nazwa: (*n).to_owned(), grupa: String::new() }).collect())
}

/// Znaczenie drugiej trójki cyfr numeru dyplomatycznego.
pub fn przeznaczenie_dyplomatyczne(nr: u32) -> &'static str {
    match nr {
        1..=199 => "prywatny pojazd personelu dyplomatycznego",
        200..=299 => "prywatny pojazd attaché wojskowego",
        300..=499 => "prywatny pojazd personelu niedyplomatycznego",
        500..=501 => "służbowy pojazd szefa misji",
        502..=699 => "służbowy pojazd ambasady",
        700..=799 => "prywatny pojazd personelu konsulatu generalnego",
        801 => "służbowy pojazd konsula",
        800 | 802..=899 => "służbowy pojazd personelu konsulatu generalnego",
        900..=999 => "służbowy pojazd konsulatu generalnego",
        _ => "",
    }
}

pub fn znajdz<'a>(lista: &'a [Wyroznik], kod: &str) -> Option<&'a Wyroznik> {
    lista.iter().find(|w| w.kod == kod)
}

/// Wyróżniki 49 województw na tablicach wzoru 1976 (stan na 31 grudnia 1998 r.).
const WOJEWODZTWA_76: &[(&str, &str)] = &[
    ("bialskopodlaskie", "BP BA BS"),
    ("białostockie", "BK BT BI"),
    ("bielskie", "BB BL BO"),
    ("bydgoskie", "BY BG BD BC"),
    ("chełmskie", "CH CM CU"),
    ("ciechanowskie", "CI CN CA"),
    ("częstochowskie", "CZ CE CO"),
    ("elbląskie", "EL EG EB"),
    ("gdańskie", "GD GK GA GN"),
    ("gorzowskie", "GO GW GR"),
    ("jeleniogórskie", "JG JE JA"),
    ("kaliskie", "KL KZ KP"),
    ("katowickie", "KA KT KB KC KD KX"),
    ("kieleckie", "KI KE KJ"),
    ("konińskie", "KN KM KF"),
    ("koszalińskie", "KO KG KY"),
    ("krakowskie", "KR KK KW KV"),
    ("krośnieńskie", "KS KU KH"),
    ("legnickie", "LG LC LI"),
    ("leszczyńskie", "LE LS LN"),
    ("lubelskie", "LU LL LB"),
    ("łomżyńskie", "LO LM LA"),
    ("łódzkie", "LD LZ LF LW"),
    ("nowosądeckie", "NS NO NA"),
    ("olsztyńskie", "OL ON OT"),
    ("opolskie", "OP OE OD"),
    ("ostrołęckie", "OS OK OR"),
    ("pilskie", "PI PA PY"),
    ("piotrkowskie", "PT PK PU"),
    ("płockie", "PL PC PB"),
    ("poznańskie", "PO PN PZ PW"),
    ("przemyskie", "PR PM PE"),
    ("radomskie", "RA RO RD"),
    ("rzeszowskie", "RZ RE RW"),
    ("siedleckie", "SE SD ST"),
    ("sieradzkie", "SI SA SB"),
    ("skierniewickie", "SK SN SF"),
    ("słupskie", "SL SP SG"),
    ("suwalskie", "SU SW SO"),
    ("szczecińskie", "SZ SC SM"),
    ("tarnobrzeskie", "TG TB TE"),
    ("tarnowskie", "TA TN TW"),
    ("toruńskie", "TO TU TY"),
    ("wałbrzyskie", "WB WY WH"),
    ("warszawskie", "WA WS WI WU WG WF WX WZ WM WT WP WV"),
    ("włocławskie", "WL WK WE"),
    ("wrocławskie", "WR WO WC WW"),
    ("zamojskie", "ZA ZM ZC"),
    ("zielonogórskie", "ZG ZE ZN"),
];

pub fn lista_wojewodztw_76() -> &'static [Wyroznik] {
    static L: OnceLock<Vec<Wyroznik>> = OnceLock::new();
    L.get_or_init(|| {
        let mut v: Vec<Wyroznik> = WOJEWODZTWA_76
            .iter()
            .flat_map(|(woj, kody)| kody.split(' ').map(move |k| Wyroznik { kod: k.to_owned(), nazwa: format!("woj. {woj}"), grupa: String::new() }))
            .collect();
        v.sort_by(|a, b| a.kod.cmp(&b.kod));
        v
    })
}
