//! Ekranların istediği işler tek yerden yapılır: geçişler, kopyalama, kaydetme, kısayollar, sistem olayları.
use super::*;
use crate::kasa::{kisayol, uret, veri::Kayit};
use crate::sistem::{self, Olay, Secim};

/// Gidilecek yer. Hepsi `git` üzerinden geçer ki kaydedilmemiş değişiklik kaybolmasın.
#[derive(Clone, Debug, PartialEq)]
pub enum Hedef {
    Kayit(String),
    /// Yeni kayıt; klasör içinden açıldıysa o klasör seçili gelir.
    Yeni(Option<String>),
    Kapat,
    Bolum(Bolum),
    Klasor(Option<String>),
    Cop(bool),
}

pub enum Eylem {
    Git(Hedef),
    /// Değer ve hangi düğmenin "kopyalandı" göstereceği.
    Kopyala(String, String),
    Tasi(String, Option<String>),
    KlasorIciTasi(String, Option<String>),
    KlasorTasi(String, Option<String>),
    Yildizla(String),
    Kaydet,
    FormaUret,
    /// Üretilen şifreyi yeni kayda koyar.
    Kullan(String),
    LogoDosya,
    QrPano,
    QrDosya,
    UrlAc(String),
    GeriAl(String),
    Ac(Pencere),
    Hata(&'static str),
}

const KOPYA: Duration = Duration::from_millis(900);

impl Uygulama {
    pub(super) fn yap(&mut self, ctx: &Context, e: Option<Eylem>) {
        let Some(e) = e else { return };
        match e {
            Eylem::Git(h) => self.git(ctx, h),
            Eylem::Kopyala(d, iz) => self.kopyala(d, iz),
            Eylem::Tasi(id, once) => {
                let s = self.kasa.tasi(&id, once.as_deref());
                self.yalniz_hata(s);
            }
            Eylem::KlasorIciTasi(id, once) => {
                let s = self.kasa.klasor_ici_tasi(&id, once.as_deref());
                self.yalniz_hata(s);
            }
            Eylem::KlasorTasi(id, once) => {
                let s = self.kasa.klasor_tasi(&id, once.as_deref());
                self.yalniz_hata(s);
            }
            Eylem::Yildizla(id) => {
                let s = self.kasa.yildizla(&id);
                if self.yalniz_hata(s) {
                    if let Some(f) = &mut self.form {
                        f.yildiz_kaydedildi();
                    }
                } else if let Some(f) = &mut self.form {
                    f.k.yildiz = !f.k.yildiz;
                }
            }
            // Üstte pencere açıkken Ctrl+S alttaki formu kaydetmesin
            Eylem::Kaydet => {
                if self.pencere.is_none() {
                    self.kaydet();
                }
            }
            Eylem::FormaUret => {
                let s = uret::uret(self.tercih.uret);
                if let Some(f) = self.acik_form() {
                    f.k.sifre = s;
                }
            }
            Eylem::Kullan(s) => {
                let f = self.ekle.get_or_insert_with(|| form::Form::yeni(None));
                (f.k.sifre, f.k.notlu) = (s, false);
                // Üreticiye dönülürse aynı şifre bir daha önerilmesin
                self.uretilen.clear();
                self.geri = Bolum::Uret;
                self.bolum = Bolum::Ekle;
            }
            Eylem::LogoDosya => sistem::dosya_sec(Secim::Logo),
            Eylem::QrDosya => sistem::dosya_sec(Secim::Qr),
            Eylem::QrPano => {
                let s = sistem::pano_resim().ok_or("errors.totpQrEmpty").and_then(sistem::kare_kod);
                self.qr_sonucu(s);
            }
            Eylem::UrlAc(u) => {
                if !sistem::url_ac(&u) {
                    self.hata("errors.urlUnsafe");
                }
            }
            Eylem::GeriAl(id) => {
                let s = self.kasa.geri_al(&id);
                self.sonuc(s, "notice.entryRestored");
            }
            Eylem::Ac(p) => self.pencere = Some(p),
            Eylem::Hata(h) => self.hata(h),
        }
    }
    fn yalniz_hata<T>(&mut self, s: Sonuc<T>) -> bool {
        s.map_err(|e| self.hata(e)).is_ok()
    }
    fn acik_form(&mut self) -> Option<&mut form::Form> {
        if self.bolum == Bolum::Ekle { self.ekle.as_mut() } else { self.form.as_mut() }
    }
    fn qr_sonucu(&mut self, s: Result<String, &'static str>) {
        match s {
            Ok(k) => {
                if let Some(f) = self.acik_form() {
                    f.k.totp = k;
                }
            }
            Err(e) => self.hata(e),
        }
    }

