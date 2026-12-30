//! Kasa: açma, kilitleme ve kayıtlar üzerindeki bütün işlemler.
//! Her değişiklik önce dosyaya yazılır; yazılamazsa ekrandaki veriler de değişmez.
pub mod ice;
pub mod kisayol;
pub mod sifre;
pub mod totp;
pub mod uret;
pub mod veri;

use serde_json::{Value, json};
use sifre::Anahtar;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::{fs, io::Write as _};
use veri::{Ayar, Kayit, Klasor, Silinen, Veri, dolu, kucuk, simdi};

/// Hatalar çeviri anahtarıdır ("errors.vaultLocked" gibi).
pub type Sonuc<T> = Result<T, &'static str>;
const BILINMEYEN: &str = "errors.unexpected";
const TUR: &str = "passworder.entries.export";
const EN_AZ: usize = 8;

struct Oturum {
    anahtar: Anahtar,
    veri: Veri,
}
pub struct Kasa {
    yol: PathBuf,
    oturum: Option<Oturum>,
}

#[derive(Default, Debug, PartialEq)]
pub struct Ozet {
    pub eklenen: usize,
    pub guncellenen: usize,
    pub klasor: usize,
    pub atlanan: usize,
    pub sifresiz: bool,
}

fn json_oku(yol: &Path) -> Sonuc<Value> {
    let b = fs::read(yol).map_err(|_| BILINMEYEN)?;
    serde_json::from_slice(&b).map_err(|_| BILINMEYEN)
}

/// Yarım dosya kalmasın: yanına yazılır, diske işlenir, sonra yerine geçer.
fn json_yaz(yol: &Path, v: &Value) -> Sonuc<()> {
    let yaz = || -> std::io::Result<()> {
        if let Some(k) = yol.parent() {
            fs::create_dir_all(k)?;
        }
        let gecici = yol.with_extension("json.tmp");
        let mut d = fs::File::create(&gecici)?;
        d.write_all(serde_json::to_string_pretty(v)?.as_bytes())?;
        d.sync_all()?;
        drop(d);
        fs::rename(&gecici, yol)
    };
    yaz().map_err(|_| BILINMEYEN)
}

fn sifre_uygun(s: &str) -> Sonuc<()> {
    if s.trim().encode_utf16().count() < EN_AZ { Err("errors.masterPasswordTooShort") } else { Ok(()) }
}

fn cakisma_yok(k: &[Kayit]) -> Sonuc<()> {
    let mut g = HashSet::new();
    let tek = k.iter().flat_map(|k| &k.kisayol).filter(|s| !s.is_empty()).all(|s| g.insert(s));
    if tek { Ok(()) } else { Err("errors.shortcutDuplicate") }
}

/// Sürükleyerek sıralama: `id`, `once` kaydının önüne (None ise sona) geçer.
fn tasi<T>(liste: &mut Vec<T>, kimlik: impl Fn(&T) -> &str, id: &str, once: Option<&str>) -> Sonuc<()> {
    let i = liste.iter().position(|x| kimlik(x) == id).ok_or(BILINMEYEN)?;
    let x = liste.remove(i);
    let y = once.and_then(|o| liste.iter().position(|x| kimlik(x) == o)).unwrap_or(liste.len());
    liste.insert(y, x);
    Ok(())
}

impl Kasa {
    pub fn yeni(yol: PathBuf) -> Self {
        Kasa { yol, oturum: None }
    }
    pub fn yol(&self) -> &Path {
        &self.yol
    }
    pub fn var_mi(&self) -> bool {
        self.yol.exists()
    }
    pub fn acik_mi(&self) -> bool {
        self.oturum.is_some()
    }
    pub fn veri(&self) -> Option<&Veri> {
        self.oturum.as_ref().map(|o| &o.veri)
    }
    pub fn kilitle(&mut self) {
        self.oturum = None;
    }

    pub fn kur(&mut self, ana: &str, tr: bool) -> Sonuc<()> {
        if self.var_mi() {
            return Err("errors.vaultAlreadyExists");
        }
        sifre_uygun(ana)?;
        let kdf = sifre::yeni_kdf();
        let anahtar = sifre::anahtar_uret(ana, &kdf)?;
        let veri = Veri::bos(tr);
        self.dosyala(&anahtar, &veri, kdf)?;
        self.oturum = Some(Oturum { anahtar, veri });
        Ok(())
    }

