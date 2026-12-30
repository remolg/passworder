//! Eski (Electron) Passworder ile dosya uyumu. `tests/veri` eski sürümün yazdığı uydurma kasadır.
//! `UYUM_CIKTI` klasörü verilirse Rust'ın yazdığı dosyalar oraya konur ve eski sürümle açılıp bakılabilir.
use passworder::kasa::Kasa;
use std::path::{Path, PathBuf};

const ANA: &str = "uydurma-ana-şifre";
const DOSYA: &str = "uydurma-dosya-şifresi";

fn denetle(k: &Kasa) {
    let v = k.veri().unwrap();
    let e = &v.kayitlar[0];
    assert_eq!((v.kayitlar.len(), v.klasorler[0].ad.as_str(), v.klasorler[0].logo.as_deref()), (1, "İş", Some("github")));
    assert_eq!((e.servis.as_str(), e.kullanici.as_str(), e.sifre.as_str()), ("Uydurma Site", "ayşe@ornek.test", "Yeni-Şifre-2"));
    assert_eq!((e.notlar.as_str(), e.yildiz, e.totp.as_str()), ("satır 1\nsatır 2 🙂", true, "JBSWY3DPEHPK3PXP"));
    assert_eq!(e.etiketler, ["iş", "özel"]);
    assert_eq!(e.klasor.as_ref(), Some(&v.klasorler[0].id));
    assert_eq!(e.kisayol, ["Control+Alt+1", "F9", "", "Control+Alt+Y"]);
    assert_eq!(e.gecmis[0].sifre, "Şifre-ı-1");
}

#[test]
fn eski_kasa_acilir_ve_geri_yazilir() {
    let veri = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/veri");
    let gecici = std::env::temp_dir().join(format!("passworder-uyum-{}", std::process::id()));
    let cikti = std::env::var_os("UYUM_CIKTI").map_or(gecici.clone(), PathBuf::from);
    std::fs::create_dir_all(&cikti).unwrap();
    let yol = cikti.join("rust-kasa.json");
    std::fs::copy(veri.join("eski-kasa.json"), &yol).unwrap();
    let mut k = Kasa::yeni(yol);
    k.ac(ANA).unwrap();
    denetle(&k);
    let a = k.veri().unwrap().ayar;
    assert_eq!((a.kilit_dk, a.pano_sn, a.tr, a.yazma_ms, a.yazma_enter), (12.0, 45.0, true, 1000, true));
    // Ana şifre aynı kalsa da anahtar yenilenir; bütün dosyayı Rust yazmış olur.
    k.ana_sifre_degistir(ANA, ANA).unwrap();
    k.disa_aktar(&cikti.join("rust-aktarim.json"), DOSYA, ANA).unwrap();
    k.kilitle();
    k.ac(ANA).unwrap();
    denetle(&k);

    let mut b = Kasa::yeni(gecici.join("bos.json"));
    b.kur("uydurma-ana-2", true).unwrap();
    let o = b.ice_aktar(&veri.join("eski-aktarim.json"), DOSYA, "uydurma-ana-2").unwrap();
    assert_eq!((o.eklenen, o.klasor, o.sifresiz), (1, 1, false));
    denetle(&b);
    let _ = std::fs::remove_dir_all(gecici);
}
