//! Ayarlar: genel, pencere, güvenlik ve yedek sekmeleri.
use super::*;
use crate::sistem;
use liste::kaydir;
use zeroize::Zeroize;

const KOSELER: [&str; 9] = [
    "settings.windowAnchorTopLeft",
    "settings.windowAnchorTopCenter",
    "settings.windowAnchorTopRight",
    "settings.windowAnchorCenterLeft",
    "settings.windowAnchorCenter",
    "settings.windowAnchorCenterRight",
    "settings.windowAnchorBottomLeft",
    "settings.windowAnchorBottomCenter",
    "settings.windowAnchorBottomRight",
];

/// Ayar satırı: üstünde ayırıcı, solda simge, başlık. `y` başlığın altına iner; başlığın dikey ortası döner.
fn satir(ui: &Ui, x: f32, w: f32, y: &mut f32, ilk: bool, ikon: &str, ad: &str, boy: f32) -> f32 {
    let p = ui.painter();
    if !ilk {
        yatay(p, Rangef::new(x, x + w), *y);
        *y += 1.0;
    }
    simge(p, ikon, pos2(x + 8.0, *y + 30.0), 16.0, 2.0, MOR);
    let orta = *y + 20.0 + boy / 2.0;
    yaz_sol(p, x + 28.0, orta - 0.5, ad, f(14.0, K::Orta), INK);
    *y += 20.0 + boy;
    orta
}
/// Simgeli, büyük harfli bölüm başlığı ile açıklaması; `y` açıklamanın altına iner.
fn bolum(ui: &Ui, x: f32, w: f32, y: &mut f32, ikon: &str, ad: &str, acik: &str) {
    let p = ui.painter();
    simge(p, ikon, pos2(x + 8.0, *y + 28.0), 16.0, 2.0, MOR);
    aralikli(p, pos2(x + 24.0, *y + 26.6), Align2::LEFT_CENTER, &buyuk(ad), f(10.0, K::Normal), SOLUK, 1.6);
    let g = paragraf(p, acik, f(12.0, K::Normal), INK, w, 24.0);
    let boy = g.size().y;
    p.galley(pos2(x, *y + 48.0), g, INK);
    *y += 48.0 + boy;
}
/// Açılır listenin kapalı kutusu; listenin kendisi `acilir_liste` ile en üste çizilir.
fn acilir_kutu(ui: &Ui, r: Rect, id: &str, yazi: &str, acik: bool) -> bool {
    let c = tus(ui, r, ("acilir", id));
    let p = ui.painter();
    kutu(p, r, 12.0, beyaz(if acik { 0.05 } else { 0.04 }), if acik { say(MOR, 0.5) } else { beyaz(0.06) });
    let g = kesik(p, yazi, f(13.0, K::Orta), INK, r.width() - 50.0);
    p.galley(pos2(r.left() + 13.0, r.center().y - 0.5 - g.size().y / 2.0), g, INK);
    let ok = pos2(r.right() - 21.0, r.center().y);
    simge::simge_don(p, simge::OK_ASAGI, ok, 16.0, 2.0, if acik { MOR } else { SOLUK }, if acik { std::f32::consts::PI } else { 0.0 });
    c.clicked()
}
/// Açık listenin kapladığı yer.
fn liste_yeri(k: Rect, n: usize) -> Rect {
    Rect::from_min_size(pos2(k.left(), k.bottom() + 8.0), vec2(k.width(), 8.0 + n as f32 * 37.5))
}
fn acilir_liste(ui: &Ui, r: Rect, id: &str, yazilar: &[String], secili: Option<usize>) -> Option<usize> {
    ui.interact(r, Id::unique(("acilir-zemin", id)), Sense::click());
    let p = ui.painter();
    golge(p, r, 12.0, 18, 40, Color32::from_black_alpha(115));
    kutu(p, r, 12.0, h(0x10192d), beyaz(0.08));
    let mut secim = None;
    for (i, s) in yazilar.iter().enumerate() {
        let q = Rect::from_min_size(pos2(r.left() + 5.0, r.top() + 5.0 + i as f32 * 37.5), vec2(r.width() - 10.0, 35.5));
        let c = tus(ui, q, ("acilir-oge", id, i));
        let var = secili == Some(i);
        let u = uzeri(ui, &c);
        if !var {
            p.rect_filled(q, 10.0, beyaz(0.04 * u));
        }
        yaz_sol(p, q.left() + 12.0, q.center().y, s, f(13.0, K::Orta), if var { MOR } else { SOLUK.lerp_to_gamma(INK, u) });
        if var {
            simge(p, simge::TIK, pos2(q.right() - 20.0, q.center().y), 16.0, 2.0, MOR);
        }
        if c.clicked() {
            secim = Some(i);
        }
    }
    secim
}

