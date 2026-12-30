//! Kayıt formu: yeni kayıt ve düzenleme aynı alanları kullanır.
use super::*;
use crate::kasa::{totp, uret, veri::{Anahtar, Kayit}};

pub struct Form {
    pub k: Kayit,
    ilk: Kayit,
    etiket: String,
    ilk_etiket: String,
    sifre_acik: bool,
    totp_acik: bool,
    /// Değeri görünen anahtar.
    anahtar_acik: Option<usize>,
    /// Yeni eklenen anahtarın adı yazılmaya hazır gelsin.
    anahtar_odak: Option<usize>,
    pub acik: Option<Alan>,
    odak: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Alan {
    Tip,
    Servis,
    Logo,
    Klasor,
    Url,
    Kullanici,
    Sifre,
    Gecmis,
    Totp,
    Not,
    Anahtarlar,
    Etiket,
    Kisayol,
}
use Alan::*;

impl Form {
    pub fn ac(k: &Kayit) -> Self {
        let etiket = k.etiketler.join(", ");
        Self { k: k.clone(), ilk: k.clone(), ilk_etiket: etiket.clone(), etiket, sifre_acik: false, totp_acik: false, anahtar_acik: None, anahtar_odak: None, acik: None, odak: false }
    }
    pub fn yeni(klasor: Option<String>) -> Self {
        Self { odak: true, ..Self::ac(&Kayit { klasor, ..Default::default() }) }
    }
    pub fn degisti(&self) -> bool {
        self.k != self.ilk || self.etiket != self.ilk_etiket
    }
    /// Kaydedilecek hali: etiket yazısı listeye çevrilir.
    pub fn kayit(&self) -> Kayit {
        Kayit { etiketler: crate::kasa::veri::etiketler(self.etiket.split(',')), ..self.k.clone() }
    }
    /// Yıldız hemen kaydedildiğinde formda bekleyen diğer değişiklikler korunur.
    pub fn yildiz_kaydedildi(&mut self) {
        self.ilk.yildiz = self.k.yildiz;
    }
    pub fn ozel_logo(&mut self, veri: String) {
        self.logo_sec(None);
        self.k.ozel_logo = Some(veri);
    }

    /// Logo değişince eski logonun etiketi yenisiyle değişir.
    fn logo_sec(&mut self, yeni: Option<&str>) {
        let eski = std::mem::replace(&mut self.k.logo, yeni.map(Into::into));
        self.k.ozel_logo = None;
        let Some(yeni) = yeni else { return };
        let mut e: Vec<String> = self.etiket.split(',').map(str::trim).filter(|x| !x.is_empty()).map(Into::into).collect();
        let yer = |e: &[String], a: &str| e.iter().position(|x| yazilar::aranan_hal(x) == a);
        match (eski.as_deref().and_then(|x| yer(&e, x)), yer(&e, yeni)) {
            (Some(i), Some(j)) if i != j => drop(e.remove(i)),
            (Some(i), _) => e[i] = yeni.into(),
            (None, None) => e.push(yeni.into()),
            _ => return,
        }
        self.etiket = e.join(", ");
    }

    /// Not kaydında yalnız gerekenler görünür; dolu bir alan hiçbir türde gizlenmez.
    fn gorunur(&self, a: Alan, v: &Veri) -> bool {
        let var = |f: fn(&Kayit) -> bool| f(&self.k) || f(&self.ilk);
        match a {
            Klasor => !v.klasorler.is_empty(),
            Gecmis => !self.k.gecmis.is_empty(),
            Anahtarlar => self.k.notlu || var(|k| !k.anahtarlar.is_empty()),
            Kullanici => !self.k.notlu || var(|k| !k.kullanici.is_empty()),
            Sifre => !self.k.notlu || var(|k| !k.sifre.is_empty()),
            Totp => !self.k.notlu || var(|k| !k.totp.is_empty()),
            Kisayol => !self.k.notlu || var(|k| k.kisayol.iter().any(|s| !s.is_empty())),
            _ => true,
        }
    }

