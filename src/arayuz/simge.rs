//! Simgeler: 24x24'lük SVG yolları. `O x y r` daire, `R x y g y r` köşesi yuvarlak kutu demektir.
use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};
use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

pub const MENU: &str = "M4 5h16M4 12h16M4 19h16";
pub const KALKAN: &str = "M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z";
pub const KALKAN_TIK: &str = "M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1zM9 12l 2 2 4-4";
pub const KALKAN_NOKTA: &str = "M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1zM8 12h.01M12 12h.01M16 12h.01";
pub const KALKAN_UYARI: &str = "M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1zM12 8v4M12 16h.01";
pub const KILIT: &str = "O12 16 1R3 10 18 12 2M7 10V7a5 5 0 0 1 10 0v3";
pub const EKSI: &str = "M5 12h14";
pub const CARPI: &str = "M18 6 6 18M6 6l 12 12";
pub const BUYUT: &str = "M15 3h6v6M21 3l-7 7M3 21l 7-7M9 21H3v-6";
pub const KUCULT: &str = "M14 10l 7-7M20 10h-6V4M3 21l 7-7M4 14h6v6";
pub const KARE: &str = "R3 3 18 18 2";
pub const GERI_KARE: &str = "R8 8 14 14 2M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2";
pub const LISTE: &str = "M3 5h.01M3 12h.01M3 19h.01M8 5h13M8 12h13M8 19h13";
pub const KLASOR: &str = "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z";
pub const KLASOR_ACIK: &str = "M6 14l 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2";
pub const ANAHTAR: &str = "M2.586 17.414A2 2 0 0 0 2 18.828V21a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h1a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h.172a2 2 0 0 0 1.414-.586l.814-.814a6.5 6.5 0 1 0-4-4zO16.5 7.5 0.5";
pub const DEGNEK: &str = "M21.64 3.64l-1.28-1.28a1.21 1.21 0 0 0-1.72 0L2.36 18.64a1.21 1.21 0 0 0 0 1.72l1.28 1.28a1.2 1.2 0 0 0 1.72 0L21.64 5.36a1.2 1.2 0 0 0 0-1.72M14 7l 3 3M5 6v4M19 14v4M10 2v2M7 8H3M21 16h-4M11 3H9";
pub const KALP: &str = "M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5M3.22 13H9.5l.5-1 2 4.5 2-7 1.5 3.5h5.27";
pub const AYAR: &str = "M14 17H5M19 7h-9O17 17 3O7 7 3";
pub const INDIR: &str = "M12 15V3M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l 5 5 5-5";
pub const YUKLE: &str = "M12 3v12M17 8l-5-5-5 5M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4";
pub const COP: &str = "M10 11v6M14 11v6M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6M3 6h18M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2";
pub const GERI: &str = "M12 19l-7-7 7-7M19 12H5";
pub const YILDIZ: &str = "M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z";
pub const TIK: &str = "M20 6 9 17l-5-5";
pub const OK_ASAGI: &str = "M6 9l 6 6 6-6";
pub const OK_YUKARI: &str = "M18 15l-6-6-6 6";
pub const KOPYA: &str = "R8 8 14 14 2M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2";
pub const GOZ: &str = "M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0O12 12 3";
pub const GOZ_KAPALI: &str = "M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49M14.084 14.158a3 3 0 0 1-4.242-4.242M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143M2 2l 20 20";
pub const DUNYA: &str = "O12 12 10M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20M2 12h20";
pub const GECMIS: &str = "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8M3 3v5h5M12 7v5l4 2";
pub const RESIM: &str = "M16 5h6M19 2v6M21 11.5V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h7.5M21 15l-3.086-3.086a2 2 0 0 0-2.828 0L6 21O9 9 2";
pub const KOD: &str = "M18 16l4-4-4-4M6 8l-4 4 4 4M14.5 4l-5 16";
pub const KLAVYE: &str = "M10 8h.01M12 12h.01M14 8h.01M16 12h.01M18 8h.01M6 8h.01M7 16h10M8 12h.01R2 4 20 16 2";
pub const KARE_KOD: &str = "R3 3 5 5 1R16 3 5 5 1R3 16 5 5 1M21 16h-3a2 2 0 0 0-2 2v3M21 21v.01M12 7v3a2 2 0 0 1-2 2H7M3 12h.01M12 3h.01M12 16v.01M16 12h1M21 12v.01M12 21v-1";
pub const TARA: &str = "M3 7V5a2 2 0 0 1 2-2h2M17 3h2a2 2 0 0 1 2 2v2M21 17v2a2 2 0 0 1-2 2h-2M7 21H5a2 2 0 0 1-2-2v-2M7 12h10";
pub const TUTAMAK: &str = "O9 12 1O9 5 1O9 19 1O15 12 1O15 5 1O15 19 1";
pub const KALEM: &str = "M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497zM15 5l 4 4";
pub const NOT: &str = "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7zM14 2v4a2 2 0 0 0 2 2h4M8 13h8M8 17h5";
pub const ARTI: &str = "M5 12h14M12 5v14";
pub const ARA: &str = "M21 21l-4.34-4.34O11 11 8";
pub const YENILE: &str = "M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8M3 3v5h5M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16M16 16h5v5";
pub const UYARI: &str = "M21.73 18l-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3M12 9v4M12 17h.01";
pub const KISI: &str = "O12 8 5M20 21a8 8 0 0 0-16 0";
pub const GERI_AL: &str = "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8M3 3v5h5";
pub const PANO: &str = "R8 2 8 4 1M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2M9 14l 2 2 4-4";
pub const DISK: &str = "M10 16h.01M2.212 11.577a2 2 0 0 0-.212.896V18a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-5.527a2 2 0 0 0-.212-.896L18.55 5.11A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11zM21.946 12.013H2.054M6 16h.01";
pub const IGNE: &str = "M12 17v5M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z";
pub const SAYAC: &str = "M10 2h4M12 14v-4M4 13a8 8 0 0 1 8-7 8 8 0 1 1-5.3 14L4 17.6M9 17H4v5";
pub const DIS: &str = "M15 3h6v6M10 14 21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6";