impl Uygulama {
    pub(super) fn ayarlar(&mut self, ui: &mut Ui, r: Rect) {
        let Some(v) = self.kasa.veri() else { return };
        let (eski, cop) = (v.ayar, v.cop.len());
        let mut a = eski;
        let mut e = None;
        let k = diger::orta_sutun(r, 640.0);
        let (x, w) = (k.left(), k.width());
        let p = ui.painter().clone();
        baslik_yaz(&p, x, r.top() + 26.5, m("settings.title"), 14.0);
        let sekmeler = [("settings.tabGeneral", simge::DUNYA), ("settings.tabWindow", simge::IGNE), ("settings.tabSecurity", simge::KALKAN_TIK), ("settings.tabBackup", simge::DISK)];
        let serit = Rect::from_min_size(pos2(x, r.top() + 49.0), vec2(w, 56.5));
        kutu(&p, serit, 14.0, beyaz(0.03), beyaz(0.06));
        let sw = (w - 22.0) / 4.0;
        for (i, (ad, ikon)) in sekmeler.into_iter().enumerate() {
            let q = Rect::from_min_size(serit.min + vec2(5.0 + i as f32 * (sw + 4.0), 5.0), vec2(sw, 46.5));
            let c = tus(ui, q, ("sekme", i));
            let (var, u) = (self.ayar_sekme == i, uzeri(ui, &c));
            if var {
                golge(&p, q, 10.0, 8, 18, say(MOR, 0.22));
                p.rect_filled(q, 10.0, MOR);
            } else {
                p.rect_filled(q, 10.0, beyaz(0.04 * u));
            }
            let renk = if var { Color32::WHITE } else { SOLUK.lerp_to_gamma(INK, u) };
            simge(&p, ikon, pos2(q.center().x, q.top() + 15.0), 14.0, 2.0, renk);
            yaz(&p, pos2(q.center().x, q.top() + 31.0), Align2::CENTER_CENTER, m(ad), f(10.0, K::Orta), renk);
            if c.clicked() && !var {
                self.ayar_sekme = i;
                self.ayar_acik = None;
                self.ana_degis = Default::default();
            }
        }
        let alan = Rect::from_min_max(pos2(r.left(), serit.bottom()), r.max);
        // Kaydırma çubuğu dar pencerede içerikten 4 piksel alır.
        let gw = if r.width() < 640.0 { w - 4.0 } else { w };
        kaydir(ui, alan, ("ayar", self.ayar_sekme), |ui| {
            let bas = ui.cursor().min;
            let mut y = bas.y;
            match self.ayar_sekme {
                0 => self.ayar_genel(ui, x, gw, &mut y, &mut a, cop, &mut e),
                1 => self.ayar_pencere(ui, x, w, &mut y),
                2 => self.ayar_guvenlik(ui, x, w, &mut y),
                _ => self.ayar_yedek(ui, x, w, &mut y, &mut e),
            }
            ui.allocate_rect(Rect::from_min_max(bas, pos2(r.right(), y + if self.ayar_sekme == 0 { 19.0 } else { 20.0 })), Sense::hover());
        });
        if a != eski {
            let s = self.kasa.ayarla(a);
            if self.sonuc(s, "notice.settingsSaved") && a.tr != eski.tr {
                yazilar::dil(a.tr);
                self.tercih.tr = a.tr;
                self.tercih.yaz();
                self.bildir(m("notice.settingsSaved"));
                if let Some(s) = &self.sistem {
                    s.tepsiyi_yenile();
                }
            }
        }
        self.yap(ui.ctx(), e);
    }

