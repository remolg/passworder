//! Kasa işlemleri, uydurma verilerle.
use passworder::kasa::{Kasa, Ozet, sifre, veri::{Anahtar, Kayit, Veri}};
use serde_json::json;
use std::path::PathBuf;

fn yer(ad: &str) -> PathBuf {
    let k = std::env::temp_dir().join(format!("passworder-sinama-{}-{ad}", std::process::id()));
    let _ = std::fs::remove_dir_all(&k);
    k
}
fn kayit(servis: &str, sifre: &str) -> Kayit {
    Kayit { servis: servis.into(), sifre: sifre.into(), ..Default::default() }
}

#[test]
fn kur_kilitle_ac() {
    let y = yer("ac");
    let mut k = Kasa::yeni(y.join("vault.enc.json"));
    assert_eq!(k.kur("kisa", true), Err("errors.masterPasswordTooShort"));
    k.kur("uydurma-ana-1", true).unwrap();
    assert_eq!(k.kur("uydurma-ana-1", true), Err("errors.vaultAlreadyExists"));
    let id = k.kaydet(Kayit { kisayol: ["ctrl+1".into(), "".into(), "".into(), "".into()], ..kayit(" Örnek ", "gizli-ş1") }).unwrap();
    let ham = std::fs::read_to_string(k.yol()).unwrap();
    assert!(!ham.contains("Örnek") && !ham.contains("gizli"));
    k.kilitle();
    assert_eq!(k.kaydet(kayit("A", "b")), Err("errors.vaultLocked"));
    assert_eq!(k.ac("yanlis-sifre"), Err("errors.masterPasswordInvalid"));
    k.ac("uydurma-ana-1").unwrap();
    let v = k.veri().unwrap();
    assert!(v.ayar.tr);
    assert_eq!((v.kayitlar[0].servis.as_str(), v.kayitlar[0].kisayol[0].as_str()), ("Örnek", "Control+1"));
    // Şifre değişince geçmişe girer; aynı kısayol ikinci kayda verilemez ve kayıt eklenmez.
    let mut d = v.kayitlar[0].clone();
    d.sifre = "yeni-sifre".into();
    k.kaydet(d).unwrap();
    assert_eq!(k.veri().unwrap().kayit(&id).unwrap().gecmis[0].sifre, "gizli-ş1");
    let cakisan = Kayit { kisayol: ["Control+1".into(), "".into(), "".into(), "".into()], ..kayit("B", "x") };
    assert_eq!(k.kaydet(cakisan.clone()), Err("errors.shortcutDuplicate"));
    assert_eq!(k.veri().unwrap().kayitlar.len(), 1);
    // Çöpe at, kısayolunu başkasına ver, geri al: kısayolsuz döner.
    k.sil(&id).unwrap();
    k.kaydet(cakisan).unwrap();
    k.geri_al(&id).unwrap();
    let v = k.veri().unwrap();
    assert_eq!((v.kayitlar[0].id.as_str(), v.kayitlar[0].kisayol[0].as_str(), v.cop.len()), (id.as_str(), "", 0));
    // Ana şifre değişince eskisi açmaz.
    assert_eq!(k.ana_sifre_degistir("yanlis-olan", "uydurma-ana-2"), Err("errors.masterPasswordInvalid"));
    k.ana_sifre_degistir("uydurma-ana-1", "uydurma-ana-2").unwrap();
    k.kilitle();
    assert!(k.ac("uydurma-ana-1").is_err());
    k.ac("uydurma-ana-2").unwrap();
    let _ = std::fs::remove_dir_all(y);
}