type Cizgiler = Rc<Vec<Vec<Pos2>>>;
thread_local!(static ONBELLEK: RefCell<HashMap<String, Cizgiler>> = RefCell::default());

struct Okur<'a> {
    s: &'a [u8],
    i: usize,
}

impl Okur<'_> {
    fn atla(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b',') {
            self.i += 1;
        }
    }
    fn sayi_var(&mut self) -> bool {
        self.atla();
        self.i < self.s.len() && matches!(self.s[self.i], b'0'..=b'9' | b'.' | b'-')
    }
    fn sayi(&mut self) -> f32 {
        self.atla();
        let (bas, mut nokta) = (self.i, false);
        while self.i < self.s.len() {
            match self.s[self.i] {
                b'0'..=b'9' => {}
                b'-' if self.i == bas => {}
                b'.' if !nokta => nokta = true,
                _ => break,
            }
            self.i += 1;
        }
        std::str::from_utf8(&self.s[bas..self.i]).ok().and_then(|x| x.parse().ok()).unwrap_or(0.0)
    }
    fn bayrak(&mut self) -> bool {
        self.atla();
        self.i += 1;
        self.s.get(self.i - 1) == Some(&b'1')
    }
    fn nokta(&mut self, goreli: bool, su: Pos2) -> Pos2 {
        let (x, y) = (self.sayi(), self.sayi());
        if goreli { su + vec2(x, y) } else { pos2(x, y) }
    }
}