    pub fn ac(&mut self, ana: &str) -> Sonuc<()> {
        let d = json_oku(&self.yol)?;
        let anahtar = self.anahtar_dogrula(&d, ana)?;
        let v = sifre::json_coz(&anahtar, &d["vault"]).ok_or("errors.masterPasswordInvalid")?;
        self.oturum = Some(Oturum { anahtar, veri: Veri::oku(&v) });
        Ok(())
    }

    fn anahtar_dogrula(&self, d: &Value, ana: &str) -> Sonuc<Anahtar> {
        let k = sifre::anahtar_uret(ana, &d["kdf"])?;
        if sifre::dogru_mu(&k, &d["verification"]) { Ok(k) } else { Err("errors.masterPasswordInvalid") }
    }
    /// Dışa ve içe aktarmadan önce ana şifre yeniden sorulur.
    pub fn ana_sifre_dogru(&self, ana: &str) -> Sonuc<()> {
        if ana.trim().is_empty() {
            return Err("errors.currentPasswordRequired");
        }
        self.anahtar_dogrula(&json_oku(&self.yol)?, ana).map(drop)
    }

    fn dosyala(&self, k: &Anahtar, v: &Veri, kdf: Value) -> Sonuc<()> {
        json_yaz(&self.yol, &json!({ "version": 1, "kdf": kdf, "cipher": "aes-256-gcm", "verification": sifre::dogrulama(k)?,
            "vault": sifre::json_sifrele(k, &v.json())?, "updatedAt": v.degisme }))
    }

    /// Değişikliği kopyada yapar, kaydeder; ikisi de başarılıysa geçerli olur.
    fn degistir<T>(&mut self, is: impl FnOnce(&mut Veri) -> Sonuc<T>) -> Sonuc<T> {
        let o = self.oturum.as_mut().ok_or("errors.vaultLocked")?;
        let mut v = o.veri.clone();
        let c = is(&mut v)?;
        v.copu_duzelt();
        v.degisme = simdi();
        let mut d = json_oku(&self.yol)?;
        d["vault"] = sifre::json_sifrele(&o.anahtar, &v.json())?;
        d["updatedAt"] = json!(v.degisme);
        json_yaz(&self.yol, &d)?;
        o.veri = v;
        Ok(c)
    }

    /// Yeni kaydı ekler ya da (kimliği varsa) günceller; kaydın kimliğini döner.
    pub fn kaydet(&mut self, mut k: Kayit) -> Sonuc<String> {
        if k.servis.trim().is_empty() {
            return Err(if k.notlu { "errors.noteTitleRequired" } else { "errors.entryServiceRequired" });
        }
        if k.sifre.is_empty() && !k.notlu {
            return Err("errors.entryPasswordRequired");
        }
        for s in &mut k.kisayol {
            *s = kisayol::coz(s).ok_or("errors.shortcutInvalid")?;
        }
        k.totp = totp::anahtar(&k.totp)?;
        for a in [&mut k.servis, &mut k.kullanici, &mut k.url, &mut k.notlar] {
            *a = a.trim().to_string();
        }
        k.anahtarlar = veri::anahtarlar(k.anahtarlar.into_iter());
        k.etiketler = veri::etiketler(k.etiketler.iter().map(String::as_str));
        k.ozel_logo = k.ozel_logo.as_deref().and_then(veri::ozel_logo);
        self.degistir(|v| {
            if k.klasor.as_ref().is_some_and(|f| v.klasor(f).is_none()) {
                return Err("errors.folderNotFound");
            }
            k.degisme = simdi();
            if k.id.is_empty() {
                k.id = sifre::uuid();
                k.olusma = k.degisme.clone();
                v.kayitlar.insert(0, k.clone());
            } else {
                let i = v.kayitlar.iter().position(|x| x.id == k.id).ok_or("errors.entryNotFoundUpdate")?;
                let eski = &v.kayitlar[i];
                k.gecmis = eski.gecmis.clone();
                k.olusma = eski.olusma.clone();
                if eski.sifre != k.sifre {
                    k.gecmise_ekle(&eski.sifre.clone(), &k.degisme.clone());
                }
                v.kayitlar[i] = k.clone();
            }
            cakisma_yok(&v.kayitlar)?;
            Ok(k.id)
        })
    }
    pub fn yildizla(&mut self, id: &str) -> Sonuc<()> {
        let mut k = self.veri().and_then(|v| v.kayit(id)).ok_or("errors.entryNotFoundUpdate")?.clone();
        k.yildiz = !k.yildiz;
        self.kaydet(k).map(drop)
    }
    pub fn tasi(&mut self, id: &str, once: Option<&str>) -> Sonuc<()> {
        self.degistir(|v| tasi(&mut v.kayitlar, |k| &k.id, id, once))
    }
    /// Klasörün içinde sıralar: kayıtlar kasa listesinde yine klasörün eski yerlerini paylaşır, başka kayıt oynamaz.
    pub fn klasor_ici_tasi(&mut self, id: &str, once: Option<&str>) -> Sonuc<()> {
        self.degistir(|v| {
            let f = v.kayit(id).ok_or(BILINMEYEN)?.klasor.clone();
            let yerler: Vec<usize> = (0..v.kayitlar.len()).filter(|i| v.kayitlar[*i].klasor == f).collect();
            let mut c: Vec<Kayit> = yerler.iter().map(|i| v.kayitlar[*i].clone()).collect();
            tasi(&mut c, |k| &k.id, id, once)?;
            for (i, k) in yerler.into_iter().zip(c) {
                v.kayitlar[i] = k;
            }
            Ok(())
        })
    }
    pub fn klasore_koy(&mut self, id: &str, klasor: Option<String>) -> Sonuc<()> {
        let mut k = self.veri().and_then(|v| v.kayit(id)).ok_or("errors.entryNotFoundUpdate")?.clone();
        k.klasor = klasor;
        self.kaydet(k).map(drop)
    }

