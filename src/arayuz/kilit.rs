//! Kilit ekranı: kasayı açma, ilk kurulum ve eski kasanın kopyasını getirme.
use super::*;
use std::thread::JoinHandle;
use zeroize::Zeroize;

#[derive(Default)]
pub struct Kilit {
    ana: String,
    tekrar: String,
    goster: bool,
    odaklandi: bool,
    yanlis: u32,
    bekle: Option<Instant>,
    /// Son denemenin hatası; yeni denemeye kadar durur. Kasadan geldiyse alt çubukta da görünür.
    pub(super) hata: Option<(&'static str, bool)>,
    is: Option<JoinHandle<(Kasa, Sonuc<()>, bool)>>,
}
impl Drop for Kilit {
    fn drop(&mut self) {
        self.ana.zeroize();
        self.tekrar.zeroize();
    }
}

/// Üst üste yanlış denemede beklenecek saniye.
fn bekleme(yanlis: u32) -> u64 {
    match yanlis {
        0..=1 => 0,
        2..=3 => 2,
        4..=6 => 5,
        7..=8 => 15,
        _ => 30,
    }
}

impl Uygulama {
    /// Şifre çözme ayrı iş parçacığında yürür; biterse sonucunu alır.
    pub(super) fn kilit_sonucu(&mut self, ctx: &Context) {
        if !self.kilit.is.as_ref().is_some_and(|i| i.is_finished()) {
            return;
        }
        let Some(Ok((kasa, s, yeni))) = self.kilit.is.take().map(|i| i.join()) else {
            self.kilit.hata = Some(("errors.unexpected", true));
            return;
        };
        self.kasa = kasa;
        self.etkinlik = Instant::now();
        match s {
            Ok(()) => {
                self.kilit = Kilit::default();
                ctx.memory_mut(|m| m.data.clear());
                if let Some(tr) = self.veri().map(|v| v.ayar.tr) {
                    yazilar::dil(tr);
                    self.tercih.tr = tr;
                }
                self.arama_odak = self.form.is_none() && self.klasor.is_none();
                self.bildir(m(if yeni { "notice.vaultCreated" } else { "notice.vaultUnlocked" }));
            }
            Err(e) => {
                if e == "errors.masterPasswordInvalid" {
                    self.kilit.yanlis += 1;
                    let sn = bekleme(self.kilit.yanlis);
                    self.kilit.bekle = (sn > 0).then(|| Instant::now() + Duration::from_secs(sn));
                }
                self.kilit.odaklandi = false;
                self.kilit.hata = Some((e, true));
            }
        }
    }

    fn kilit_gonder(&mut self, ctx: &Context, yeni: bool) {
        if self.kilit.is.is_some() || self.kilit.bekle.is_some_and(|b| b > Instant::now()) {
            return;
        }
        let eksik = if self.kilit.ana.is_empty() {
            Some("errors.masterPasswordRequired")
        } else if yeni && self.kilit.ana.chars().count() < 8 {
            Some("errors.masterPasswordTooShort")
        } else if yeni && self.kilit.ana != self.kilit.tekrar {
            Some("errors.masterPasswordMismatch")
        } else {
            None
        };
        self.kilit.hata = eksik.map(|e| (e, false));
        if eksik.is_some() {
            return;
        }
        let mut kasa = Kasa::yeni(self.kasa.yol().to_path_buf());
        let (mut ana, tr, ctx) = (self.kilit.ana.clone(), self.tercih.tr, ctx.clone());
        self.kilit.is = Some(std::thread::spawn(move || {
            let s = if yeni { kasa.kur(&ana, tr) } else { kasa.ac(&ana) };
            ana.zeroize();
            // İş parçacığı kapanmadan uyanılırsa sonuç kaçmasın
            ctx.request_repaint_after(Duration::from_millis(20));
            (kasa, s, yeni)
        }));
    }