fn yay(c: &mut Vec<Pos2>, p0: Pos2, r: [f32; 2], aci: f32, buyuk: bool, yon: bool, p1: Pos2) {
    let (mut rx, mut ry) = (r[0].abs(), r[1].abs());
    if rx < 1e-4 || ry < 1e-4 || p0 == p1 {
        c.push(p1);
        return;
    }
    let (s, k) = aci.to_radians().sin_cos();
    let (dx, dy) = ((p0.x - p1.x) / 2.0, (p0.y - p1.y) / 2.0);
    let (x1, y1) = (k * dx + s * dy, -s * dx + k * dy);
    let l = (x1 / rx).powi(2) + (y1 / ry).powi(2);
    if l > 1.0 {
        rx *= l.sqrt();
        ry *= l.sqrt();
    }
    let pay = (rx * ry).powi(2) - (rx * y1).powi(2) - (ry * x1).powi(2);
    let mut q = (pay.max(0.0) / ((rx * y1).powi(2) + (ry * x1).powi(2))).sqrt();
    if buyuk == yon {
        q = -q;
    }
    let (cx1, cy1) = (q * rx * y1 / ry, -q * ry * x1 / rx);
    let (cx, cy) = (k * cx1 - s * cy1 + (p0.x + p1.x) / 2.0, s * cx1 + k * cy1 + (p0.y + p1.y) / 2.0);
    let a0 = ((y1 - cy1) / ry).atan2((x1 - cx1) / rx);
    let mut d = ((-y1 - cy1) / ry).atan2((-x1 - cx1) / rx) - a0;
    if yon && d < 0.0 {
        d += TAU;
    } else if !yon && d > 0.0 {
        d -= TAU;
    }
    let n = (d.abs() / (PI / 12.0)).ceil().max(2.0) as usize;
    for i in 1..=n {
        let (sa, ka) = (a0 + d * i as f32 / n as f32).sin_cos();
        c.push(pos2(cx + k * rx * ka - s * ry * sa, cy + s * rx * ka + k * ry * sa));
    }
}

fn coz(yol: &str) -> Vec<Vec<Pos2>> {
    let mut o = Okur { s: yol.as_bytes(), i: 0 };
    let mut hepsi: Vec<Vec<Pos2>> = vec![];
    let mut c: Vec<Pos2> = vec![];
    let (mut su, mut son_k) = (Pos2::ZERO, None::<(char, Pos2)>);
    let mut komut = 'M';
    loop {
        o.atla();
        let Some(&b) = o.s.get(o.i) else { break };
        if b.is_ascii_alphabetic() {
            komut = b as char;
            o.i += 1;
        } else if !o.sayi_var() {
            break;
        }
        let g = komut.is_ascii_lowercase();
        let onceki = son_k.take();
        match komut.to_ascii_uppercase() {
            'M' => {
                su = o.nokta(g, su);
                hepsi.push(std::mem::replace(&mut c, vec![su]));
                komut = if g { 'l' } else { 'L' };
            }
            'L' => {
                su = o.nokta(g, su);
                c.push(su);
            }
            'H' => {
                let x = o.sayi();
                su.x = if g { su.x + x } else { x };
                c.push(su);
            }
            'V' => {
                let y = o.sayi();
                su.y = if g { su.y + y } else { y };
                c.push(su);
            }
            k @ ('C' | 'S') => {
                let a = if k == 'C' {
                    o.nokta(g, su)
                } else {
                    onceki.filter(|x| x.0 == 'C').map_or(su, |x| su + (su - x.1))
                };
                let (b, p) = (o.nokta(g, su), o.nokta(g, su));
                for i in 1..=12 {
                    let t = i as f32 / 12.0;
                    let u = 1.0 - t;
                    let v = su.to_vec2() * (u * u * u) + a.to_vec2() * (3.0 * u * u * t) + b.to_vec2() * (3.0 * u * t * t) + p.to_vec2() * (t * t * t);
                    c.push(v.to_pos2());
                }
                son_k = Some(('C', b));
                su = p;
            }
            k @ ('Q' | 'T') => {
                let a = if k == 'Q' {
                    o.nokta(g, su)
                } else {
                    onceki.filter(|x| x.0 == 'Q').map_or(su, |x| su + (su - x.1))
                };
                let p = o.nokta(g, su);
                for i in 1..=10 {
                    let t = i as f32 / 10.0;
                    let u = 1.0 - t;
                    c.push((su.to_vec2() * (u * u) + a.to_vec2() * (2.0 * u * t) + p.to_vec2() * (t * t)).to_pos2());
                }
                son_k = Some(('Q', a));
                su = p;
            }
            'A' => {
                let (rx, ry, aci) = (o.sayi(), o.sayi(), o.sayi());
                let (b, y) = (o.bayrak(), o.bayrak());
                let p = o.nokta(g, su);
                yay(&mut c, su, [rx, ry], aci, b, y, p);
                su = p;
            }
            'Z' => {
                if let Some(&ilk) = c.first() {
                    c.push(ilk);
                    su = ilk;
                    hepsi.push(std::mem::replace(&mut c, vec![ilk]));
                }
            }
            'O' => {
                let (x, y, r) = (o.sayi(), o.sayi(), o.sayi());
                hepsi.push((0..=28).map(|i| pos2(x, y) + r * vec2((i as f32 * TAU / 28.0).cos(), (i as f32 * TAU / 28.0).sin())).collect());
            }
            'R' => {
                let (x, y, w, h, r) = (o.sayi(), o.sayi(), o.sayi(), o.sayi(), o.sayi());
                hepsi.push(yuvarlak(Rect::from_min_size(pos2(x, y), vec2(w, h)), r, 5));
            }
            _ => break,
        }
    }
    hepsi.push(c);
    hepsi.retain(|c| c.len() > 1);
    hepsi
}