    pub fn sil(&mut self, id: &str) -> Sonuc<()> {
        self.degistir(|v| {
            let i = v.kayitlar.iter().position(|k| k.id == id).ok_or("errors.entryNotFoundDelete")?;
            let kayit = v.kayitlar.remove(i);
            v.cop.insert(0, Silinen { kayit, tarih: simdi(), sira: i });
            Ok(())
        })
    }
    pub fn geri_al(&mut self, id: &str) -> Sonuc<()> {
        self.degistir(|v| {
            let i = v.cop.iter().position(|s| s.kayit.id == id).ok_or("errors.entryNotFoundDelete")?;
            let mut s = v.cop.remove(i);
            // Klasörü silinmişse klasörsüz, kısayolu başkasına verilmişse kısayolsuz döner.
            s.kayit.klasor = s.kayit.klasor.filter(|f| v.klasor(f).is_some());
            let dolu: HashSet<&String> = v.kayitlar.iter().flat_map(|k| &k.kisayol).collect();
            for x in &mut s.kayit.kisayol {
                if dolu.contains(x) {
                    x.clear();
                }
            }
            v.kayitlar.insert(s.sira.min(v.kayitlar.len()), s.kayit);
            Ok(())
        })
    }
    pub fn copten_sil(&mut self, id: &str) -> Sonuc<()> {
        self.degistir(|v| {
            v.cop.retain(|s| s.kayit.id != id);
            Ok(())
        })
    }
    pub fn copu_bosalt(&mut self) -> Sonuc<()> {
        self.degistir(|v| {
            v.cop.clear();
            Ok(())
        })
    }