/// Not ve anahtar kaydı şifre istemez, dışa aktarılıp geri alınır; şifre kaydının biçimi değişmez.
#[test]
fn sifresiz_not() {
    let y = yer("not");
    let mut k = Kasa::yeni(y.join("vault.enc.json"));
    k.kur("uydurma-ana-1", true).unwrap();
    assert_eq!(k.kaydet(kayit("Şifresiz", "")), Err("errors.entryPasswordRequired"));
    let a = |ad: &str, deger: &str| Anahtar { ad: ad.into(), deger: deger.into() };
    let not = Kayit { notlu: true, notlar: "satır 1\nsatır 2".into(), anahtarlar: vec![a(" Mağaza ", " 123 "), a("", " "), a("Gizli", "abc")], ..kayit("Ödeme", "") };
    assert_eq!(k.kaydet(Kayit { servis: " ".into(), ..not.clone() }), Err("errors.noteTitleRequired"));
    let id = k.kaydet(not).unwrap();
    k.kaydet(kayit("Site", "x")).unwrap();
    k.yildizla(&id).unwrap();
    k.kilitle();
    k.ac("uydurma-ana-1").unwrap();
    let v = k.veri().unwrap().clone();
    let n = v.kayit(&id).unwrap();
    assert_eq!((n.notlu, n.yildiz, n.notlar.as_str()), (true, true, "satır 1\nsatır 2"));
    assert_eq!(n.anahtarlar, [a("Mağaza", "123"), a("Gizli", "abc")]);
    let site = v.kayitlar.iter().find(|x| x.servis == "Site").unwrap().json();
    assert!(site.get("kind").is_none() && site.get("secrets").is_none());
    // Şifresi olmayan not, zayıf ya da yinelenen şifre sayılmaz
    let bos = |s: &str| Kayit { notlu: true, ..kayit(s, "") };
    assert_eq!(passworder::kasa::uret::denetle(&[bos("A"), bos("B")]), (vec![], vec![]));
    let d = y.join("disa.json");
    k.disa_aktar(&d, "dosya-sifresi", "uydurma-ana-1").unwrap();
    let mut b = Kasa::yeni(y.join("b.json"));
    b.kur("uydurma-ana-3", false).unwrap();
    assert_eq!(b.ice_aktar(&d, "dosya-sifresi", "uydurma-ana-3").unwrap().eklenen, 2);
    let g = b.veri().unwrap().kayit(&id).unwrap();
    assert_eq!((g.notlu, &g.anahtarlar), (true, &n.anahtarlar));
    let _ = std::fs::remove_dir_all(y);
}

#[test]
fn klasor_ve_aktarma() {
    let y = yer("aktar");
    let mut a = Kasa::yeni(y.join("a.json"));
    a.kur("uydurma-ana-1", false).unwrap();
    let f = a.klasor_ekle("İş", None).unwrap();
    assert_eq!(a.klasor_ekle(" iş ", None), Err("errors.folderNameDuplicate"));
    let bir = a.kaydet(Kayit { klasor: Some(f.clone()), ..kayit("Bir", "p1") }).unwrap();
    let iki = a.kaydet(kayit("İki", "p2")).unwrap();
    a.tasi(&bir, Some(&iki)).unwrap();
    assert_eq!(a.veri().unwrap().kayitlar[0].id, bir);
    let d = y.join("disa.json");
    assert_eq!(a.disa_aktar(&d, "kisa", "uydurma-ana-1"), Err("errors.exportPasswordTooShort"));
    assert_eq!(a.disa_aktar(&d, "dosya-sifresi", "yanlis-ana"), Err("errors.masterPasswordInvalid"));
    a.disa_aktar(&d, "dosya-sifresi", "uydurma-ana-1").unwrap();

    let mut b = Kasa::yeni(y.join("b.json"));
    b.kur("uydurma-ana-3", false).unwrap();
    let bf = b.klasor_ekle("iş", None).unwrap();
    assert_eq!(b.ice_aktar(&d, "yanlis-dosya", "uydurma-ana-3"), Err("errors.exportPasswordInvalid"));
    let o = b.ice_aktar(&d, "dosya-sifresi", "uydurma-ana-3").unwrap();
    assert_eq!(o, Ozet { eklenen: 2, ..Default::default() });
    assert_eq!(b.veri().unwrap().kayit(&bir).unwrap().klasor, Some(bf));
    assert_eq!(b.ice_aktar(&d, "dosya-sifresi", "uydurma-ana-3").unwrap().guncellenen, 2);

    a.klasor_sil(&f).unwrap();
    assert_eq!(a.veri().unwrap().kayit(&bir).unwrap().klasor, None);

    let c = y.join("chrome.csv");
    std::fs::write(&c, "name,url,username,password\nG,https://g.test,u,p\nG,https://g.test,u,p\n").unwrap();
    let o = a.disaridan_aktar(&c, "uydurma-ana-1").unwrap();
    assert_eq!((o.eklenen, o.atlanan), (1, 1));
    let _ = std::fs::remove_dir_all(y);
}

/// Klasör içinde sıralama yalnız o klasörün yerlerini değiştirir.
#[test]
fn klasor_ici_sira() {
    let y = yer("sira");
    let mut k = Kasa::yeni(y.join("vault.enc.json"));
    k.kur("uydurma-ana-1", true).unwrap();
    let f = k.klasor_ekle("İş", None).unwrap();
    for (ad, icinde) in [("d", true), ("c", false), ("b", true), ("x", false), ("a", true)] {
        k.kaydet(Kayit { klasor: icinde.then(|| f.clone()), ..kayit(ad, "s") }).unwrap();
    }
    let sira = |k: &Kasa| k.veri().unwrap().kayitlar.iter().map(|x| x.servis.as_str()).collect::<String>();
    let id = |k: &Kasa, ad: &str| k.veri().unwrap().kayitlar.iter().find(|x| x.servis == ad).unwrap().id.clone();
    assert_eq!(sira(&k), "axbcd");
    let (a, b, d) = (id(&k, "a"), id(&k, "b"), id(&k, "d"));
    k.klasor_ici_tasi(&d, Some(&a)).unwrap();
    assert_eq!(sira(&k), "dxacb");
    k.klasor_ici_tasi(&d, None).unwrap();
    assert_eq!(sira(&k), "axbcd");
    k.klasor_ici_tasi(&a, Some(&d)).unwrap();
    assert_eq!(sira(&k), "bxacd");
    assert!(k.klasor_ici_tasi("yok", Some(&b)).is_err());
    let _ = std::fs::remove_dir_all(y);
}