    #[allow(clippy::too_many_arguments)]
    fn ayar_genel(&mut self, ui: &mut Ui, x: f32, w: f32, y: &mut f32, a: &mut crate::kasa::veri::Ayar, cop: usize, e: &mut Option<Eylem>) {
        let dk = [1.0, 3.0, 5.0, 10.0, 15.0, 30.0];
        let sn = [15.0, 30.0, 45.0, 60.0, 90.0, 120.0];
        let ms = [250, 500, 1000, 2000];
        let secenekler: [(&str, &str, &str, Vec<String>, Option<usize>); 4] = [
            ("dk", simge::SAYAC, "settings.autoLockLabel", dk.map(|n| md("common.minutesShort", "count", n)).into(), dk.iter().position(|n| *n == a.kilit_dk)),
            ("sn", simge::PANO, "settings.clipboardLabel", sn.map(|n| md("common.secondsShort", "count", n)).into(), sn.iter().position(|n| *n == a.pano_sn)),
            ("ms", simge::KLAVYE, "settings.autotypeDelayLabel", ms.map(|n| md("settings.autotypeDelayMs", "count", n)).into(), ms.iter().position(|n| *n == a.yazma_ms)),
            ("dil", simge::DUNYA, "settings.languageLabel", vec![m("common.english").into(), m("common.turkish").into()], Some(a.tr as usize)),
        ];
        // Eski sürümden listede olmayan bir değer gelmişse kutu boş kalmaz
        let gecerli = [md("common.minutesShort", "count", a.kilit_dk), md("common.secondsShort", "count", a.pano_sn), md("settings.autotypeDelayMs", "count", a.yazma_ms), String::new()];
        let mut acik_yer = None;
        for (i, (id, ikon, ad, yazi, secili)) in secenekler.iter().enumerate() {
            if i == 3 {
                if self.anahtarli(ui, x, w, y, simge::KLAVYE, "settings.autotypeEnterLabel", a.yazma_enter) {
                    a.yazma_enter = !a.yazma_enter;
                }
                if self.anahtarli(ui, x, w, y, simge::SAYAC, "settings.openAtLoginLabel", self.tercih.acilista) {
                    let yeni = !self.tercih.acilista;
                    if self.deneme || sistem::acilista(yeni) {
                        self.tercih.acilista = yeni;
                        self.tercih.yaz();
                        self.bildir(m("notice.settingsSaved"));
                    } else {
                        self.hata("errors.unexpected");
                    }
                }
            }
            satir(ui, x, w, y, i == 0, ikon, m(ad), 21.0);
            let k = Rect::from_min_size(pos2(x + 28.0, *y + 12.0), vec2(w - 28.0, 41.5));
            let acik = self.ayar_acik == Some(i);
            let deger = secili.map_or(&gecerli[i], |s| &yazi[s]);
            if acilir_kutu(ui, k, id, deger, acik) {
                self.ayar_acik = (!acik).then_some(i);
            }
            if acik {
                acik_yer = Some((i, k));
            }
            *y += 73.5;
        }
        // Çöp kutusu
        let ust = *y + 21.0;
        satir(ui, x, w, y, false, simge::COP, m("settings.trashLabel"), 32.0);
        let (p, ac) = (ui.painter().clone(), m("settings.openTrash"));
        let sayi = if cop > 0 { cop.to_string() } else { String::new() };
        let (aw, bw) = (en(&p, ac, f(12.0, K::Orta)), en(&p, &sayi, f(12.0, K::Orta)));
        let dw = 24.0 + aw + if cop > 0 { 12.0 + bw } else { 0.0 };
        let q = Rect::from_min_size(pos2(x + w - dw, ust), vec2(dw, 32.0));
        let c = tus(ui, q, "cop-ac");
        let u = uzeri(ui, &c);
        p.rect_filled(q, 8.0, beyaz(0.04 * u));
        yaz_sol(&p, q.left() + 12.0, q.center().y, ac, f(12.0, K::Orta), SOLUK.lerp_to_gamma(INK, u));
        yaz_sol(&p, q.right() - 12.0 - bw, q.center().y, &sayi, f(12.0, K::Orta), MOR);
        if c.clicked() {
            *e = Some(Eylem::Git(Hedef::Cop(true)));
        }
        self.aciklama(ui, x, w, y, m("settings.trashDescription"));
        // Açık liste en son: altındaki satırların üstünde durur
        if let Some((i, k)) = acik_yer {
            let (id, _, _, yazi, secili) = &secenekler[i];
            let r = liste_yeri(k, yazi.len());
            let secim = acilir_liste(ui, r, id, yazi, *secili);
            match (i, secim) {
                (0, Some(s)) => a.kilit_dk = dk[s],
                (1, Some(s)) => a.pano_sn = sn[s],
                (2, Some(s)) => a.yazma_ms = ms[s],
                (3, Some(s)) => a.tr = s == 1,
                _ => {}
            }
            let disari = ui.input(|g| g.pointer.any_pressed() && g.pointer.interact_pos().is_some_and(|q| !r.contains(q) && !k.contains(q)));
            if secim.is_some() || disari || ui.input(|g| g.key_pressed(Key::Escape)) {
                self.ayar_acik = None;
            }
            *y = y.max(r.bottom() - 20.0);
        }
    }