    /// Alanları çizer, kapladığı yüksekliği döndürür.
    pub fn ciz(&mut self, ui: &mut Ui, bas: Pos2, w: f32, v: &Veri, kopya: &str, e: &mut Option<Eylem>) -> f32 {
        let genis = w >= 440.0;
        let satirlar: &[&[Alan]] = match (genis, self.k.notlu) {
            (true, false) => &[&[Tip], &[Servis, Logo], &[Kullanici, Sifre], &[Totp, Url], &[Klasor, Etiket], &[Not], &[Anahtarlar], &[Gecmis], &[Kisayol]],
            (true, true) => &[&[Tip], &[Servis, Logo], &[Not], &[Anahtarlar], &[Kullanici, Sifre], &[Gecmis], &[Totp], &[Klasor, Etiket], &[Url], &[Kisayol]],
            (false, false) => &[&[Tip], &[Servis], &[Logo], &[Klasor], &[Url], &[Kullanici], &[Sifre], &[Gecmis], &[Totp], &[Not], &[Anahtarlar], &[Etiket], &[Kisayol]],
            (false, true) => &[&[Tip], &[Servis], &[Logo], &[Not], &[Anahtarlar], &[Kullanici], &[Sifre], &[Gecmis], &[Totp], &[Klasor], &[Url], &[Etiket], &[Kisayol]],
        };
        let mut y = bas.y;
        let mut liste = None;
        for s in satirlar {
            let s: Vec<Alan> = s.iter().copied().filter(|a| self.gorunur(*a, v)).collect();
            if s.is_empty() {
                continue;
            }
            // Dar ekranda şifre ve geçmişi üstündeki alana daha yakın durur
            y -= match s[0] {
                Sifre if !genis => 7.0,
                Gecmis if !genis => 15.0,
                _ => 0.0,
            };
            let aw = (w - 20.0 * (s.len() - 1) as f32) / s.len() as f32;
            let mut boy: f32 = 0.0;
            for (i, a) in s.into_iter().enumerate() {
                let q = pos2(bas.x + i as f32 * (aw + 20.0), y);
                boy = boy.max(self.alan(a, ui, q, aw, v, kopya, e));
                if a == Klasor && self.acik == Some(Klasor) {
                    liste = Some(Rect::from_min_size(q + vec2(0.0, 77.0), vec2(aw, 59.0 + 36.0 * v.klasorler.len() as f32)));
                }
            }
            y += boy + 27.0;
        }
        // Açık klasör listesi alttaki alanları itmez, üstlerine gelir
        let alt = y - 27.0;
        let alt = liste.map_or(alt, |r| {
            self.klasor_listesi(ui, r, v);
            let hepsi = r.with_min_y(r.top() - 77.0);
            if ui.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|q| !hepsi.contains(q))) {
                self.acik = None;
            }
            alt.max(r.bottom())
        });
        alt - bas.y
    }

    fn klasor_listesi(&mut self, ui: &Ui, r: Rect, v: &Veri) {
        ui.interact(r, Id::unique("klasor-listesi"), Sense::click_and_drag());
        let p = ui.painter();
        golge(p, r, 14.0, 18, 36, say(h(0x020617), 0.32));
        kutu(p, r, 14.0, h(0x11182a), beyaz(0.08));
        yatay(p, Rangef::new(r.left() + 7.0, r.right() - 7.0), r.top() + 47.5);
        for i in 0..=v.klasorler.len() {
            let y = r.top() + if i == 0 { 25.0 } else { 34.0 + 36.0 * i as f32 };
            let o = Rect::from_center_size(pos2(r.center().x, y), vec2(r.width() - 14.0, 36.0));
            let kl = i.checked_sub(1).map(|i| &v.klasorler[i]);
            let bu = kl.map(|k| &k.id) == self.k.klasor.as_ref();
            let c = tus(ui, o, ("klasor-sec", i));
            let u = uzeri(ui, &c);
            if !bu {
                p.rect_filled(o, 10.0, beyaz(0.04 * u));
            }
            let renk = if bu { INK } else { SOLUK.lerp_to_gamma(INK, u) };
            simge(p, simge::KLASOR, pos2(o.left() + 18.0, y), 16.0, 2.0, if bu { MOR } else { renk });
            let g = kesik(p, kl.map_or(m("fields.folderNone"), |k| &k.ad), f(13.0, K::Normal), renk, o.width() - 76.0);
            p.galley(pos2(o.left() + 36.0, y - g.size().y / 2.0), g, renk);
            if bu {
                simge(p, simge::TIK, pos2(o.right() - 18.0, y), 16.0, 2.0, MOR);
            }
            if c.clicked() {
                self.k.klasor = kl.map(|k| k.id.clone());
                self.acik = None;
            }
        }
    }

    fn alan(&mut self, a: Alan, ui: &mut Ui, q: Pos2, w: f32, v: &Veri, kopya: &str, e: &mut Option<Eylem>) -> f32 {
        let p = ui.painter().clone();
        let id = |ad: &str| Id::unique(("form", self.k.id.clone(), ad.to_string()));
        let k = Rect::from_min_size(q + vec2(0.0, 25.0), vec2(w, 40.0));
        let etiket = |s: &str| etiket_yaz(&p, q.x, q.y + 0.6, s);
        let dg = |i: usize| pos2(k.right() - 22.0 - 32.0 * i as f32, k.center().y);
        let kopyala = |ui: &Ui, q: Pos2, ne: &str, deger: &str, renk: Color32, ipucu: &'static str, e: &mut Option<Eylem>| {
            let iz = format!("form:{ne}");
            if ikon_dugme(ui, q, &iz, if kopya == iz { simge::TIK } else { simge::KOPYA }, 14.0, renk, m(ipucu)) && !deger.is_empty() {
                *e = Some(Eylem::Kopyala(deger.into(), iz));
            }
        };
        // Kutunun altındaki açıklama; kapladığı yüksekliği döndürür
        let yardim = |y: f32, s: &str| {
            let g = paragraf(&p, s, f(11.0, K::Normal), SOLUK, w, 20.0);
            let boy = g.size().y;
            p.galley(pos2(q.x, y - 0.6), g, SOLUK);
            boy
        };
        match a {
            Tip => {
                let r = Rect::from_min_size(q, vec2(w.min(360.0), 40.0));
                kutu(&p, r, 12.0, beyaz(0.03), beyaz(0.08));
                for (i, (ikon, ad)) in [(simge::ANAHTAR, "fields.kindPassword"), (simge::NOT, "fields.kindNote")].into_iter().enumerate() {
                    let notlu = i == 1;
                    let yari = Rect::from_min_size(r.min + vec2(i as f32 * r.width() / 2.0, 0.0), vec2(r.width() / 2.0, 40.0)).shrink(4.0);
                    let c = tus(ui, yari, ("tip", i));
                    let bu = self.k.notlu == notlu;
                    if bu {
                        p.rect_filled(yari, 9.0, say(MOR, 0.22));
                    }
                    let renk = if bu { INK } else { SOLUK.lerp_to_gamma(INK, uzeri(ui, &c)) };
                    let gw = en(&p, m(ad), f(12.0, K::Orta)) + 22.0;
                    let x = yari.center().x - gw / 2.0;
                    simge(&p, ikon, pos2(x + 7.0, yari.center().y), 14.0, 2.0, if bu { MOR2 } else { renk });
                    yaz_sol(&p, x + 22.0, yari.center().y, m(ad), f(12.0, K::Orta), renk);
                    if c.clicked() {
                        self.k.notlu = notlu;
                        self.acik = None;
                    }
                    c.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, bu, m(ad)));
                }
                40.0
            }
            Servis => {
                let (ad, ipucu) = if self.k.notlu { ("fields.title", "fields.titlePlaceholder") } else { ("fields.service", "fields.servicePlaceholder") };
                etiket(m(ad));
                let c = girdi(ui, k, id("servis"), &mut self.k.servis, m(ipucu), 12.0, 12.0, false);
                if std::mem::take(&mut self.odak) {
                    c.request_focus();
                }
                65.0
            }
            Logo => {
                etiket(m("fields.logo"));
                let ad = match (&self.k.ozel_logo, &self.k.logo) {
                    (Some(_), _) => m("fields.customLogo"),
                    (_, Some(l)) => logo::ad(l).unwrap_or(l),
                    _ => m("fields.logoFallback"),
                };
                let k = Rect::from_min_size(k.min, vec2(w, 66.0));
                let acik = self.acik == Some(Logo);
                if logo_satiri(ui, k, ad, self.k.logo.as_deref(), self.k.ozel_logo.as_deref(), &self.k.servis, Some(acik)) {
                    self.acik = (!acik).then_some(Logo);
                }
                if self.acik != Some(Logo) {
                    return 91.0;
                }
                let (secim, boy) = logo_izgarasi(ui, pos2(k.left(), k.bottom() + 12.0), w, &self.k.servis, self.k.logo.as_deref(), self.k.ozel_logo.as_deref(), true);
                match secim {
                    Some(LogoSecim::Harf) => self.logo_sec(None),
                    Some(LogoSecim::Hazir(l)) => self.logo_sec(Some(l)),
                    Some(LogoSecim::Dosya) => *e = Some(Eylem::LogoDosya),
                    None => return 103.0 + boy,
                }
                self.acik = None;
                103.0 + boy
            }
            Klasor => {
                etiket(m("fields.folder"));
                let k = Rect::from_min_size(k.min, vec2(w, 44.0));
                let secili = self.k.klasor.as_deref().and_then(|i| v.klasor(i));
                let acik = self.acik == Some(Klasor);
                let c = tus(ui, k, "klasor-ac");
                let (dolgu, cizgi) = if acik { (say(MOR, 0.1), say(MOR, 0.55)) } else { (beyaz(ara(0.03, 0.05, uzeri(ui, &c))), beyaz(0.11)) };
                kutu(&p, k, 12.0, dolgu, cizgi);
                if secili.is_none() {
                    p.rect_filled(Rect::from_center_size(pos2(k.left() + 27.0, k.center().y), Vec2::splat(28.0)), 9.0, beyaz(0.04));
                }
                simge(&p, simge::KLASOR, pos2(k.left() + 27.0, k.center().y), 16.0, 2.0, if secili.is_some() { MOR } else { SOLUK });
                let g = kesik(&p, secili.map_or(m("fields.folderNone"), |k| &k.ad), f(13.0, K::Orta), INK, w - 92.0);
                p.galley(pos2(k.left() + 51.0, k.center().y - g.size().y / 2.0), g, INK);
                ok(ui, pos2(k.right() - 21.0, k.center().y), "klasor", acik);
                if c.clicked() {
                    self.acik = (!acik).then_some(Klasor);
                }
                77.0 + yardim(k.bottom() + 8.0, m("fields.folderHint"))
            }
            Url => {
                etiket(m("fields.url"));
                girdi(ui, k, id("url"), &mut self.k.url, m("fields.urlPlaceholder"), 12.0, 40.0, false);
                if !self.k.url.trim().is_empty() && ikon_dugme(ui, dg(0), "url-ac", simge::DUNYA, 14.0, SOLUK, m("fields.openUrl")) {
                    *e = Some(Eylem::UrlAc(self.k.url.trim().into()));
                }
                65.0
            }
            Kullanici => {
                etiket(m("fields.username"));
                girdi(ui, k, id("kullanici"), &mut self.k.kullanici, m("fields.usernamePlaceholder"), 12.0, 12.0, false);
                65.0
            }
            Sifre => {
                etiket(m("fields.password"));
                if self.k.id.is_empty() {
                    let yazi = m("fields.generate");
                    let gw = en(&p, yazi, f(11.0, K::Orta));
                    let y = q.y + 7.0;
                    let c = tus(ui, Rect::from_min_max(pos2(k.right() - gw - 28.0, y - 12.0), pos2(k.right() + 6.0, y + 12.0)), "uret-bas");
                    let renk = MOR.lerp_to_gamma(MOR2, uzeri(ui, &c));
                    simge(&p, simge::DEGNEK, pos2(k.right() - gw - 13.0, y), 14.0, 2.0, renk);
                    yaz(&p, pos2(k.right(), y), Align2::RIGHT_CENTER, yazi, f(11.0, K::Orta), renk);
                    if c.clicked() {
                        *e = Some(Eylem::FormaUret);
                    }
                }
                // Düzenlemede kutu etikete 2 piksel daha yakın
                let k = if self.k.id.is_empty() { k } else { k.translate(vec2(0.0, -2.0)) };
                girdi(ui, k, id("sifre"), &mut self.k.sifre, m("fields.passwordPlaceholder"), 12.0, 72.0, !self.sifre_acik);
                let dy = k.center().y;
                self.goz(ui, pos2(dg(0).x, dy));
                kopyala(ui, pos2(dg(1).x, dy), "sifre", &self.k.sifre, SOLUK, "fields.copyPassword", e);
                let guc = uret::guc(&self.k.sifre).max(1);
                let ad = if self.k.sifre.is_empty() { "strength.empty" } else { ["strength.veryWeak", "strength.weak", "strength.medium", "strength.strong"][guc as usize - 1] };
                let y = k.bottom() + if self.k.id.is_empty() { 14.5 } else { 15.5 };
                let gw = aralikli(&p, pos2(k.right(), y), Align2::RIGHT_CENTER, &buyuk(m(ad)), f(10.0, K::Normal), SOLUK, 1.4);
                let pw = (w - gw - 12.0 - 12.0) / 4.0;
                for i in 0..4 {
                    let r = Rect::from_min_size(pos2(k.left() + i as f32 * (pw + 4.0), y - 1.0), vec2(pw, 2.0));
                    p.rect_filled(r, 1.0, if !self.k.sifre.is_empty() && i < guc as usize { MOR } else { beyaz(0.08) });
                }
                if self.k.id.is_empty() { 88.0 } else { 86.0 }
            }
            Gecmis => {
                let acik = self.acik == Some(Gecmis);
                let boy = 42.0 + if acik { 5.0 + 70.0 * self.k.gecmis.len() as f32 } else { 0.0 };
                let r = Rect::from_min_size(q, vec2(w, boy));
                let c = tus(ui, Rect::from_min_size(q, vec2(w, 42.0)), "gecmis");
                kutu(&p, r, 14.0, beyaz(ara(0.02, 0.03, uzeri(ui, &c))), beyaz(0.06));
                simge(&p, simge::GECMIS, q + vec2(20.0, 21.0), 14.0, 2.0, MOR);
                yaz_sol(&p, q.x + 35.0, q.y + 21.0, m("fields.passwordHistory"), f(11.0, K::Orta), INK);
                simge::simge_don(&p, simge::OK_ASAGI, pos2(r.right() - 20.0, q.y + 21.0), 14.0, 2.0, SOLUK, if acik { std::f32::consts::PI } else { 0.0 });
                if c.clicked() {
                    self.acik = (!acik).then_some(Gecmis);
                }
                if !acik {
                    return boy;
                }
                let mut kullan = None;
                for (i, g) in self.k.gecmis.iter().enumerate() {
                    let o = Rect::from_min_size(q + vec2(13.0, 42.0 + 70.0 * i as f32), vec2(w - 26.0, 62.0));
                    kutu(&p, o, 12.0, beyaz(0.02), beyaz(0.06));
                    let s = if self.sifre_acik { g.sifre.clone() } else { MASKE.into() };
                    let gl = kesik(&p, &s, f(12.0, K::Kod), INK, o.width() - 60.0);
                    p.galley(pos2(o.left() + 13.0, o.top() + 19.0 - gl.size().y / 2.0), gl, INK);
                    kopyala(ui, pos2(o.right() - 20.0, o.top() + 19.0), &format!("gecmis{i}"), &g.sifre, SOLUK, "fields.copyPassword", e);
                    yaz_sol(&p, o.left() + 13.0, o.bottom() - 17.0, &tarih(&g.tarih), f(10.0, K::Normal), SOLUK);
                    let yazi = m("fields.useHistoryPassword");
                    let gw = en(&p, yazi, f(11.0, K::Orta));
                    let c = tus(ui, Rect::from_min_max(pos2(o.right() - 19.0 - gw, o.bottom() - 28.0), pos2(o.right() - 7.0, o.bottom() - 6.0)), ("gecmis-kullan", i));
                    yaz(&p, pos2(o.right() - 13.0, o.bottom() - 17.0), Align2::RIGHT_CENTER, yazi, f(11.0, K::Orta), MOR.lerp_to_gamma(MOR2, uzeri(ui, &c)));
                    if c.clicked() {
                        kullan = Some(g.sifre.clone());
                    }
                }
                if let Some(s) = kullan {
                    self.k.sifre = s;
                }
                boy
            }
            Totp => {
                etiket(m("fields.totpSecret"));
                let bos = self.k.totp.is_empty();
                girdi(ui, k, id("totp"), &mut self.k.totp, m("fields.totpSecretPlaceholder"), 12.0, 40.0, !self.totp_acik && !bos);
                let (ikon, ipucu) = if self.totp_acik { (simge::GOZ_KAPALI, "fields.hideTotpSecret") } else { (simge::GOZ, "fields.showTotpSecret") };
                if ikon_dugme(ui, dg(0), "totp-goz", ikon, 14.0, SOLUK, m(ipucu)) {
                    self.totp_acik = !self.totp_acik;
                }
                let mut x = k.left();
                for (i, (ikon, ad)) in [(simge::TARA, "fields.totpPasteQr"), (simge::KARE_KOD, "fields.totpOpenQr")].into_iter().enumerate() {
                    let r = Rect::from_min_size(pos2(x, k.bottom() + 8.0), vec2(en(&p, m(ad), f(11.0, K::Orta)) + 42.0, 32.0));
                    let c = tus(ui, r, ad);
                    kutu(&p, r, 10.0, beyaz(ara(0.03, 0.05, uzeri(ui, &c))), beyaz(0.08));
                    simge(&p, ikon, pos2(r.left() + 18.0, r.center().y), 14.0, 2.0, MOR);
                    yaz_sol(&p, r.left() + 31.0, r.center().y, m(ad), f(11.0, K::Orta), INK);
                    if c.clicked() {
                        *e = Some(if i == 0 { Eylem::QrPano } else { Eylem::QrDosya });
                    }
                    x = r.right() + 8.0;
                }
                let y = k.bottom() + 48.0;
                let gizli = totp::anahtar(&self.k.totp).unwrap_or_default();
                let Some((kod, kalan)) = totp::kod(&gizli, chrono::Utc::now().timestamp_millis()) else {
                    return 113.0 + yardim(y, m("fields.totpSecretHint"));
                };
                let y = y + 10.0;
                yaz_sol(&p, k.left(), y, m("fields.totpCode"), f(11.0, K::Normal), SOLUK);
                halka(&p, pos2(k.right() - 8.0, y), 7.0, kalan as f32 / 30.0);
                let gw = aralikli(&p, pos2(k.right() - 26.0, y + 2.0), Align2::RIGHT_CENTER, &liste::dolu_kod(&kod), f(13.0, K::Kod), INK, 1.82);
                kopyala(ui, pos2(k.right() - 26.0 - gw - 14.5, y), "totp", &kod, INK, "fields.copyTotp", e);
                ui.ctx().request_repaint_after(Duration::from_millis(500));
                133.0
            }
            Not => {
                etiket(m("fields.notes"));
                let (boy, ipucu) = if self.k.notlu { (220.0, "fields.notesLongPlaceholder") } else { (100.0, "fields.notesPlaceholder") };
                25.0 + not_kutusu(ui, k.min, w, boy, id("not"), &mut self.k.notlar, m(ipucu))
            }
            Anahtarlar => {
                etiket(m("fields.keys"));
                let mut y = k.top();
                let mut sil = None;
                for (i, a) in self.k.anahtarlar.iter_mut().enumerate() {
                    // Geniş alanda ad ve değer yan yana, küçük pencerede alt alta
                    let yan = w >= 440.0;
                    let ad = Rect::from_min_size(pos2(q.x, y), vec2(if yan { (w - 44.0) * 0.36 } else { w - 36.0 }, 40.0));
                    let deger = if yan { Rect::from_min_max(pos2(ad.right() + 8.0, y), pos2(q.x + w - 36.0, y + 40.0)) } else { Rect::from_min_size(pos2(q.x, y + 46.0), vec2(w, 40.0)) };
                    let c = girdi(ui, ad, id(&format!("anahtar-ad{i}")), &mut a.ad, m("fields.keyName"), 12.0, 12.0, false);
                    if self.anahtar_odak == Some(i) {
                        self.anahtar_odak = None;
                        c.request_focus();
                    }
                    let acik = self.anahtar_acik == Some(i);
                    girdi(ui, deger, id(&format!("anahtar{i}")), &mut a.deger, m("fields.keyValue"), 12.0, 72.0, !acik);
                    let (ikon, ipucu) = if acik { (simge::GOZ_KAPALI, "fields.hideKey") } else { (simge::GOZ, "fields.showKey") };
                    if ikon_dugme(ui, deger.right_center() - vec2(22.0, 0.0), ("anahtar-goz", i), ikon, 14.0, SOLUK, m(ipucu)) {
                        self.anahtar_acik = (!acik).then_some(i);
                    }
                    kopyala(ui, deger.right_center() - vec2(54.0, 0.0), &format!("anahtar{i}"), &a.deger, SOLUK, "fields.copyKey", e);
                    if ikon_dugme(ui, pos2(q.x + w - 14.0, ad.center().y), ("anahtar-sil", i), simge::COP, 14.0, SOLUK, m("fields.removeKey")) {
                        sil = Some(i);
                    }
                    y = deger.bottom() + if yan { 8.0 } else { 16.0 };
                }
                if let Some(i) = sil {
                    self.k.anahtarlar.remove(i);
                    self.anahtar_acik = None;
                }
                let yazi = m("fields.addKey");
                let r = Rect::from_min_size(pos2(q.x, y), vec2(en(&p, yazi, f(11.0, K::Orta)) + 42.0, 32.0));
                let c = tus(ui, r, "anahtar-ekle");
                kutu(&p, r, 10.0, beyaz(ara(0.03, 0.05, uzeri(ui, &c))), beyaz(0.08));
                simge(&p, simge::ARTI, pos2(r.left() + 18.0, r.center().y), 14.0, 2.0, MOR);
                yaz_sol(&p, r.left() + 31.0, r.center().y, yazi, f(11.0, K::Orta), INK);
                if c.clicked() {
                    let yeni = self.k.anahtarlar.len();
                    self.k.anahtarlar.push(Anahtar::default());
                    (self.anahtar_acik, self.anahtar_odak) = (Some(yeni), Some(yeni));
                }
                let y = r.bottom() + 8.0;
                y + yardim(y, m("fields.keysHint")) - q.y
            }
            Etiket => {
                etiket(m("fields.tags"));
                girdi(ui, k, id("etiket"), &mut self.etiket, m("fields.tagsPlaceholder"), 12.0, 12.0, false);
                73.0 + yardim(k.bottom() + 8.0, m("fields.tagsHint"))
            }
            Kisayol => {
                let t = q.y - 7.0;
                p.hline(Rangef::new(q.x, q.x + w), t + 0.5, Stroke::new(1.0, beyaz(0.06)));
                simge(&p, simge::KLAVYE, pos2(q.x + 14.0, t + 37.0), 16.0, 2.0, MOR);
                baslik_yaz(&p, q.x + 38.0, t + 28.0, m("fields.shortcutSection"), 13.0);
                yaz_sol(&p, q.x + 38.0, t + 48.6, m("fields.shortcutSectionHint"), f(11.0, K::Normal), SOLUK);
                let cift = w >= 440.0;
                let aw = if cift { (w - 20.0) / 2.0 } else { w };
                let mut y = t + 80.0;
                for (n, (i, ad)) in [(0, "fields.usernameShortcut"), (1, "fields.passwordShortcut"), (3, "fields.autotypeShortcut"), (2, "fields.totpShortcut")].into_iter().enumerate() {
                    let x = if cift && n % 2 == 1 { q.x + aw + 20.0 } else { q.x };
                    etiket_yaz(&p, x, y, m(ad));
                    let r = Rect::from_min_size(pos2(x, y + 25.0), vec2(aw, 40.0));
                    let eski = self.k.kisayol[i].clone();
                    if let Some(h) = kisayol_kutusu(ui, r, ad, &mut self.k.kisayol[i], m("fields.shortcutPlaceholder"), true) {
                        *e = Some(Eylem::Hata(h));
                    }
                    let yeni = &self.k.kisayol[i];
                    if *yeni != eski && !yeni.is_empty() {
                        let kendi = self.k.kisayol.iter().enumerate().any(|(j, s)| j != i && s == yeni);
                        if kendi || v.kayitlar.iter().any(|k| k.id != self.k.id && k.kisayol.contains(yeni)) {
                            self.k.kisayol[i] = eski;
                            *e = Some(Eylem::Hata("errors.shortcutDuplicate"));
                        }
                    }
                    if !cift || n % 2 == 1 {
                        y += 88.0;
                    }
                }
                let y = y - 7.0;
                y + yardim(y, m("fields.shortcutHint")) - q.y
            }
        }
    }

    fn goz(&mut self, ui: &Ui, q: Pos2) {
        let (ikon, ad) = if self.sifre_acik { (simge::GOZ_KAPALI, "fields.hidePassword") } else { (simge::GOZ, "fields.showPassword") };
        if ikon_dugme(ui, q, "sifre-goz", ikon, 14.0, SOLUK, m(ad)) {
            self.sifre_acik = !self.sifre_acik;
        }
    }
}