    /// Tek geçiş yolu: açık formda kaydedilmemiş değişiklik varsa önce sorar.
    pub(super) fn git(&mut self, ctx: &Context, h: Hedef) {
        let ayni = matches!(&h, Hedef::Kayit(id) if self.form.as_ref().is_some_and(|f| f.k.id == *id));
        if ayni {
            return;
        }
        // Yeni kaydın taslağı başka bölüme geçince durur; yalnız vazgeçilirken sorulur
        let yarim = if self.bolum == Bolum::Ekle { h == Hedef::Kapat && self.ekle.as_ref().is_some_and(form::Form::degisti) } else { self.form.as_ref().is_some_and(form::Form::degisti) };
        if yarim {
            self.pencere = Some(Pencere::Kaydedilmemis(h));
        } else {
            self.gec(ctx, h);
        }
    }
    /// Geçişin kendisi; açık formu bırakır.
    pub(super) fn gec(&mut self, ctx: &Context, h: Hedef) {
        self.form = None;
        match h {
            Hedef::Kayit(id) => {
                if self.bolum == Bolum::Ekle {
                    self.bolum = Bolum::Kasa;
                }
                self.form = self.kasa.veri().and_then(|v| v.kayit(&id)).map(form::Form::ac);
            }
            Hedef::Yeni(klasor) => {
                if self.bolum != Bolum::Ekle {
                    self.geri = self.bolum;
                }
                let f = self.ekle.get_or_insert_with(|| form::Form::yeni(None));
                if klasor.is_some() {
                    f.k.klasor = klasor;
                }
                self.bolum = Bolum::Ekle;
            }
            Hedef::Kapat => {
                if self.bolum == Bolum::Ekle {
                    self.ekle = None;
                    self.bolum = self.geri;
                }
            }
            Hedef::Bolum(b) => {
                if b == Bolum::Ekle {
                    self.ekle.get_or_insert_with(|| form::Form::yeni(None));
                    if self.bolum != Bolum::Ekle {
                        self.geri = self.bolum;
                    }
                }
                if self.bolum != b {
                    self.uretilen.clear();
                }
                self.arama_odak = matches!(b, Bolum::Kasa | Bolum::Klasor);
                self.bolum = b;
                self.klasor = None;
                self.cop = false;
            }
            Hedef::Klasor(k) => self.klasor = k,
            Hedef::Cop(acik) => {
                self.cop = acik;
                self.bolum = Bolum::Ayar;
            }
        }
        ctx.request_repaint();
    }

    pub(super) fn kaydet(&mut self) -> bool {
        let yeni = self.bolum == Bolum::Ekle;
        let Some(k) = self.acik_form().map(|f| f.kayit()) else { return false };
        // Pencereyi açan kısayol bir kayda da verilirse ikisinden biri çalışmaz
        if !self.tercih.goster.is_empty() && k.kisayol.iter().any(|s| kisayol::coz(s).as_ref() == Some(&self.tercih.goster)) {
            self.hata("errors.shortcutDuplicate");
            return false;
        }
        let id = match self.kasa.kaydet(k) {
            Ok(id) => id,
            Err(e) => {
                self.hata(e);
                return false;
            }
        };
        self.bildir(m(if yeni { "notice.entryCreated" } else { "notice.entryUpdated" }));
        if yeni {
            self.ekle = None;
            self.bolum = Bolum::Kasa;
        }
        // Geniş ekranda kayıt yan panelde açık kalır, küçükte listeye dönülür
        self.form = if self.genis { self.kasa.veri().and_then(|v| v.kayit(&id)).map(form::Form::ac) } else { None };
        true
    }

    pub(super) fn kopyala(&mut self, deger: String, iz: String) {
        if deger.is_empty() {
            return;
        }
        if deger.encode_utf16().count() > 100_000 || !sistem::pano_yaz(&deger) {
            self.hata("errors.unexpected");
            return;
        }
        let sn = self.veri().map_or(30.0, |v| v.ayar.pano_sn);
        self.pano = Some((deger.into(), Instant::now() + Duration::from_secs_f64(sn)));
        self.kopya = Some((iz, Instant::now() + KOPYA));
        self.bildir(m("notice.copiedToClipboard"));
    }