    fn ad_uygun(v: &Veri, ad: &str, haric: &str) -> Sonuc<()> {
        if ad.trim().is_empty() {
            return Err("errors.folderNameRequired");
        }
        if v.klasorler.iter().any(|k| k.id != haric && kucuk(&k.ad) == kucuk(ad)) {
            return Err("errors.folderNameDuplicate");
        }
        Ok(())
    }
    pub fn klasor_ekle(&mut self, ad: &str, logo: Option<String>) -> Sonuc<String> {
        self.degistir(|v| {
            Self::ad_uygun(v, ad, "")?;
            let k = Klasor::yeni(ad, logo);
            let id = k.id.clone();
            v.klasorler.insert(0, k);
            Ok(id)
        })
    }
    pub fn klasor_duzenle(&mut self, id: &str, ad: &str, logo: Option<String>) -> Sonuc<()> {
        self.degistir(|v| {
            Self::ad_uygun(v, ad, id)?;
            let k = v.klasorler.iter_mut().find(|k| k.id == id).ok_or("errors.folderNotFound")?;
            (k.ad, k.logo, k.degisme) = (ad.trim().into(), logo, simdi());
            Ok(())
        })
    }
    pub fn klasor_sil(&mut self, id: &str) -> Sonuc<()> {
        self.degistir(|v| {
            let n = v.klasorler.len();
            v.klasorler.retain(|k| k.id != id);
            if v.klasorler.len() == n {
                return Err("errors.folderNotFound");
            }
            let an = simdi();
            for k in v.kayitlar.iter_mut().filter(|k| k.klasor.as_deref() == Some(id)) {
                (k.klasor, k.degisme) = (None, an.clone());
            }
            Ok(())
        })
    }
    pub fn klasor_tasi(&mut self, id: &str, once: Option<&str>) -> Sonuc<()> {
        self.degistir(|v| tasi(&mut v.klasorler, |k| &k.id, id, once))
    }

    pub fn ayarla(&mut self, a: Ayar) -> Sonuc<()> {
        self.degistir(|v| {
            v.ayar = a;
            Ok(())
        })
    }

    pub fn ana_sifre_degistir(&mut self, eski: &str, yeni: &str) -> Sonuc<()> {
        if eski.trim().is_empty() {
            return Err("errors.currentPasswordRequired");
        }
        if yeni.trim().is_empty() {
            return Err("errors.newMasterPasswordRequired");
        }
        sifre_uygun(yeni)?;
        self.ana_sifre_dogru(eski)?;
        let mut v = self.veri().ok_or("errors.vaultLocked")?.clone();
        v.degisme = simdi();
        let kdf = sifre::yeni_kdf();
        let k = sifre::anahtar_uret(yeni, &kdf)?;
        self.dosyala(&k, &v, kdf)?;
        self.oturum = Some(Oturum { anahtar: k, veri: v });
        Ok(())
    }

    pub fn disa_aktar(&self, dosya: &Path, dosya_sifresi: &str, ana: &str) -> Sonuc<()> {
        self.ana_sifre_dogru(ana)?;
        let v = self.veri().ok_or("errors.vaultLocked")?;
        if dosya_sifresi.trim().is_empty() {
            return Err("errors.exportPasswordRequired");
        }
        if dosya_sifresi.encode_utf16().count() < EN_AZ {
            return Err("errors.exportPasswordTooShort");
        }
        let kdf = sifre::yeni_kdf();
        let k = sifre::anahtar_uret(dosya_sifresi, &kdf)?;
        let tum = v.json();
        let icerik = json!({ "folders": tum["folders"], "entries": tum["entries"], "trash": tum["trash"] });
        json_yaz(dosya, &json!({ "type": TUR, "version": 2, "app": "Passworder", "exportedAt": simdi(), "kdf": kdf,
            "cipher": "aes-256-gcm", "verification": sifre::dogrulama(&k)?, "payload": sifre::json_sifrele(&k, &icerik)? }))
    }

    fn dosya_oku(dosya: &Path) -> Sonuc<String> {
        if fs::metadata(dosya).map_err(|_| "errors.importFileInvalid")?.len() > ice::DOSYA_SINIRI {
            return Err("errors.importTooLarge");
        }
        fs::read_to_string(dosya).map_err(|_| "errors.importFileInvalid")
    }