/// ISO tarihi yerel saatle okunur biçimde.
pub fn tarih(s: &str) -> String {
    let b = if yazilar::turkce() { "%d.%m.%Y %H:%M:%S" } else { "%-m/%-d/%Y, %-I:%M:%S %p" };
    chrono::DateTime::parse_from_rfc3339(s).map_or_else(|_| s.into(), |t| t.with_timezone(&chrono::Local).format(b).to_string())
}

/// Seçili logoyu gösteren satır; `acik` verilirse sağında ok olur ve tıklanır.
pub fn logo_satiri(ui: &Ui, r: Rect, ad: &str, logo: Option<&str>, ozel: Option<&str>, isim: &str, acik: Option<bool>) -> bool {
    let c = acik.map(|_| tus(ui, r, "logo-ac"));
    let p = ui.painter();
    kutu(p, r, 14.0, beyaz(ara(0.02, 0.04, c.as_ref().map_or(0.0, |c| uzeri(ui, c)))), beyaz(0.06));
    let q = Rect::from_min_size(r.min + vec2(13.0, 13.0), Vec2::splat(40.0));
    p.rect_filled(q, 12.0, beyaz(0.03));
    logo::rozet(p, q.center() - vec2(0.0, if logo.is_none() && ozel.is_none() { 1.0 } else { 0.0 }), 20.0, logo, ozel, isim);
    let g = kesik(p, ad, f(12.0, K::Orta), INK, r.width() - 106.0);
    p.galley(pos2(r.left() + 65.0, r.center().y - g.size().y / 2.0), g, INK);
    if let Some(a) = acik {
        ok(ui, pos2(r.right() - 21.0, r.center().y), "logo", a);
    }
    c.is_some_and(|c| c.clicked())
}
fn ok(ui: &Ui, q: Pos2, id: &str, acik: bool) {
    let a = ui.ctx().animate_bool(Id::unique(("ok", id)), acik);
    simge::simge_don(ui.painter(), simge::OK_ASAGI, q, 16.0, 2.0, SOLUK, a * std::f32::consts::PI);
}