    // ---- Kısayollar ----

    /// Kaydın kısayolu: kullanıcı adı, şifre, doğrulama kodu ya da otomatik yazma.
    pub(super) fn kisayol_calistir(&mut self, sira: usize) {
        let Some((_, id, alan)) = self.kisayollar.get(sira).cloned() else { return };
        let Some(v) = self.kasa.veri() else { return };
        let Some(k) = v.kayit(&id) else { return };
        self.etkinlik = Instant::now();
        let (deger, iz) = match alan {
            0 => (k.kullanici.clone(), "ad"),
            1 => (k.sifre.clone(), "sifre"),
            2 => match crate::kasa::totp::kod(&k.totp, chrono::Utc::now().timestamp_millis()) {
                Some((kod, _)) => (kod, "totp"),
                None => return,
            },
            _ => {
                let (ad, sifre, a) = (k.kullanici.clone(), k.sifre.clone(), v.ayar);
                if sifre.is_empty() || self.yaziyor {
                    return;
                }
                if let Some(s) = &self.sistem {
                    if sistem::gorunur() && sistem::onde() {
                        sistem::gizle();
                    }
                    self.yaziyor = true;
                    s.otomatik_yaz(ad, sifre, Duration::from_millis(a.yazma_ms as u64), a.yazma_enter);
                }
                return;
            }
        };
        // Boş alan panodakini silmesin
        if !deger.is_empty() {
            self.kopyala(deger, format!("{id}:{iz}"));
        }
    }
    /// Kayıtların kısayollarını Windows'a bildirir; kilitliyken, klasör penceresinde ve kutuya kısayol yazılırken bırakır.
    fn kisayollari_esle(&mut self, ctx: &Context) {
        let yazilan: Option<u64> = ctx.data(|d| d.get_temp(form::yakalama_id()));
        let askida = matches!(self.pencere, Some(Pencere::Klasor { .. })) || yazilan.is_some_and(|k| ctx.cumulative_frame_nr() <= k + 1);
        let yeni: Vec<(String, String, usize)> = match self.kasa.veri() {
            Some(v) if !askida => {
                let alanlar = |k: &Kayit| k.kisayol.iter().enumerate().filter(|(_, s)| !s.is_empty()).map(|(i, s)| (s.clone(), k.id.clone(), i)).collect::<Vec<_>>();
                v.kayitlar.iter().flat_map(alanlar).collect()
            }
            _ => Vec::new(),
        };
        if yeni != self.kisayollar {
            self.kisayollar = yeni;
            if let Some(s) = &mut self.sistem {
                let olmayan = s.kayit_kisayollari(&self.kisayollar.iter().map(|k| k.0.clone()).collect::<Vec<_>>());
                if olmayan.iter().any(|i| self.kisayollar[*i].2 == 3) {
                    self.hata("errors.autotypeShortcutUnavailable");
                }
            }
        }
    }
    /// Farenin yan ve orta düğmeleri yalnız pencere içindeyken çalışır.
    pub(super) fn fare_kisayolu(&mut self, ctx: &Context) {
        let basilan = ctx.input(|i| {
            [(PointerButton::Middle, "MouseMiddle"), (PointerButton::Extra1, "MouseBack"), (PointerButton::Extra2, "MouseForward")]
                .into_iter()
                .find(|(d, _)| i.pointer.button_pressed(*d))
        });
        if let Some(i) = basilan.and_then(|(_, ad)| self.kisayollar.iter().position(|k| k.0 == ad)) {
            self.kisayol_calistir(i);
        }
    }
    /// Pencereyi açıp gizleyen kısayolu değiştirir.
    pub(super) fn goster_ayarla(&mut self, s: String) {
        if s == self.tercih.goster {
            return;
        }
        if !s.is_empty() && !kisayol::genel_olur(&s) {
            return self.hata("errors.showShortcutNeedsModifier");
        }
        if !s.is_empty() && self.veri().is_some_and(|v| v.kayitlar.iter().any(|k| k.kisayol.contains(&s))) {
            return self.hata("errors.shortcutDuplicate");
        }
        if self.sistem.as_mut().is_some_and(|x| !x.goster_kisayolu(&s)) {
            return self.hata("errors.showShortcutUnavailable");
        }
        self.tercih.goster = s;
        self.tercih.yaz();
        self.bildir(m("notice.settingsSaved"));
    }

    // ---- Pencere ve sistem olayları ----

