//! Pencere ve oluşturucu tercihleri. Kasadan ayrı, şifresiz dosyada durur; içinde gizli bilgi yoktur.
use crate::kasa::uret::Secenek;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// Dosyadaki köşe adları; sırası `Tercih::kose` numarasıdır.
const KOSELER: [&str; 9] =
    ["top-left", "top-center", "top-right", "center-left", "center", "center-right", "bottom-left", "bottom-center", "bottom-right"];

pub struct Tercih {
    yol: PathBuf,
    /// Küçük pencerenin yaslandığı köşe (0–8, sol üstten sağ alta); `None` elle taşınmış demek.
    pub kose: Option<u8>,
    /// Elle taşınan küçük pencerenin çalışma alanı içindeki yeri (0–1).
    pub yer: (f32, f32),
    pub kilitli: bool,
    pub goster: String,
    pub acilista: bool,
    /// Geliştirici Modu: açıkken pencerenin ekran görüntüsü alınabilir. Baştan kapalıdır.
    pub gelistirici: bool,
    pub tr: bool,
    pub uret: Secenek,
    pub masaustu: bool,
    pub kapli: bool,
    pub boyut: (f32, f32),
    pub konum: Option<(f32, f32)>,
}

impl Tercih {
    pub fn oku(klasor: &Path) -> Self {
        let yol = klasor.join("window-preferences.json");
        let v: Value = std::fs::read(&yol).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
        let evet = |k: &str, yoksa: bool| v[k].as_bool().unwrap_or(yoksa);
        let sayi = |x: &Value| x.as_f64().map(|n| n as f32).filter(|n| n.is_finite());
        let g = &v["generatorOptions"];
        let kume = ["uppercase", "lowercase", "numbers", "symbols"].map(|k| g[k].as_bool().unwrap_or(true));
        Self {
            kose: if v["windowAnchor"].is_null() && v["windowCustomX"].is_number() { None } else { {
                // 0.3.0 öncesi denemelerde sayı yazılıyordu
                let a = &v["windowAnchor"];
                let ad = a.as_str().and_then(|s| KOSELER.iter().position(|k| *k == s)).map(|n| n as u64);
                Some(ad.or(a.as_u64()).filter(|n| *n < 9).unwrap_or(8) as u8)
            } },
            yer: (sayi(&v["windowCustomX"]).unwrap_or(1.0).clamp(0.0, 1.0), sayi(&v["windowCustomY"]).unwrap_or(1.0).clamp(0.0, 1.0)),
            kilitli: evet("windowLocked", false),
            goster: v["showShortcut"].as_str().and_then(crate::kasa::kisayol::coz).unwrap_or_default(),
            acilista: evet("openAtLogin", false),
            gelistirici: evet("developerMode", false),
            tr: v["uiLanguage"].as_str() != Some("en"),
            uret: Secenek { uzunluk: g["length"].as_u64().unwrap_or(14).clamp(8, 48) as _, kume: if kume.contains(&true) { kume } else { [true; 4] } },
            masaustu: evet("desktopMode", false),
            kapli: evet("desktopMaximized", false),
            boyut: (sayi(&v["desktopWidth"]).unwrap_or(1100.0).clamp(640.0, 8000.0), sayi(&v["desktopHeight"]).unwrap_or(720.0).clamp(480.0, 8000.0)),
            konum: sayi(&v["desktopX"]).zip(sayi(&v["desktopY"])),
            yol,
        }
    }

    pub fn yaz(&self) -> bool {
        let v = json!({
            "windowAnchor": self.kose.map(|k| KOSELER[k as usize]), "windowCustomX": self.yer.0, "windowCustomY": self.yer.1, "windowLocked": self.kilitli,
            "showShortcut": self.goster, "openAtLogin": self.acilista, "developerMode": self.gelistirici, "uiLanguage": if self.tr { "tr" } else { "en" },
            "generatorOptions": {
                "length": self.uret.uzunluk, "uppercase": self.uret.kume[0], "lowercase": self.uret.kume[1],
                "numbers": self.uret.kume[2], "symbols": self.uret.kume[3],
            },
            "desktopMode": self.masaustu, "desktopMaximized": self.kapli, "desktopWidth": self.boyut.0, "desktopHeight": self.boyut.1,
            "desktopX": self.konum.map(|k| k.0), "desktopY": self.konum.map(|k| k.1),
        });
        let gecici = self.yol.with_extension("yeni");
        std::fs::write(&gecici, format!("{v:#}")).and_then(|_| std::fs::rename(&gecici, &self.yol)).is_ok()
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn eski_kose_adi_okunur() {
        let k = tempdir("kose");
        let dene = |metin: &str| {
            std::fs::write(k.join("window-preferences.json"), metin).unwrap();
            Tercih::oku(&k).kose
        };
        assert_eq!(dene(r#"{"windowAnchor":"top-left"}"#), Some(0));
        assert_eq!(dene(r#"{"windowAnchor":"center"}"#), Some(4));
        assert_eq!(dene(r#"{"windowAnchor":2}"#), Some(2));
        assert_eq!(dene(r#"{"windowAnchor":"yok"}"#), Some(8));
        assert_eq!(dene(r#"{"windowAnchor":null,"windowCustomX":0.3}"#), None);
        let mut t = Tercih::oku(&k);
        t.kose = Some(5);
        assert!(t.yaz());
        assert_eq!(Tercih::oku(&k).kose, Some(5));
        assert!(std::fs::read_to_string(k.join("window-preferences.json")).unwrap().contains("center-right"));
        std::fs::remove_dir_all(&k).unwrap();
    }

    fn tempdir(ad: &str) -> PathBuf {
        let k = std::env::temp_dir().join(format!("passworder-{ad}-{}", std::process::id()));
        std::fs::create_dir_all(&k).unwrap();
        k
    }
}