/// Köşesi yuvarlak kutunun çevresi (kapalı çizgi).
pub fn yuvarlak(r: Rect, k: f32, adim: usize) -> Vec<Pos2> {
    let i = r.shrink(k);
    let mut c = vec![];
    for (m, a) in [(i.right_top(), -PI / 2.0), (i.right_bottom(), 0.0), (i.left_bottom(), PI / 2.0), (i.left_top(), PI)] {
        for j in 0..=adim {
            let t = a + PI / 2.0 * j as f32 / adim as f32;
            c.push(m + k * vec2(t.cos(), t.sin()));
        }
    }
    c.push(c[0]);
    c
}

fn cizgiler(yol: &str) -> Cizgiler {
    ONBELLEK.with_borrow_mut(|o| match o.get(yol) {
        Some(c) => c.clone(),
        None => {
            let c = Rc::new(coz(yol));
            o.insert(yol.to_string(), c.clone());
            c
        }
    })
}

/// `kalin`: SVG'deki stroke-width (24 birimlik alanda).
pub fn simge(p: &Painter, yol: &str, orta: Pos2, boy: f32, kalin: f32, renk: Color32) {
    simge_don(p, yol, orta, boy, kalin, renk, 0.0);
}

pub fn simge_don(p: &Painter, yol: &str, orta: Pos2, boy: f32, kalin: f32, renk: Color32, aci: f32) {
    let (o, w) = (boy / 24.0, kalin * boy / 24.0);
    let (s, k) = aci.sin_cos();
    for c in cizgiler(yol).iter() {
        let n: Vec<Pos2> = c
            .iter()
            .map(|q| {
                let v = (*q - pos2(12.0, 12.0)) * o;
                orta + vec2(v.x * k - v.y * s, v.x * s + v.y * k)
            })
            .collect();
        let (a, b) = (n[0], n[n.len() - 1]);
        if a.distance(b) < 0.1 && n.len() == 2 {
            p.circle_filled(a, w * 0.5, renk);
        } else if a == b {
            p.add(Shape::closed_line(n[..n.len() - 1].to_vec(), Stroke::new(w, renk)));
        } else {
            p.add(Shape::line(n, Stroke::new(w, renk)));
            if w >= 1.5 {
                p.circle_filled(a, w * 0.42, renk);
                p.circle_filled(b, w * 0.42, renk);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn butun_simgeler_kutunun_icinde_kalir() {
        for yol in [
            MENU, KALKAN, KALKAN_TIK, KALKAN_NOKTA, KALKAN_UYARI, KILIT, EKSI, CARPI, BUYUT, KUCULT, KARE, GERI_KARE, LISTE, KLASOR, KLASOR_ACIK, ANAHTAR, DEGNEK, KALP, AYAR, INDIR, YUKLE, COP, GERI, YILDIZ, TIK, OK_ASAGI, OK_YUKARI, KOPYA, GOZ, GOZ_KAPALI, DUNYA, GECMIS, RESIM, KOD, KLAVYE, KARE_KOD, TARA, TUTAMAK, KALEM, ARTI, ARA, YENILE, UYARI, KISI, GERI_AL, PANO, DISK, IGNE, SAYAC, DIS,
        ] {
            let c = coz(yol);
            assert!(!c.is_empty(), "{yol}");
            for q in c.iter().flatten() {
                assert!((0.5..=23.5).contains(&q.x) && (0.5..=23.5).contains(&q.y), "{yol}: {q:?}");
            }
        }
    }
}
