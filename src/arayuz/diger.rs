//! Şifre oluşturucu, denetim ve çöp kutusu.
use super::*;
use crate::kasa::{uret, veri::Kayit};
use liste::kaydir;

/// Ortadaki okunur genişlikte sütun; dar pencerede iki yanda 21'er boşluk kalır.
pub fn orta_sutun(r: Rect, en_cok: f32) -> Rect {
    let w = (r.width() - 42.0).min(en_cok);
    Rect::from_center_size(r.center(), vec2(w, r.height()))
}
/// Üretilen şifrenin gücü: 1–5 ve bit sayısı.
fn guc(s: uret::Secenek) -> (usize, u32) {
    let havuz: u32 = [24, 25, 8, 22].iter().zip(s.kume).filter(|x| x.1).map(|x| x.0).sum();
    let bit = (s.uzunluk as f32 * (havuz.max(1) as f32).log2()).round() as u32;
    (1 + [40, 60, 85, 110].iter().filter(|x| bit >= **x).count(), bit)
}

/// `etiket_yaz`ın ince yazılı hali; `y` yazının üst kenarı.
fn ince_etiket(p: &Painter, x: f32, y: f32, s: &str) {
    aralikli(p, pos2(x, y + 6.0), Align2::LEFT_CENTER, &buyuk(s), f(10.0, K::Normal), SOLUK, 1.6);
}
/// Denetim ve çöp kutusu satırlarındaki logo.
fn kucuk_logo(p: &Painter, r: Rect, k: &Kayit) {
    p.rect_filled(r, 12.0, beyaz(0.03));
    logo::rozet(p, r.center(), 20.0, k.logo.as_deref(), k.ozel_logo.as_deref(), &k.servis);
}
/// Ortada simge, başlık ve kısa açıklama.
fn sade_bos(ui: &Ui, r: Rect, ikon: &str, renk: Color32, baslik: &str, aciklama: &str) {
    let p = ui.painter();
    let mut b = TextFormat::simple(f(12.0, K::Normal), SOLUK);
    b.line_height = Some(24.0);
    let mut is = text::LayoutJob::single_section(aciklama.into(), b);
    is.wrap.max_width = 220.0;
    is.halign = Align::Center;
    let g = p.layout_job(is);
    // Üstte 16, altta 20 boşluklu alanın ortası
    let mut q = pos2(r.center().x, r.center().y - 2.0 - (77.0 + g.size().y) / 2.0);
    simge(p, ikon, q + vec2(0.0, 16.0), 32.0, 2.0, renk);
    yaz(p, q + vec2(0.0, 58.0), Align2::CENTER_CENTER, baslik, f(14.0, K::Orta), INK);
    q.y += 77.0;
    p.galley(q, g, SOLUK);
}
/// Büyük beyaz topuzlu anahtar.
fn buyuk_anahtar(ui: &Ui, r: Rect, id: &str, acik: bool) -> bool {
    let a = ui.ctx().animate_bool(Id::unique(("anahtar", id)), acik);
    let c = tus(ui, r, id);
    let p = ui.painter();
    p.rect_filled(r, r.height() / 2.0, beyaz(0.08).lerp_to_gamma(MOR, a));
    p.circle_filled(pos2(lerp(r.left() + 12.0..=r.right() - 12.0, a), r.center().y), 10.0, Color32::WHITE);
    c.clicked()
}