pub enum LogoSecim {
    Harf,
    Hazir(&'static str),
    Dosya,
}
/// Logo seçenekleri; ilki baş harfler, `dosya` açıksa ikincisi bilgisayardan resim.
pub fn logo_izgarasi(ui: &Ui, bas: Pos2, w: f32, isim: &str, secili: Option<&str>, ozel: Option<&str>, dosya: bool) -> (Option<LogoSecim>, f32) {
    let p = ui.painter();
    let ek = 1 + dosya as usize;
    // Küçük pencerede beş sütun; geniş alanda kutular aynı boyda kalır, sütun artar
    let sutun = if w < 340.0 { 5 } else { ((w - 18.0) / 59.0).floor() as usize };
    // Pencerede kaydırma çubuğu 4 piksel alır
    let en = (w - if dosya { 26.0 } else { 30.0 } - 8.0 * (sutun - 1) as f32) / sutun as f32;
    let boy = 18.0 + (logo::LOGOLAR.len() + ek).div_ceil(sutun) as f32 * (en + 8.0);
    kutu(p, Rect::from_min_size(bas, vec2(w, boy)), 16.0, beyaz(0.02), beyaz(0.06));
    let mut c = None;
    for i in 0..logo::LOGOLAR.len() + ek {
        let r = Rect::from_min_size(bas + vec2(13.0 + (i % sutun) as f32 * (en + 8.0), 13.0 + (i / sutun) as f32 * (en + 8.0)), Vec2::splat(en));
        let q = r.center();
        let hazir = i.checked_sub(ek).map(|i| &logo::LOGOLAR[i]);
        let bu = match hazir {
            Some(l) => ozel.is_none() && secili == Some(l.0),
            None if i == 0 => ozel.is_none() && secili.is_none(),
            None => ozel.is_some(),
        };
        let t = tus(ui, r, ("logo-sec", i));
        let u = uzeri(ui, &t);
        let (dolgu, cizgi) = if bu { (say(MOR, 0.1), say(MOR, 0.45)) } else { (beyaz(ara(0.02, 0.04, u)), beyaz(ara(0.06, 0.14, u))) };
        kutu(p, r, 12.0, dolgu, cizgi);
        let ad = match hazir {
            Some(l) => {
                logo::rozet(p, q, 24.0, Some(l.0), None, l.1);
                l.1
            }
            None if i == 0 => {
                logo::rozet(p, q, 24.0, None, None, isim);
                m("fields.logoFallback")
            }
            None => {
                if ozel.is_some() {
                    logo::rozet(p, q, 24.0, None, ozel, isim);
                } else {
                    simge(p, simge::RESIM, q, 16.0, 2.0, MOR);
                }
                m("fields.customLogo")
            }
        };
        // Pencerede seçili logonun köşesinde tik durur
        if bu && !dosya {
            let q = r.right_top() + vec2(-13.0, 13.0);
            p.circle_filled(q, 8.0, MOR);
            simge(p, simge::TIK, q, 12.0, 2.0, Color32::WHITE);
        }
        if t.clicked() {
            c = Some(match hazir {
                Some(l) => LogoSecim::Hazir(l.0),
                None if i == 0 => LogoSecim::Harf,
                None => LogoSecim::Dosya,
            });
        }
        t.on_hover_text(ad);
    }
    (c, boy)
}

/// Kısayolun ekranda görünen hali.
pub fn kisayol_yazisi(s: &str) -> String {
    match s {
        "MouseBack" => m("fields.mouseBack").into(),
        "MouseForward" => m("fields.mouseForward").into(),
        "MouseMiddle" => m("fields.mouseMiddle").into(),
        _ => s.replace("Control", "Ctrl").replace("Command", "Win"),
    }
}
/// Bu karede bir kısayol kutusu tuş bekliyor mu? Beklerken genel kısayollar askıya alınır.
pub fn yakalama_id() -> Id {
    Id::unique("kisayol-yakalama")
}

/// Tuş ya da fare düğmesi bekleyen kutu. Atanamayan tuşta hata anahtarı döner.
pub fn kisayol_kutusu(ui: &mut Ui, r: Rect, ad: &str, deger: &mut String, ipucu: &str, fare: bool) -> Option<&'static str> {
    let id = Id::unique(("kisayol", ad));
    let c = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if c.clicked() {
        c.request_focus();
    }
    let odak = c.has_focus();
    let p = ui.painter().clone();
    yazi_kutusu(&p, r, odak);
    let mut hata = None;
    let mut yazi = kisayol_yazisi(deger);
    if odak {
        let kare = ui.ctx().cumulative_frame_nr();
        ui.memory_mut(|m| {
            m.data.insert_temp(yakalama_id(), kare);
            m.set_focus_lock_filter(id, EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true });
        });
        let (olaylar, d) = ui.input_mut(|i| (std::mem::take(&mut i.events), i.modifiers));
        let mut bitti = false;
        for o in olaylar {
            match o {
                Event::Key { key, physical_key, pressed: true, modifiers: d, .. } => {
                    let yalin = !d.ctrl && !d.alt && !d.shift;
                    if yalin && matches!(key, Key::Backspace | Key::Delete) {
                        deger.clear();
                    } else if yalin && key == Key::Escape {
                        bitti = true;
                    } else {
                        // Harf ve rakamda klavye düzeninin verdiği tuş, işaretlerde (Shift+1 gibi) tuşun yeri geçerlidir
                        let harf = matches!(key.name().as_bytes(), [c] if c.is_ascii_alphanumeric());
                        let ad = match if harf { key } else { physical_key.unwrap_or(key) } {
                            Key::OpenBracket => "BracketLeft",
                            Key::CloseBracket => "BracketRight",
                            Key::Backtick => "Backquote",
                            Key::Equals => "Equal",
                            k => k.name(),
                        };
                        let bas = [(d.ctrl, "Control+"), (d.alt, "Alt+"), (d.shift, "Shift+")].into_iter().filter(|x| x.0).map(|x| x.1).collect::<String>();
                        match crate::kasa::kisayol::coz(&format!("{bas}{ad}")).filter(|_| !crate::sistem::win_basili()) {
                            Some(s) => (*deger, bitti) = (s, true),
                            None => hata = Some("errors.shortcutReserved"),
                        }
                    }
                }
                Event::PointerButton { button, pressed: true, .. } if fare => {
                    let ad = match button {
                        PointerButton::Middle => "MouseMiddle",
                        PointerButton::Extra1 => "MouseBack",
                        PointerButton::Extra2 => "MouseForward",
                        _ => continue,
                    };
                    (*deger, bitti) = (ad.into(), true);
                }
                // Ctrl+C, X ve V tuş olarak değil bu olaylarla gelir
                Event::Copy | Event::Cut | Event::Paste(_) => hata = Some("errors.shortcutReserved"),
                _ => {}
            }
        }
        let basili = [(d.ctrl, "Ctrl"), (d.alt, "Alt"), (d.shift, "Shift")].into_iter().filter(|x| x.0).map(|x| x.1).collect::<Vec<_>>().join("+");
        if !basili.is_empty() {
            yazi = format!("{basili} +");
        }
        if bitti {
            ui.memory_mut(|m| m.surrender_focus(id));
        }
    }
    let dolu = !deger.is_empty();
    let bos = yazi.is_empty();
    let renk = if bos { SILIK } else { INK };
    let g = kesik(&p, if bos { ipucu } else { &yazi }, f(13.0, K::Normal), renk, r.width() - if dolu { 74.0 } else { 49.0 });
    simge(&p, simge::KLAVYE, pos2(r.left() + 20.0, r.center().y), 16.0, 2.0, SOLUK);
    p.galley(pos2(r.left() + 36.3, r.center().y - g.size().y / 2.0), g, renk);
    if dolu && ikon_dugme(ui, pos2(r.right() - 20.0, r.center().y), ("kisayol-sil", ad), simge::CARPI, 13.0, SOLUK, m("fields.clearShortcut")) {
        deger.clear();
    }
    hata
}