    pub(super) fn kilit_ekrani(&mut self, ui: &mut Ui, r: Rect) {
        let ctx = ui.ctx().clone();
        let yeni = !self.kasa.var_mi();
        let eski_var = yeni && self.eski.is_file();
        let calisiyor = self.kilit.is.is_some();
        if calisiyor {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        // Ölçüler eski uygulamanın kartından: 280 geniş, içeride 20 boşluk
        let p = ui.painter().clone();
        let hata = self.kilit.hata.map(|(s, _)| paragraf(&p, m(s), f(12.0, K::Normal), TEHLIKE, 240.0, 24.0));
        let hata_boy = hata.as_ref().map_or(0.0, |g| g.size().y + 14.0);
        let boy = if yeni { 404.0 } else { 325.0 } + if eski_var { 100.0 } else { 0.0 } + hata_boy;
        let ust = (r.center().y - (boy + 54.0) / 2.0).max(r.top() + 8.0);
        let k = Rect::from_min_size(pos2(r.center().x - 140.0, ust), vec2(280.0, boy));
        let (x, w, orta, kart_alt) = (k.left() + 20.0, 240.0, k.center().x, k.bottom());
        panel(&p, k, 18.0);
        p.circle_filled(pos2(orta, ust + 52.0), 28.0, beyaz(0.03));
        simge(&p, simge::KALKAN_NOKTA, pos2(orta, ust + 52.0), 28.0, 2.0, MOR);
        p.circle_filled(pos2(orta + 22.0, ust + 74.0), 10.0, h(0x151d31));
        simge(&p, simge::KALKAN_TIK, pos2(orta + 22.0, ust + 74.0), 12.0, 2.0, MOR);
        aralikli(&p, pos2(orta, ust + 109.5), Align2::CENTER_CENTER, m(if yeni { "unlock.titleNew" } else { "unlock.titleLocked" }), f(18.0, K::Yari), INK, -0.45);
        let aciklama = match (yeni, yazilar::turkce()) {
            (false, true) => "Master password ile açın.",
            (true, true) => "Master password oluşturun.",
            (false, false) => "Unlock with your master password.",
            (true, false) => "Create your master password.",
        };
        yaz(&p, pos2(orta, ust + 141.0), Align2::CENTER_CENTER, aciklama, f(12.0, K::Normal), SOLUK);
        let mut y = ust + 182.0;
        if let Some(g) = hata {
            p.galley(pos2(x, y), g, TEHLIKE);
            y += hata_boy;
        }

        let mut gonder = false;
        let gizli = !self.kilit.goster;
        etiket_yaz(&p, x, y + 1.0, m("unlock.masterPassword"));
        let k = Rect::from_min_size(pos2(x, y + 25.0), vec2(w, 40.0));
        let id = Id::unique("ana-sifre");
        let c = girdi(ui, k, id, &mut self.kilit.ana, "••••••••••••", 12.0, 40.0, gizli);
        if !std::mem::replace(&mut self.kilit.odaklandi, true) {
            c.request_focus();
        }
        gonder |= c.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let (ikon, ad) = if gizli { (simge::GOZ, "unlock.showPassword") } else { (simge::GOZ_KAPALI, "unlock.hidePassword") };
        if ikon_dugme(ui, pos2(k.right() - 22.0, k.center().y), "ana-goz", ikon, 16.0, SOLUK, m(ad)) {
            self.kilit.goster = gizli;
        }
        y += 79.0;
        if yeni {
            etiket_yaz(&p, x, y + 1.0, m("unlock.confirmLabel"));
            let k = Rect::from_min_size(pos2(x, y + 25.0), vec2(w, 40.0));
            let c = girdi(ui, k, Id::unique("ana-tekrar"), &mut self.kilit.tekrar, "••••••••••••", 12.0, 12.0, gizli);
            gonder |= c.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            y += 79.0;
        }

        let kalan = self.kilit.bekle.and_then(|b| b.checked_duration_since(Instant::now())).filter(|k| !k.is_zero());
        let d = Rect::from_min_size(pos2(x, y), vec2(w, 40.0));
        if let Some(kalan) = kalan {
            ctx.request_repaint_after(Duration::from_millis(250));
            kutu(&p, d, 10.0, beyaz(0.03), beyaz(0.07));
            yaz(&p, d.center(), Align2::CENTER_CENTER, &md("unlock.wait", "count", kalan.as_secs() + 1), f(14.0, K::Orta), SOLUK);
        } else if calisiyor {
            p.rect_filled(d, 10.0, say(MOR, 0.5));
            let aci = ctx.input(|i| i.time) as f32 * 5.0;
            simge::simge_don(&p, simge::YENILE, d.center(), 16.0, 2.0, Color32::WHITE, aci);
        } else {
            let (ikon, ad) = if yeni { (simge::ANAHTAR, "unlock.createButton") } else { (simge::KILIT, "unlock.unlockButton") };
            gonder |= dugme(ui, d, "kasa-ac", ikon, m(ad), Tur::Ana);
        }
        y += 54.0;
        if eski_var && !calisiyor {
            let d = Rect::from_min_size(pos2(x, y), vec2(w, 36.0));
            if dugme(ui, d, "eski-kasa", simge::INDIR, m("unlock.importOld"), Tur::Cerceve) {
                self.eski_kasayi_getir();
            }
            let g = paragraf(&p, m("unlock.importOldHint"), f(11.0, K::Normal), SILIK, w, 16.0);
            p.galley(pos2(x, y + 44.0), g, SILIK);
        }
        aralikli(&p, pos2(orta, kart_alt + 46.0), Align2::CENTER_CENTER, concat!("V", env!("CARGO_PKG_VERSION")), f(9.0, K::Normal), say(SOLUK, 0.7), 1.44);
        if gonder {
            self.kilit_gonder(&ctx, yeni);
        }
    }

    /// Eski uygulamanın kasasını kopyalar; eskisi yerinde ve değişmeden kalır.
    fn eski_kasayi_getir(&mut self) {
        if self.kasa.var_mi() {
            return;
        }
        let gecici = self.kasa.yol().with_extension("kopya");
        let s = std::fs::copy(&self.eski, &gecici).and_then(|_| std::fs::rename(&gecici, self.kasa.yol()));
        self.kilit = Kilit::default();
        match s {
            Ok(()) => self.bildir(m("notice.oldVaultCopied")),
            Err(_) => {
                let _ = std::fs::remove_file(&gecici);
                self.kilit.hata = Some(("notice.vaultBroken", true));
            }
        }
    }
}