    pub(super) fn goster(&mut self, ctx: &Context) {
        sistem::goster();
        self.etkinlik = Instant::now();
        self.arama_odak = self.kasa.acik_mi() && (self.bolum == Bolum::Kasa || self.bolum == Bolum::Klasor && self.klasor.is_none()) && self.form.is_none() && self.pencere.is_none();
        ctx.request_repaint();
    }
    pub(super) fn yasla(&self) {
        if !self.tercih.masaustu {
            sistem::yasla(self.tercih.kose, self.tercih.yer);
        }
    }
    /// Kasa kapanır, pano temizlenir, simge kalkar.
    pub(super) fn birak(&mut self) {
        self.kasa.kilitle();
        self.tercih.yaz();
        if let Some((s, _)) = self.pano.take() {
            sistem::pano_sil(&s);
        }
        if let Some(mut s) = self.sistem.take() {
            s.kapat();
        }
    }

    /// Her uyanışta çalışır; pencere gizliyken de.
    pub(super) fn sistem_isle(&mut self, ctx: &Context) {
        let olaylar: Vec<Olay> = self.sistem.iter().flat_map(|s| s.gelen.try_iter()).collect();
        for o in olaylar {
            match o {
                Olay::Goster => self.goster(ctx),
                Olay::AcKapat if sistem::gorunur() && sistem::onde() => sistem::gizle(),
                Olay::AcKapat => self.goster(ctx),
                Olay::Gizle => sistem::gizle(),
                Olay::Cik => {
                    self.birak();
                    // Gizli pencerede kapatma isteği işlenmiyor; her şey bırakıldı, doğrudan çıkılır
                    std::process::exit(0);
                }
                Olay::Kilitle => self.kilitle(ctx),
                Olay::EkranDegisti => self.yasla(),
                Olay::Kisayol(i) => self.kisayol_calistir(i),
                Olay::YazmaBitti(s) => {
                    self.yaziyor = false;
                    self.yalniz_hata(s);
                }
                Olay::YeniSurum(s) => self.surum = Some(s),
                Olay::Dosya(ne, yol) => self.dosya_geldi(ctx, ne, yol),
            }
        }
        self.kisayollari_esle(ctx);
        let an = Instant::now();
        if self.pano.as_ref().is_some_and(|p| p.1 <= an) {
            if let Some((s, _)) = self.pano.take() {
                sistem::pano_sil(&s);
            }
        }
        if self.kopya.as_ref().is_some_and(|k| k.1 <= an) {
            self.kopya = None;
        }
        for t in [self.pano.as_ref().map(|p| p.1), self.kopya.as_ref().map(|k| k.1)].into_iter().flatten() {
            ctx.request_repaint_after(t.saturating_duration_since(an));
        }
        // Sürüm yarım saatte bir, yalnız pencere açıkken sorulur
        if self.surum.is_none() && self.surum_soruldu.is_none_or(|t| an - t > Duration::from_secs(1800)) && sistem::gorunur() && !self.deneme {
            self.surum_soruldu = Some(an);
            sistem::surum_sor();
        }
        // Pencere bırakılınca en yakın köşeye oturur ya da yeri hatırlanır
        if self.tasiniyor {
            if sistem::sol_basili() {
                ctx.request_repaint_after(Duration::from_millis(80));
            } else {
                self.tasiniyor = false;
                if let Some((kose, yer)) = sistem::nerede() {
                    (self.tercih.kose, self.tercih.yer) = (kose, yer);
                    self.tercih.yaz();
                    self.yasla();
                }
            }
        }
        if self.yaslanacak > 0 {
            self.yaslanacak -= 1;
            self.yasla();
            ctx.request_repaint();
        }
    }

    fn dosya_geldi(&mut self, ctx: &Context, ne: Secim, yol: Option<PathBuf>) {
        // Dosya seçilirken kasa kilitlendiyse sonuç atılır
        let (Some(yol), true) = (yol, self.kasa.acik_mi()) else { return };
        match ne {
            Secim::Logo => match logo::ozel_oku(&yol) {
                Ok(v) => {
                    if let Some(f) = self.acik_form() {
                        f.ozel_logo(v);
                    }
                }
                Err(e) => self.hata(e),
            },
            Secim::Qr => self.qr_sonucu(sistem::kare_kod_dosya(&yol)),
            Secim::DisaAktar | Secim::IceAktar | Secim::Disaridan => self.aktar(ctx, ne, &yol),
        }
    }
}