    /// Passworder'ın kendi dışa aktarma dosyası.
    pub fn ice_aktar(&mut self, dosya: &Path, dosya_sifresi: &str, ana: &str) -> Sonuc<Ozet> {
        const GECERSIZ: &str = "errors.importFileInvalid";
        self.ana_sifre_dogru(ana)?;
        let d: Value = serde_json::from_str(&Self::dosya_oku(dosya)?).map_err(|_| GECERSIZ)?;
        if d["type"] != TUR {
            return Err(GECERSIZ);
        }
        let (gelen, sifresiz) = match d["version"].as_u64() {
            Some(1) => (d, true),
            Some(2) => {
                if dosya_sifresi.trim().is_empty() {
                    return Err("errors.exportPasswordRequired");
                }
                if !sifre::kdf_gecerli(&d["kdf"]) || d["cipher"] != "aes-256-gcm" || !d["payload"].is_object() {
                    return Err(GECERSIZ);
                }
                let k = sifre::anahtar_uret(dosya_sifresi, &d["kdf"])?;
                if !sifre::dogru_mu(&k, &d["verification"]) {
                    return Err("errors.exportPasswordInvalid");
                }
                (sifre::json_coz(&k, &d["payload"]).ok_or("errors.exportPasswordInvalid")?, false)
            }
            _ => return Err(GECERSIZ),
        };
        let klasorler = veri::klasorleri_oku(&gelen["folders"]);
        let idler = veri::klasor_idleri(&klasorler);
        let ham = gelen["entries"].as_array().ok_or(GECERSIZ)?;
        let mut kayitlar: Vec<Kayit> = ham.iter().map(|k| Kayit::oku(k, &idler)).collect();
        for k in &mut kayitlar {
            k.servis = dolu(&k.servis).ok_or(GECERSIZ)?;
            if k.sifre.is_empty() && !k.notlu {
                return Err(GECERSIZ);
            }
        }
        let cop = veri::copu_oku(&gelen["trash"], &idler);
        self.degistir(|v| {
            let mut o = Ozet { sifresiz, ..Default::default() };
            let mut esle: HashMap<String, String> = HashMap::new();
            for f in klasorler {
                let id = f.id.clone();
                if let Some(ayni) = v.klasorler.iter().find(|k| k.id != id && kucuk(&k.ad) == kucuk(&f.ad)) {
                    esle.insert(id, ayni.id.clone());
                    continue;
                }
                match v.klasorler.iter_mut().find(|k| k.id == id) {
                    Some(k) => *k = f,
                    None => {
                        v.klasorler.push(f);
                        o.klasor += 1;
                    }
                }
                esle.insert(id.clone(), id);
            }
            for mut k in kayitlar {
                k.klasor = k.klasor.and_then(|f| esle.get(&f).cloned());
                match v.kayitlar.iter_mut().find(|x| x.id == k.id) {
                    Some(x) => {
                        *x = k;
                        o.guncellenen += 1;
                    }
                    None => {
                        v.kayitlar.push(k);
                        o.eklenen += 1;
                    }
                }
            }
            cakisma_yok(&v.kayitlar)?;
            for mut s in cop {
                if v.cop.iter().all(|x| x.kayit.id != s.kayit.id) {
                    s.kayit.klasor = s.kayit.klasor.and_then(|f| esle.get(&f).cloned());
                    v.cop.push(s);
                }
            }
            Ok(o)
        })
    }

    /// Bitwarden, Chrome ya da KeePass dosyası.
    pub fn disaridan_aktar(&mut self, dosya: &Path, ana: &str) -> Sonuc<Ozet> {
        self.ana_sifre_dogru(ana)?;
        let ad = dosya.file_name().unwrap_or_default().to_string_lossy();
        let (klasorler, kayitlar) = ice::oku(&Self::dosya_oku(dosya)?, &ad)?;
        self.degistir(|v| {
            let mut o = Ozet::default();
            let mut esle: HashMap<String, String> = HashMap::new();
            for (id, ad) in klasorler {
                let yeri = v.klasorler.iter().find(|k| kucuk(&k.ad) == kucuk(&ad)).map(|k| k.id.clone());
                let yeri = yeri.unwrap_or_else(|| {
                    let k = Klasor::yeni(&ad, None);
                    let yeni = k.id.clone();
                    v.klasorler.push(k);
                    o.klasor += 1;
                    yeni
                });
                esle.insert(id, yeri);
            }
            let iz = |k: &Kayit| [k.servis.clone(), k.kullanici.clone(), k.url.clone(), k.sifre.clone()];
            let mut var: HashSet<_> = v.kayitlar.iter().map(iz).collect();
            for mut k in kayitlar {
                if !var.insert(iz(&k)) {
                    o.atlanan += 1;
                    continue;
                }
                k.id = sifre::uuid();
                k.klasor = k.klasor.and_then(|f| esle.get(&f).cloned());
                k.totp = totp::anahtar(&k.totp).unwrap_or_default();
                k.olusma = simdi();
                k.degisme = k.olusma.clone();
                v.kayitlar.push(k);
                o.eklenen += 1;
            }
            Ok(o)
        })
    }
}