fn yeni_kayit() -> &'static str {
    if yazilar::turkce() { "Yeni kayıt" } else { "New entry" }
}
fn kaydet_tusu(ui: &Ui) -> bool {
    ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::S))
}
fn kacis(ui: &Ui, fr: &mut Form) {
    if fr.acik.is_some() && ui.input(|i| i.key_pressed(Key::Escape)) {
        fr.acik = None;
    }
}
fn yildiz_dugmesi(ui: &Ui, q: Pos2, fr: &mut Form, yeni: bool, e: &mut Option<Eylem>) {
    let c = tus(ui, Rect::from_center_size(q, Vec2::splat(32.0)), "yildizla");
    if fr.k.yildiz {
        yildiz(ui.painter(), q, 16.0, MOR);
    } else {
        simge(ui.painter(), simge::YILDIZ, q, 16.0, 2.0, SOLUK.lerp_to_gamma(INK, uzeri(ui, &c)));
    }
    if c.clicked() {
        fr.k.yildiz = !fr.k.yildiz;
        if !yeni {
            *e = Some(Eylem::Yildizla(fr.k.id.clone()));
        }
    }
    c.on_hover_text(m(if fr.k.yildiz { "passwords.unfavorite" } else { "passwords.favorite" }));
}

/// Küçük mod: başlık alanlarla birlikte kayar, düğmeler altta sabit durur.
#[allow(clippy::too_many_arguments)]
fn dar_detay(ui: &mut Ui, r: Rect, fr: &mut Form, v: &Veri, kopya: &str, yeni: bool, kaydet: &str, e: &mut Option<Eylem>) {
    // Yeni kayıtta tek ve tam boy düğme, düzenlemede iki küçük düğme
    let alt = Rect::from_min_max(pos2(r.left(), r.bottom() - if yeni { 73.0 } else { 61.0 }), r.max);
    let alan = Rect::from_min_max(r.min, pos2(r.right(), alt.top()));
    let (sol, w) = (r.left() + 21.0, r.width() - 46.0);
    super::liste::kaydir(ui, alan, ("form", fr.k.id.clone()), |ui| {
        let y = ui.cursor().top() + 16.0;
        let p = ui.painter().clone();
        if ikon_dugme(ui, pos2(sol + 16.0, y + 16.0), "geri", simge::GERI, 16.0, SOLUK, m("quickAdd.back")) {
            *e = Some(Eylem::Git(Hedef::Kapat));
        }
        yildiz_dugmesi(ui, pos2(sol + w - 16.0, y + 16.0), fr, yeni, e);
        let boy = if yeni {
            baslik_yaz(&p, sol + 40.0, y + 16.0, yeni_kayit(), 14.0);
            49.0
        } else {
            aralikli(&p, pos2(sol + w - 44.0, y + 10.5), Align2::RIGHT_CENTER, m("edit.title"), f(14.0, K::Yari), INK, -0.35);
            let g = kesik(&p, &fr.ilk.servis, f(11.0, K::Normal), SOLUK, w - 88.0);
            p.galley(pos2(sol + w - 44.0 - g.size().x, y + 33.0 - g.size().y / 2.0), g, SOLUK);
            58.5
        };
        yatay(&p, Rangef::new(sol, sol + w), y + boy - 0.5);
        let bas = pos2(sol, y + boy + 23.0);
        let boy = bas.y + fr.ciz(ui, bas, w, v, kopya, e) + if yeni { 21.0 } else { 16.0 } - ui.cursor().top();
        ui.allocate_space(vec2(alan.width(), boy));
    });
    yatay(ui.painter(), r.x_range(), alt.top() + 0.5);
    let (pay, ust, boy) = if yeni { (21.0, 17.0, 40.0) } else { (17.0, 13.0, 36.0) };
    let (x, y, w) = (alt.left() + pay, alt.top() + ust, alt.width() - 2.0 * pay);
    let mut k = Rect::from_min_size(pos2(x, y), vec2(w, boy));
    if !yeni {
        let sil = Rect::from_min_size(k.min, vec2((w - 8.0) / 2.0, 36.0));
        k.min.x = sil.right() + 8.0;
        if dugme(ui, sil, "sil", simge::COP, m("passwords.deleteEntry"), Tur::Tehlike) {
            *e = Some(Eylem::Ac(Pencere::Sil(fr.k.id.clone())));
        }
    }
    if dugme(ui, k, "kaydet", simge::KILIT, kaydet, Tur::Ana) || kaydet_tusu(ui) {
        *e = Some(Eylem::Kaydet);
    }
    kacis(ui, fr);
}