impl Uygulama {
    pub(super) fn uretici(&mut self, ui: &mut Ui, r: Rect) {
        let mut s = self.tercih.uret;
        if self.uretilen.is_empty() {
            self.uretilen = uret::uret(s);
        }
        let mut e = None;
        let k = orta_sutun(r, 560.0);
        let (x, w) = (k.left(), k.width() - 4.0);
        let kopyalandi = self.kopya.as_ref().is_some_and(|k| k.0 == "uret");
        let kopya_simge = if kopyalandi { simge::TIK } else { simge::KOPYA };
        let alan = Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - 73.0));
        kaydir(ui, alan, "uretici", |ui| {
            let bas = ui.cursor().min;
            let p = ui.painter().clone();
            let y = bas.y;
            let q = Rect::from_min_size(pos2(x, y + 21.0), Vec2::splat(40.0));
            kutu(&p, q, 14.0, say(MOR, 0.04), say(MOR, 0.12));
            simge(&p, simge::DEGNEK, q.center(), 20.0, 2.0, MOR);
            ince_etiket(&p, x + 52.0, y + 20.0, m("generator.badge"));
            baslik_yaz(&p, x + 52.0, y + 51.5, m("generator.title"), 14.0);
            if ikon_dugme(ui, pos2(x + w - 16.0, y + 36.0), "uret-kopya", kopya_simge, 16.0, if kopyalandi { MOR } else { SOLUK }, m("generator.copyPassword")) {
                e = Some(Eylem::Kopyala(self.uretilen.clone(), "uret".into()));
            }
            if ikon_dugme(ui, pos2(x + w - 52.0, y + 36.0), "uret-yenile", simge::YENILE, 16.0, SOLUK, m("generator.refresh")) {
                self.uretilen = uret::uret(s);
            }
            // Şifre ve gücü
            let mut b = TextFormat::simple(f(23.0, K::Kod), MOR);
            b.line_height = Some(28.0);
            let mut is = text::LayoutJob::single_section(self.uretilen.clone(), b);
            is.wrap = text::TextWrapping { max_width: w, break_anywhere: true, ..Default::default() };
            let g = p.layout_job(is);
            let y = y + 82.0 + g.size().y;
            p.galley(pos2(x, bas.y + 85.0), g, MOR);
            let (puan, bit) = guc(s);
            let ad = m(["strength.veryWeak", "strength.weak", "strength.medium", "strength.strong", "strength.veryStrong"][puan - 1]);
            aralikli(&p, pos2(x, y + 27.5), Align2::LEFT_CENTER, &buyuk(ad), f(11.0, K::Normal), MOR, 1.76);
            aralikli(&p, pos2(x + w, y + 27.5), Align2::RIGHT_CENTER, &buyuk(&md("generator.bits", "count", bit)), f(11.0, K::Normal), SOLUK, 1.76);
            let pw = (w - 32.0) / 5.0;
            for i in 0..5 {
                let q = Rect::from_min_size(pos2(x + i as f32 * (pw + 8.0), y + 46.5), vec2(pw, 3.0));
                p.rect_filled(q, 1.5, if i < puan { MOR } else { beyaz(0.06) });
            }
            let cizgi = Rangef::new(x, x + w);
            yatay(&p, cizgi, y + 74.0);
            // Uzunluk
            ince_etiket(&p, x, y + 98.3, m("generator.length"));
            yaz(&p, pos2(x + w, y + 108.4), Align2::RIGHT_CENTER, &s.uzunluk.to_string(), f(15.0, K::Kod), INK);
            let (sol, sag, cy) = (x + 7.0, x + w - 7.0, y + 138.5);
            let c = ui.interact(Rect::from_min_max(pos2(x, cy - 12.0), pos2(x + w, cy + 12.0)), Id::unique("uzunluk"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
            if c.has_focus() {
                ui.memory_mut(|m| m.set_focus_lock_filter(c.id, EventFilter { horizontal_arrows: true, ..Default::default() }));
                let (sag, sol) = ui.input(|i| (i.num_presses(Key::ArrowRight), i.num_presses(Key::ArrowLeft)));
                s.uzunluk = (s.uzunluk + sag).saturating_sub(sol).clamp(8, 48);
            }
            if let Some(q) = c.interact_pointer_pos() {
                c.request_focus();
                s.uzunluk = (8.0 + ((q.x - sol) / (sag - sol)).clamp(0.0, 1.0) * 40.0).round() as usize;
            }
            let tx = sol + (s.uzunluk.clamp(8, 48) - 8) as f32 / 40.0 * (sag - sol);
            let serit = Rect::from_min_size(pos2(x, cy - 1.5), vec2(w, 3.0));
            p.rect_filled(serit, 1.5, beyaz(0.08));
            p.rect_filled(serit.with_max_x(tx), 1.5, MOR);
            p.circle_filled(pos2(tx, cy), 7.0, MOR);
            yaz_sol(&p, x, y + 160.0, "8", f(11.0, K::Normal), SOLUK);
            yaz(&p, pos2(x + w, y + 159.0), Align2::RIGHT_CENTER, "48", f(11.0, K::Normal), SOLUK);
            // Karakter kümeleri
            let kumeler = [("generator.uppercase", "A-Z"), ("generator.lowercase", "a-z"), ("generator.numbers", "0-9"), ("generator.symbols", "!@#$%")];
            for (i, (ad, ornek)) in kumeler.into_iter().enumerate() {
                let q = y + 192.5 + i as f32 * 77.5;
                yatay(&p, cizgi, q + 0.5);
                yaz_sol(&p, x, q + 29.0, m(ad), f(15.0, K::Orta), INK);
                yaz_sol(&p, x, q + 53.5, ornek, f(12.0, K::Normal), SOLUK);
                if buyuk_anahtar(ui, Rect::from_min_size(pos2(x + w - 44.0, q + 27.3), vec2(44.0, 24.0)), ad, s.kume[i]) {
                    // En az bir küme açık kalmalı
                    if s.kume.iter().filter(|x| **x).count() > 1 || !s.kume[i] {
                        s.kume[i] = !s.kume[i];
                    } else {
                        e = Some(Eylem::Hata("errors.passwordGroupRequired"));
                    }
                }
            }
            ui.allocate_rect(Rect::from_min_max(bas, pos2(r.right(), y + 523.0)), Sense::hover());
        });
        // Altta sabit duran düğmeler
        let p = ui.painter().clone();
        yatay(&p, r.x_range(), alan.bottom() + 0.5);
        let y = alan.bottom() + 17.0;
        let kw = en(&p, m("generator.copy"), f(14.0, K::Orta)) + 42.0;
        if dugme(ui, Rect::from_min_size(pos2(x, y), vec2(kw, 40.0)), "uret-kopya2", kopya_simge, m("generator.copy"), Tur::Duz) {
            e = Some(Eylem::Kopyala(self.uretilen.clone(), "uret".into()));
        }
        if dugme(ui, Rect::from_min_max(pos2(x + kw + 12.0, y), pos2(k.right(), y + 40.0)), "uret-kullan", simge::DEGNEK, m("generator.apply"), Tur::Ana) {
            e = Some(Eylem::Kullan(self.uretilen.clone()));
        }
        if s != self.tercih.uret {
            self.tercih.uret = s;
            self.uretilen = uret::uret(s);
            self.uret_yaz = true;
        }
        if self.uret_yaz && !ui.input(|i| i.pointer.any_down()) {
            self.uret_yaz = false;
            self.tercih.yaz();
        }
        self.yap(ui.ctx(), e);
    }

    pub(super) fn denetim(&mut self, ui: &mut Ui, r: Rect) {
        let mut e = None;
        let Some(v) = self.kasa.veri() else { return };
        let (zayif, gruplar) = uret::denetle(&v.kayitlar);
        let k = orta_sutun(r, 640.0);
        let x = k.left();
        let p = ui.painter().clone();
        let n = zayif.len() + gruplar.len();
        baslik_yaz(&p, x, r.top() + 26.5, m("nav.health"), 14.0);
        let ozet = if n == 0 { m("health.allClear").to_string() } else { md("health.summary", "count", n) };
        yaz_sol(&p, x, r.top() + 49.0, &ozet, f(11.0, K::Normal), SOLUK);
        let alan = Rect::from_min_max(pos2(r.left(), r.top() + 57.5), r.max);
        if n == 0 {
            sade_bos(ui, alan, simge::KALKAN_UYARI, MOR, m("health.emptyTitle"), m("health.emptyDescription"));
            return;
        }
        // İçerik sığmıyorsa sağda kaydırma çubuğuna yer kalır
        let mut boy = 36.0;
        if !gruplar.is_empty() {
            boy += 18.0 + gruplar.iter().map(|g| 54.5 + g.len() as f32 * 56.0).sum::<f32>();
        }
        if !zayif.is_empty() {
            boy += 22.0 + zayif.len() as f32 * 56.0 + if gruplar.is_empty() { 0.0 } else { 20.0 };
        }
        let w = k.width() - if boy > alan.height() { 4.0 } else { 0.0 };
        kaydir(ui, alan, "denetim", |ui| {
            let bas = ui.cursor().min;
            let mut y = bas.y + 16.0;
            let p = ui.painter().clone();
            let mut satir = |ui: &Ui, q: Rect, k: &Kayit, grup: usize| {
                let c = tus(ui, q, ("denetim", grup, &k.id));
                let p = ui.painter();
                p.rect_filled(q, 12.0, beyaz(0.04 * uzeri(ui, &c)));
                let b = Rect::from_min_size(q.min + vec2(8.0, 10.0), Vec2::splat(32.0));
                kucuk_logo(p, b, k);
                let tw = q.width() - 58.0;
                let g = kesik(p, &k.servis, f(13.0, K::Orta), INK, tw);
                p.galley(pos2(q.left() + 50.0, q.top() + 17.5 - g.size().y / 2.0), g, INK);
                let g = kesik(p, if k.kullanici.is_empty() { "—" } else { &k.kullanici }, f(11.0, K::Normal), SOLUK, tw);
                p.galley(pos2(q.left() + 50.0, q.top() + 35.5 - g.size().y / 2.0), g, SOLUK);
                if c.clicked() {
                    e = Some(Eylem::Git(Hedef::Kayit(k.id.clone())));
                }
            };
            let baslik = |y: &mut f32, ikon: &str, ad: &str| {
                simge(&p, ikon, pos2(x + 8.0, *y + 9.0), 16.0, 2.0, MOR);
                aralikli(&p, pos2(x + 24.0, *y + 8.5), Align2::LEFT_CENTER, ad, f(12.0, K::Yari), MOR, -0.3);
                *y += 26.0;
            };
            if !gruplar.is_empty() {
                baslik(&mut y, simge::KOPYA, m("health.reusedTitle"));
                for (i, g) in gruplar.iter().enumerate() {
                    let boy = 46.0 + g.len() as f32 * 56.0;
                    kutu(&p, Rect::from_min_size(pos2(x, y), vec2(w, boy)), 14.0, beyaz(0.02), beyaz(0.06));
                    yaz_sol(&p, x + 13.0, y + 20.6, &md("health.reusedCount", "count", g.len()), f(11.0, K::Normal), SOLUK);
                    for (n, j) in g.iter().enumerate() {
                        satir(ui, Rect::from_min_size(pos2(x + 13.0, y + 36.9 + n as f32 * 56.0), vec2(w - 26.0, 52.0)), &v.kayitlar[*j], i + 1);
                    }
                    y += boy + 8.0;
                }
                y += 12.0;
            }
            if !zayif.is_empty() {
                baslik(&mut y, simge::UYARI, m("health.weakTitle"));
                for j in &zayif {
                    satir(ui, Rect::from_min_size(pos2(x, y), vec2(w, 52.0)), &v.kayitlar[*j], 0);
                    y += 56.0;
                }
                y -= 4.0;
            } else {
                y -= 20.0;
            }
            ui.allocate_rect(Rect::from_min_max(bas, pos2(r.right(), y + 20.0)), Sense::hover());
        });
        self.yap(ui.ctx(), e);
    }

    pub(super) fn cop_kutusu(&mut self, ui: &mut Ui, r: Rect) {
        let mut e = None;
        let Some(v) = self.kasa.veri() else { return };
        let k = orta_sutun(r, 640.0);
        let x = k.left();
        let p = ui.painter().clone();
        let bosmu = v.cop.is_empty();
        let ust = if bosmu { 18.0 } else { 32.0 };
        let y = r.top() + 16.0 + ust / 2.0;
        let gw = 20.0 + en(&p, m("common.back"), f(12.0, K::Normal));
        let c = tus(ui, Rect::from_min_size(pos2(x, y - 12.0), vec2(gw, 24.0)), "cop-geri");
        let renk = SOLUK.lerp_to_gamma(INK, uzeri(ui, &c));
        simge(&p, simge::GERI, pos2(x + 7.0, y), 14.0, 2.0, renk);
        yaz_sol(&p, x + 20.0, y, m("common.back"), f(12.0, K::Normal), renk);
        if c.clicked() {
            e = Some(Eylem::Git(Hedef::Cop(false)));
        }
        baslik_yaz(&p, x, r.top() + 38.5 + ust, m("passwords.trash"), 14.0);
        let alan = Rect::from_min_max(pos2(r.left(), r.top() + 49.0 + ust), r.max);
        if bosmu {
            sade_bos(ui, alan, simge::COP, SOLUK, m("passwords.trashEmpty"), m("passwords.trashEmptyDescription"));
            return self.yap(ui.ctx(), e);
        }
        let bw = en(&p, m("passwords.emptyTrash"), f(12.0, K::Orta)) + 26.0;
        if dugme(ui, Rect::from_min_size(pos2(k.right() - bw, y - 16.0), vec2(bw, 32.0)), "cop-bosalt", "", m("passwords.emptyTrash"), Tur::Tehlike) {
            e = Some(Eylem::Ac(Pencere::CopuBosalt));
        }
        let boy = v.cop.len() as f32 * 114.0 + 28.0;
        let w = k.width() - if boy > alan.height() { 4.0 } else { 0.0 };
        kaydir(ui, alan, "cop", |ui| {
            let (_, t) = ui.allocate_space(vec2(alan.width(), boy));
            for (i, s) in v.cop.iter().enumerate() {
                let q = Rect::from_min_size(pos2(x, t.top() + 16.0 + i as f32 * 114.0), vec2(w, 106.0));
                if !ui.is_rect_visible(q) {
                    continue;
                }
                let (p, k) = (ui.painter(), &s.kayit);
                kutu(p, q, 14.0, beyaz(0.02), beyaz(0.06));
                kucuk_logo(p, Rect::from_min_size(q.min + vec2(13.0, 13.0), Vec2::splat(36.0)), k);
                let g = kesik(p, &k.servis, f(13.0, K::Orta), INK, w - 72.0);
                p.galley(pos2(q.left() + 59.0, q.top() + 22.5 - g.size().y / 2.0), g, INK);
                let kalan = form::tarih(&s.tarih);
                let g = kesik(p, &kalan, f(11.0, K::Normal), SOLUK, w - 72.0);
                p.galley(pos2(q.left() + 59.0, q.top() + 40.5 - g.size().y / 2.0), g, SOLUK);
                let yarim = (w - 34.0) / 2.0;
                let d = Rect::from_min_size(q.min + vec2(13.0, 61.0), vec2(yarim, 32.0));
                if dugme(ui, d, ("geri-al", i), simge::GERI_AL, m("passwords.restoreEntry"), Tur::Ana) {
                    e = Some(Eylem::GeriAl(k.id.clone()));
                }
                if dugme(ui, d.translate(vec2(yarim + 8.0, 0.0)), ("kalici-sil", i), simge::COP, m("passwords.purgeEntry"), Tur::Tehlike) {
                    e = Some(Eylem::Ac(Pencere::KaliciSil(k.id.clone())));
                }
            }
        });
        self.yap(ui.ctx(), e);
    }
}