/// Çöpten dönen kayıt eski yerine gelir, silinmiş klasörünü bırakır; süresi dolan kayıt tutulmaz.
#[test]
fn cop_kutusu() {
    let y = yer("cop");
    let mut k = Kasa::yeni(y.join("vault.enc.json"));
    k.kur("uydurma-ana-1", true).unwrap();
    let f = k.klasor_ekle("Geçici", None).unwrap();
    let c = k.kaydet(kayit("c", "s")).unwrap();
    let b = k.kaydet(Kayit { klasor: Some(f.clone()), ..kayit("b", "s") }).unwrap();
    let a = k.kaydet(kayit("a", "s")).unwrap();
    k.sil(&b).unwrap();
    k.klasor_sil(&f).unwrap();
    k.geri_al(&b).unwrap();
    let v = k.veri().unwrap();
    assert_eq!((v.kayitlar[1].id.as_str(), v.kayitlar[1].klasor.is_none(), v.cop.len()), (b.as_str(), true, 0));
    for id in [&a, &b, &c] {
        k.sil(id).unwrap();
    }
    k.copten_sil(&a).unwrap();
    assert!(k.geri_al(&a).is_err());
    assert_eq!(k.veri().unwrap().cop.len(), 2);
    k.copu_bosalt().unwrap();
    k.kilitle();
    k.ac("uydurma-ana-1").unwrap();
    assert!(k.veri().unwrap().cop.is_empty() && k.veri().unwrap().kayitlar.is_empty());
    let silinen = |id: &str, gun: i64| json!({"entry": {"id": id, "service": id, "password": "s"}, "deletedAt": (chrono::Utc::now() - chrono::Duration::days(gun)).to_rfc3339(), "previousIndex": 0});
    let v = Veri::oku(&json!({"entries": [], "folders": [], "trash": [silinen("yeni", 29), silinen("eski", 31)]}));
    assert_eq!(v.cop.iter().map(|s| s.kayit.id.as_str()).collect::<Vec<_>>(), ["yeni"]);
    let _ = std::fs::remove_dir_all(y);
}

#[test]
fn sinirlar_ve_sifresiz_yedek() {
    let y = yer("sinir");
    let mut k = Kasa::yeni(y.join("vault.enc.json"));
    k.kur("uydurma-ana-1", true).unwrap();
    let id = k.kaydet(kayit("A", "s0")).unwrap();
    for i in 1..=25 {
        k.kaydet(Kayit { id: id.clone(), ..kayit("A", &format!("s{i}")) }).unwrap();
    }
    let g = &k.veri().unwrap().kayitlar[0].gecmis;
    assert_eq!((g.len(), g[0].sifre.as_str(), g[19].sifre.as_str()), (20, "s24", "s5"));
    assert!(k.kaydet(Kayit { totp: "geçersiz!".into(), ..kayit("B", "s") }).is_err());
    assert_eq!(k.veri().unwrap().kayitlar.len(), 1);
    // Eski sürümün şifresiz yedeği alınır ve şifresiz olduğu bildirilir
    let d = y.join("eski.json");
    std::fs::write(&d, json!({"type": "passworder.entries.export", "version": 1, "entries": [{"id": "e1", "service": "Eski", "password": "p"}], "folders": []}).to_string()).unwrap();
    let o = k.ice_aktar(&d, "", "uydurma-ana-1").unwrap();
    assert_eq!((o.eklenen, o.sifresiz), (1, true));
    // Zayıflatılmış anahtar üretimi kabul edilmez
    let kdf = |cost: u64, tuz: usize| json!({"algorithm": "scrypt", "saltB64": base64::Engine::encode(&base64::engine::general_purpose::STANDARD, vec![7u8; tuz]), "cost": cost, "blockSize": 8, "parallelization": 1, "keyLength": 32});
    assert!(sifre::kdf_gecerli(&kdf(16384, 16)));
    assert!(!sifre::kdf_gecerli(&kdf(1024, 16)) && !sifre::kdf_gecerli(&kdf(16384, 8)));
    let _ = std::fs::remove_dir_all(y);
}