impl Uygulama {
    /// Açık kaydın detayı ya da (`Ekle` bölümünde) yeni kayıt formu.
    pub(super) fn detay(&mut self, ui: &mut Ui, r: Rect) {
        let yeni = self.bolum == Bolum::Ekle;
        let mut e: Option<Eylem> = None;
        let Self { kasa, form, ekle, kopya, .. } = self;
        let (Some(v), Some(fr)) = (kasa.veri(), if yeni { ekle } else { form }) else { return };
        let kopya = kopya.as_ref().map_or("", |k| &k.0);
        let kaydet = m(if yeni { "quickAdd.save" } else { "edit.save" });
        if r.width() < 480.0 {
            dar_detay(ui, r, fr, v, kopya, yeni, kaydet, &mut e);
            self.yap(ui.ctx(), e);
            return;
        }
        let p = ui.painter().clone();
        let kenar = 24.0;
        let ust = 84.0;
        let y = r.top() + ust / 2.0;
        // Yazı satırları geniş ekranda aşırı uzamasın
        let w = (r.width() - 2.0 * kenar).min(760.0);
        let sol = r.center().x - w / 2.0;
        let mut x = sol;
        if ikon_dugme(ui, pos2(x + 10.0, y), "geri", simge::GERI, 18.0, SOLUK, m("quickAdd.back")) {
            e = Some(Eylem::Git(Hedef::Kapat));
        }
        x += 34.0;
        let boy = 48.0;
        logo::rozet_kutu(&p, Rect::from_min_size(pos2(x, y - boy / 2.0), Vec2::splat(boy)), fr.k.logo.as_deref(), fr.k.ozel_logo.as_deref(), &fr.k.servis);
        x += boy + 14.0;
        let (ad, alt) = if yeni { (yeni_kayit(), "quickAdd.badge") } else { (fr.k.servis.as_str(), "edit.title") };
        let g = kesik(&p, ad, f(17.0, K::Yari), INK, sol + w - 40.0 - x);
        p.galley(pos2(x, y - 9.0 - g.size().y / 2.0), g, INK);
        yaz_sol(&p, x, y + 12.0, m(alt), f(12.0, K::Normal), SOLUK);
        yildiz_dugmesi(ui, pos2(sol + w - 14.0, y), fr, yeni, &mut e);
        yatay(&p, r.x_range(), r.top() + ust);

        let alt = Rect::from_min_max(pos2(r.left(), r.bottom() - 60.0), r.max);
        let alan = Rect::from_min_max(pos2(r.left(), r.top() + ust + 1.0), pos2(r.right(), alt.top()));
        super::liste::kaydir(ui, alan, ("form", fr.k.id.clone()), |ui| {
            let bas = pos2(sol, ui.cursor().top() + 20.0);
            let boy = fr.ciz(ui, bas, w, v, kopya, &mut e);
            ui.allocate_space(vec2(alan.width(), boy + 44.0));
        });
        yatay(&p, r.x_range(), alt.top());
        let d = |sagda: bool, w2: f32| Rect::from_min_size(pos2(if sagda { sol + w - w2 } else { sol }, alt.center().y - 18.0), vec2(w2, 36.0));
        let kw = dugme_eni(&p, simge::KILIT, kaydet) + 8.0;
        if !yeni {
            let sil = m("passwords.deleteEntry");
            let sw = dugme_eni(&p, simge::COP, sil) + 6.0;
            if dugme(ui, d(false, sw), "sil", simge::COP, sil, Tur::Tehlike) {
                e = Some(Eylem::Ac(Pencere::Sil(fr.k.id.clone())));
            }
        }
        if dugme(ui, d(true, kw), "kaydet", simge::KILIT, kaydet, Tur::Ana) || kaydet_tusu(ui) {
            e = Some(Eylem::Kaydet);
        }
        kacis(ui, fr);
        self.yap(ui.ctx(), e);
    }
}
