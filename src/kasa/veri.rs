//! Kasanın içindeki veriler ve JSON'a çevrilmeleri. Eksik ya da bozuk alanlar burada düzeltilir.
use super::sifre::uuid;
use super::{kisayol, totp};
use chrono::{DateTime, SecondsFormat, Utc};
use serde_json::{Map, Value, json};
use std::collections::HashSet;

pub const COP_SINIRI: usize = 100;
const COP_GUN: i64 = 30;
const GECMIS_SINIRI: usize = 20;
const LOGO_SINIRI: usize = 90_000;

pub fn simdi() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}
/// Türkçe küçük harf: klasör adları böyle karşılaştırılır.
pub fn kucuk(s: &str) -> String {
    s.trim().replace('I', "ı").replace('İ', "i").to_lowercase()
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Eski {
    pub sifre: String,
    pub tarih: String,
}

/// Kayda elle eklenen adlı gizli değer: API anahtarı, mağaza numarası...
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Anahtar {
    pub ad: String,
    pub deger: String,
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Kayit {
    pub id: String,
    pub servis: String,
    pub logo: Option<String>,
    pub klasor: Option<String>,
    pub kullanici: String,
    pub sifre: String,
    pub totp: String,
    /// Sırayla kullanıcı adı, şifre, doğrulayıcı kodu, otomatik yazma.
    pub kisayol: [String; 4],
    pub url: String,
    pub notlar: String,
    pub etiketler: Vec<String>,
    pub ozel_logo: Option<String>,
    pub yildiz: bool,
    pub gecmis: Vec<Eski>,
    /// Not ve anahtar kaydı: şifre istemez.
    pub notlu: bool,
    pub anahtarlar: Vec<Anahtar>,
    pub olusma: String,
    pub degisme: String,
}
pub const KISAYOL_ALANI: [&str; 4] = ["usernameShortcut", "passwordShortcut", "totpShortcut", "autotypeShortcut"];

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Klasor {
    pub id: String,
    pub ad: String,
    pub logo: Option<String>,
    pub olusma: String,
    pub degisme: String,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Silinen {
    pub kayit: Kayit,
    pub tarih: String,
    pub sira: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ayar {
    pub kilit_dk: f64,
    pub pano_sn: f64,
    pub tr: bool,
    pub yazma_ms: u32,
    pub yazma_enter: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Veri {
    pub kayitlar: Vec<Kayit>,
    pub klasorler: Vec<Klasor>,
    pub cop: Vec<Silinen>,
    pub ayar: Ayar,
    pub olusma: String,
    pub degisme: String,
}

fn metin(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}
fn metin_ya(v: &Value, yoksa: &str) -> String {
    v.as_str().unwrap_or(yoksa).to_string()
}
pub fn dolu(s: &str) -> Option<String> {
    Some(s.trim()).filter(|s| !s.is_empty()).map(str::to_string)
}
fn dizi(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

/// Kullanıcının yüklediği logo: yalnız küçük png, jpeg ve webp.
pub fn ozel_logo(s: &str) -> Option<String> {
    let s = s.trim();
    let govde = ["png", "jpeg", "webp"].iter().find_map(|t| s.strip_prefix(&format!("data:image/{t};base64,")))?;
    let ic = govde.trim_end_matches('=');
    let tamam = s.len() <= LOGO_SINIRI && !ic.is_empty() && ic.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/');
    tamam.then(|| s.to_string())
}

pub fn etiketler<'a>(e: impl Iterator<Item = &'a str>) -> Vec<String> {
    e.filter_map(dolu).collect()
}

/// Boşlukları kırpar, adı da değeri de boş olanları atar.
pub fn anahtarlar(a: impl Iterator<Item = Anahtar>) -> Vec<Anahtar> {
    a.map(|a| Anahtar { ad: a.ad.trim().into(), deger: a.deger.trim().into() }).filter(|a| !a.ad.is_empty() || !a.deger.is_empty()).collect()
}

impl Kayit {
    pub fn oku(v: &Value, klasorler: &HashSet<String>) -> Self {
        let an = simdi();
        let k = |i: usize| {
            let d = &v[KISAYOL_ALANI[i]];
            let eski = ["username", "password"].get(i).map_or(&Value::Null, |a| &v["shortcuts"][*a]);
            kisayol::coz(if d.is_null() { eski } else { d }.as_str().unwrap_or_default()).unwrap_or_default()
        };
        Kayit {
            id: dolu(&metin(&v["id"])).map_or_else(uuid, |_| metin(&v["id"])),
            servis: metin(&v["service"]),
            logo: v["logoId"].as_str().and_then(dolu),
            klasor: v["folderId"].as_str().and_then(dolu).filter(|k| klasorler.contains(k)),
            kullanici: metin(&v["username"]),
            sifre: metin(&v["password"]),
            totp: totp::anahtar(v["totpSecret"].as_str().unwrap_or_default()).unwrap_or_default(),
            kisayol: std::array::from_fn(k),
            url: metin(&v["url"]),
            notlar: metin(&v["notes"]),
            etiketler: etiketler(dizi(&v["tags"]).iter().filter_map(Value::as_str)),
            ozel_logo: v["customLogoDataUrl"].as_str().and_then(ozel_logo),
            yildiz: v["favorite"].as_bool().unwrap_or(false),
            gecmis: gecmis_oku(&v["passwordHistory"], &an),
            notlu: v["kind"] == "note",
            anahtarlar: anahtarlar(dizi(&v["secrets"]).iter().map(|a| Anahtar { ad: metin(&a["name"]), deger: metin(&a["value"]) })),
            olusma: metin_ya(&v["createdAt"], &an),
            degisme: metin_ya(&v["updatedAt"], &an),
        }
    }

    pub fn json(&self) -> Value {
        let mut m = Map::new();
        let mut koy = |a: &str, v: Value| {
            m.insert(a.into(), v);
        };
        koy("id", json!(self.id));
        koy("service", json!(self.servis));
        for (a, v) in [("logoId", &self.logo), ("folderId", &self.klasor), ("customLogoDataUrl", &self.ozel_logo)] {
            if let Some(v) = v {
                koy(a, json!(v));
            }
        }
        koy("username", json!(self.kullanici));
        koy("password", json!(self.sifre));
        koy("totpSecret", json!(self.totp));
        for i in 0..4 {
            koy(KISAYOL_ALANI[i], json!(self.kisayol[i]));
        }
        koy("url", json!(self.url));
        koy("notes", json!(self.notlar));
        koy("tags", json!(self.etiketler));
        koy("favorite", json!(self.yildiz));
        koy("passwordHistory", self.gecmis.iter().map(|e| json!({ "password": e.sifre, "changedAt": e.tarih })).collect());
        // Yalnız kullanılınca yazılır; şifre kayıtlarının biçimi eskisiyle aynı kalır
        if self.notlu {
            koy("kind", json!("note"));
        }
        if !self.anahtarlar.is_empty() {
            koy("secrets", self.anahtarlar.iter().map(|a| json!({ "name": a.ad, "value": a.deger })).collect());
        }
        koy("createdAt", json!(self.olusma));
        koy("updatedAt", json!(self.degisme));
        Value::Object(m)
    }

    /// Şifre değişince eskisi geçmişin başına girer.
    pub fn gecmise_ekle(&mut self, eski: &str, tarih: &str) {
        if !eski.is_empty() {
            self.gecmis.retain(|e| e.sifre != eski && e.sifre != self.sifre);
            self.gecmis.insert(0, Eski { sifre: eski.into(), tarih: tarih.into() });
            self.gecmis.truncate(GECMIS_SINIRI);
        }
    }
}

fn gecmis_oku(v: &Value, an: &str) -> Vec<Eski> {
    dizi(v)
        .iter()
        .filter(|e| e["password"].as_str().is_some_and(|s| !s.is_empty()))
        .take(GECMIS_SINIRI)
        .map(|e| Eski { sifre: metin(&e["password"]), tarih: metin_ya(&e["changedAt"], an) })
        .collect()
}

impl Klasor {
    pub fn yeni(ad: &str, logo: Option<String>) -> Self {
        let an = simdi();
        Klasor { id: uuid(), ad: ad.trim().into(), logo, olusma: an.clone(), degisme: an }
    }
    pub fn json(&self) -> Value {
        let mut v = json!({ "id": self.id, "name": self.ad, "createdAt": self.olusma, "updatedAt": self.degisme });
        if let Some(l) = &self.logo {
            v["logoId"] = json!(l);
        }
        v
    }
}

pub fn klasorleri_oku(v: &Value) -> Vec<Klasor> {
    let an = simdi();
    let (mut idler, mut adlar) = (HashSet::new(), HashSet::new());
    let mut c = Vec::new();
    for f in dizi(v) {
        let Some(ad) = f["name"].as_str().and_then(dolu) else { continue };
        if !adlar.insert(kucuk(&ad)) {
            continue;
        }
        let mut id = f["id"].as_str().and_then(dolu).unwrap_or_else(uuid);
        while !idler.insert(id.clone()) {
            id = uuid();
        }
        c.push(Klasor {
            id,
            ad,
            logo: f["logoId"].as_str().and_then(dolu),
            olusma: metin_ya(&f["createdAt"], &an),
            degisme: metin_ya(&f["updatedAt"], &an),
        });
    }
    c
}
pub fn klasor_idleri(k: &[Klasor]) -> HashSet<String> {
    k.iter().map(|k| k.id.clone()).collect()
}

fn cop_tarihi(s: &str) -> Option<DateTime<Utc>> {
    let t = DateTime::parse_from_rfc3339(s).ok()?.to_utc();
    ((Utc::now() - t).num_milliseconds() <= COP_GUN * 86_400_000).then_some(t)
}

pub fn copu_oku(v: &Value, klasorler: &HashSet<String>) -> Vec<Silinen> {
    let mut gorulen = HashSet::new();
    let mut c = Vec::new();
    for s in dizi(v) {
        let id = metin(&s["entry"]["id"]);
        let Some(t) = s["deletedAt"].as_str().and_then(cop_tarihi) else { continue };
        if id.is_empty() || !gorulen.insert(id) {
            continue;
        }
        c.push(Silinen {
            kayit: Kayit::oku(&s["entry"], klasorler),
            tarih: t.to_rfc3339_opts(SecondsFormat::Millis, true),
            sira: s["previousIndex"].as_i64().unwrap_or(0).max(0) as usize,
        });
        if c.len() >= COP_SINIRI {
            break;
        }
    }
    c
}
pub fn cop_json(c: &[Silinen]) -> Value {
    c.iter().map(|s| json!({ "entry": s.kayit.json(), "deletedAt": s.tarih, "previousIndex": s.sira })).collect()
}

fn sayi(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str()?.trim().parse().ok()).filter(|x| *x != 0.0)
}
impl Ayar {
    pub fn oku(v: &Value) -> Self {
        Ayar {
            kilit_dk: sayi(&v["autoLockMinutes"]).unwrap_or(5.0).clamp(1.0, 120.0),
            pano_sn: sayi(&v["clipboardClearSeconds"]).unwrap_or(30.0).clamp(5.0, 180.0),
            tr: v["language"] == "tr",
            yazma_ms: sayi(&v["autotypeDelayMs"]).map(|x| x as u32).filter(|x| [250, 500, 1000, 2000].contains(x)).unwrap_or(500),
            yazma_enter: v["autotypePressEnter"].as_bool().unwrap_or(false),
        }
    }
    fn json(&self) -> Value {
        // Tam sayılar JSON'da "5.0" değil "5" yazılsın.
        let s = |x: f64| if x.fract() == 0.0 { json!(x as i64) } else { json!(x) };
        json!({ "autoLockMinutes": s(self.kilit_dk), "clipboardClearSeconds": s(self.pano_sn),
                "language": if self.tr { "tr" } else { "en" }, "autotypeDelayMs": self.yazma_ms, "autotypePressEnter": self.yazma_enter })
    }
}

impl Veri {
    pub fn bos(tr: bool) -> Self {
        let mut v = Veri::oku(&json!({}));
        v.ayar.tr = tr;
        v
    }
    pub fn oku(v: &Value) -> Self {
        let an = simdi();
        let klasorler = klasorleri_oku(&v["folders"]);
        let idler = klasor_idleri(&klasorler);
        let mut c = Veri {
            kayitlar: dizi(&v["entries"]).iter().map(|k| Kayit::oku(k, &idler)).collect(),
            cop: copu_oku(&v["trash"], &idler),
            klasorler,
            ayar: Ayar::oku(&v["settings"]),
            olusma: metin_ya(&v["createdAt"], &an),
            degisme: metin_ya(&v["updatedAt"], &an),
        };
        c.copu_duzelt();
        c
    }
    pub fn copu_duzelt(&mut self) {
        let etkin: HashSet<&str> = self.kayitlar.iter().map(|k| k.id.as_str()).collect();
        self.cop.retain(|s| !etkin.contains(s.kayit.id.as_str()) && cop_tarihi(&s.tarih).is_some());
        self.cop.truncate(COP_SINIRI);
    }
    pub fn json(&self) -> Value {
        json!({ "schemaVersion": 2, "entries": self.kayitlar.iter().map(Kayit::json).collect::<Value>(),
                "folders": self.klasorler.iter().map(Klasor::json).collect::<Value>(), "trash": cop_json(&self.cop),
                "settings": self.ayar.json(), "createdAt": self.olusma, "updatedAt": self.degisme })
    }
    pub fn kayit(&self, id: &str) -> Option<&Kayit> {
        self.kayitlar.iter().find(|k| k.id == id)
    }
    pub fn klasor(&self, id: &str) -> Option<&Klasor> {
        self.klasorler.iter().find(|k| k.id == id)
    }
}