    fn ayar_pencere(&mut self, ui: &mut Ui, x: f32, w: f32, y: &mut f32) {
        // Konum seçici: üçe üç ızgara
        satir(ui, x, w, y, true, simge::IGNE, m("settings.windowPositionLabel"), 21.0);
        let r = Rect::from_min_size(pos2(x + 28.0, *y + 12.0), vec2(148.0, 100.0));
        kutu(ui.painter(), r, 14.0, beyaz(0.03), beyaz(0.08));
        for i in 0..9u8 {
            let q = Rect::from_min_size(r.min + vec2(9.0 + 55.0 * (i % 3) as f32, 9.0 + 31.0 * (i / 3) as f32), Vec2::splat(20.0));
            let c = tus(ui, q, ("kose", i));
            let u = uzeri(ui, &c);
            if self.tercih.kose == Some(i) {
                ui.painter().rect_filled(q.expand(3.0), 11.0, say(MOR, 0.28));
                ui.painter().rect_filled(q, 8.0, MOR);
            } else {
                ui.painter().rect_filled(q, 8.0, beyaz(ara(0.08, 0.16, u)));
            }
            if c.clicked() {
                self.tercih.kose = Some(i);
                self.tercih.yaz();
                self.yasla();
                self.bildir(m("notice.settingsSaved"));
            }
            c.on_hover_text(m(KOSELER[i as usize]));
        }
        if let Some(k) = self.tercih.kose {
            yaz_sol(ui.painter(), r.right() + 16.0, r.center().y, m(KOSELER[k as usize]), f(13.0, K::Orta), INK);
        }
        *y = r.bottom() + 20.0;
        let orta = satir(ui, x, w, y, false, simge::KILIT, m("settings.windowLockLabel"), 24.0);
        if anahtar(ui, Rect::from_min_size(pos2(x + w - 44.0, orta - 12.0), vec2(44.0, 24.0)), "pencere-kilit", self.tercih.kilitli) {
            self.tercih.kilitli = !self.tercih.kilitli;
            self.tercih.yaz();
            self.bildir(m("notice.settingsSaved"));
        }
        self.aciklama(ui, x, w, y, m("settings.windowLockDescription"));
        satir(ui, x, w, y, false, simge::KLAVYE, m("settings.showShortcutLabel"), 21.0);
        let mut s = self.tercih.goster.clone();
        let q = Rect::from_min_size(pos2(x + 28.0, *y + 12.0), vec2(w - 28.0, 40.0));
        match form::kisayol_kutusu(ui, q, "goster", &mut s, m("settings.showShortcutPlaceholder"), false) {
            Some(h) => self.hata(h),
            None => self.goster_ayarla(s),
        }
        let g = paragraf(ui.painter(), m("settings.showShortcutHint"), f(11.0, K::Normal), SOLUK, w - 28.0, 20.0);
        *y = q.bottom() + 12.0 + g.size().y;
        ui.painter().galley(pos2(q.left(), q.bottom() + 12.0), g, SOLUK);
    }

    fn ayar_guvenlik(&mut self, ui: &mut Ui, x: f32, w: f32, y: &mut f32) {
        let orta = satir(ui, x, w, y, true, simge::KOD, m("settings.developerModeLabel"), 24.0);
        if anahtar(ui, Rect::from_min_size(pos2(x + w - 44.0, orta - 12.0), vec2(44.0, 24.0)), "gelistirici", self.tercih.gelistirici) {
            self.tercih.gelistirici = !self.tercih.gelistirici;
            self.tercih.yaz();
            self.ekran_koru(ui.ctx());
            self.bildir(m("notice.settingsSaved"));
        }
        self.aciklama(ui, x, w, y, m("settings.developerModeDescription"));
        *y += 8.0;
        bolum(ui, x, w, y, simge::KILIT, m("settings.masterPasswordLabel"), m("settings.masterPasswordDescription"));
        *y += 23.0;
        let alanlar = [
            ("settings.currentPasswordLabel", "settings.currentPasswordPlaceholder"),
            ("settings.newPasswordLabel", "settings.newPasswordPlaceholder"),
            ("settings.confirmNewPasswordLabel", "settings.confirmNewPasswordPlaceholder"),
        ];
        let mut gonder = false;
        for (i, (ad, ipucu)) in alanlar.into_iter().enumerate() {
            etiket_yaz(ui.painter(), x, *y, m(ad));
            let c = girdi(ui, Rect::from_min_size(pos2(x, *y + 25.0), vec2(w, 40.0)), Id::unique(("ana-degis", i)), &mut self.ana_degis.0[i], m(ipucu), 12.0, 12.0, true);
            gonder |= c.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            *y += 84.0;
        }
        gonder |= dugme(ui, Rect::from_min_size(pos2(x, *y - 7.0), vec2(w, 40.0)), "ana-degistir", simge::KILIT, m("settings.changePassword"), Tur::Ana);
        *y += 33.0;
        if gonder {
            let [simdiki, yeni, tekrar] = &self.ana_degis.0;
            let s = if simdiki.is_empty() {
                Err("errors.currentPasswordRequired")
            } else if yeni.is_empty() {
                Err("errors.newMasterPasswordRequired")
            } else if yeni.chars().count() < 8 {
                Err("errors.masterPasswordTooShort")
            } else if yeni != tekrar {
                Err("errors.masterPasswordMismatch")
            } else {
                self.kasa.ana_sifre_degistir(simdiki, yeni)
            };
            if self.sonuc(s, "notice.masterPasswordUpdated") {
                self.ana_degis.0.iter_mut().for_each(Zeroize::zeroize);
                pencere::yazilari_unut(ui.ctx());
            }
        }
    }

    fn ayar_yedek(&mut self, ui: &mut Ui, x: f32, w: f32, y: &mut f32, e: &mut Option<Eylem>) {
        let p = ui.painter().clone();
        bolum(ui, x, w, y, simge::KALKAN_TIK, m("settings.transferLabel"), m("settings.transferDescription"));
        *y += 16.0;
        let ogeler = [("settings.exportEntries", simge::INDIR), ("settings.importEntries", simge::YUKLE), ("settings.importExternal", simge::YUKLE)];
        for (i, (ad, ikon)) in ogeler.into_iter().enumerate() {
            let r = Rect::from_min_size(pos2(x, *y), vec2(w, 44.0));
            let c = tus(ui, r, ("yedek", i));
            p.rect_filled(r, 12.0, beyaz(0.04 * uzeri(ui, &c)));
            simge(&p, ikon, pos2(x + 22.0, r.center().y), 16.0, 2.0, MOR);
            yaz_sol(&p, x + 44.0, r.center().y - 1.0, m(ad), f(14.0, K::Orta), INK);
            if c.clicked() {
                let k = pencere::Kutular::default();
                *e = Some(Eylem::Ac(match i {
                    0 => Pencere::DisaAktar(k),
                    1 => Pencere::IceAktar(k),
                    _ => Pencere::Disaridan(k),
                }));
            }
            *y += 56.0;
        }
        *y += 12.0;
        yatay(&p, Rangef::new(x, x + w), *y);
        *y += 1.0;
        bolum(ui, x, w, y, simge::DISK, m("settings.storagePathLabel"), m("settings.storageEncryptedDescription"));
        let r = Rect::from_min_size(pos2(x, *y + 16.0), vec2(w, 40.0));
        let c = tus(ui, r, "kasa-klasoru");
        p.rect_filled(r, 10.0, say(h(0x232b3e), ara(0.5, 0.8, uzeri(ui, &c))));
        let (ad, renk) = (m("settings.openVaultFolder"), h(0xdfe2ec));
        let sol = r.center().x - (en(&p, ad, f(14.0, K::Orta)) + 24.0) / 2.0;
        simge(&p, simge::KLASOR_ACIK, pos2(sol + 8.0, r.center().y), 16.0, 2.0, renk);
        yaz_sol(&p, sol + 24.0, r.center().y - 1.0, ad, f(14.0, K::Orta), renk);
        if c.clicked() && !sistem::dosya_goster(self.kasa.yol()) {
            self.hata("errors.unexpected");
        }
        *y = r.bottom();
    }

    /// Başlığın altındaki soluk açıklama.
    fn aciklama(&self, ui: &Ui, x: f32, w: f32, y: &mut f32, s: &str) {
        let g = paragraf(ui.painter(), s, f(12.0, K::Normal), SOLUK, w - 28.0, 20.0);
        let boy = g.size().y;
        ui.painter().galley(pos2(x + 28.0, *y + 8.0), g, SOLUK);
        *y += boy + 28.0;
    }
    /// Altında aç/kapat anahtarı olan satır; basıldıysa true.
    #[allow(clippy::too_many_arguments)]
    fn anahtarli(&self, ui: &Ui, x: f32, w: f32, y: &mut f32, ikon: &str, ad: &'static str, var: bool) -> bool {
        satir(ui, x, w, y, false, ikon, m(ad), 21.0);
        let r = Rect::from_min_size(pos2(x + 28.0, *y + 12.0), vec2(44.0, 24.0));
        *y = r.bottom() + 22.0;
        anahtar(ui, r, ad, var)
    }
}
