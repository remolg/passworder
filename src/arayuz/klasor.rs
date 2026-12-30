//! Klasörler: solda klasör listesi, sağda (küçük modda aynı yerde) klasörün kayıtları.
use super::*;
use crate::kasa::veri::kucuk;
use liste::{arama, bos, kart, kaydir, sirala, tutamak, tutamak_y};

impl Uygulama {
    pub(super) fn klasor_listesi(&mut self, ui: &mut Ui, r: Rect) {
        let mut e = None;
        let Self { kasa, klasor, klasor_arama, suruk, arama_odak, .. } = self;
        let Some(v) = kasa.veri() else { return };
        let p = ui.painter().clone();
        baslik_yaz(&p, r.left() + 21.0, r.top() + 32.0, m("folders.title"), 14.0);
        let yeni = || Some(Eylem::Ac(Pencere::Klasor { id: String::new(), ad: String::new(), logo: None }));
        let w = dugme_eni(&p, simge::ARTI, m("passwords.new"));
        if dugme(ui, Rect::from_min_size(pos2(r.right() - 21.0 - w, r.top() + 16.0), vec2(w, 32.0)), "klasor-yeni", simge::ARTI, m("passwords.new"), Tur::Ana) {
            e = yeni();
        }
        let mut y = r.top() + 60.0;
        let c = arama(ui, Rect::from_min_size(pos2(r.left() + 21.0, y), vec2(r.width() - 42.0, 40.0)), Id::unique("klasor-arama"), klasor_arama);
        if std::mem::take(arama_odak) {
            c.request_focus();
        }
        y += 52.0;
        yatay(&p, r.x_range().shrink(21.0), y + 0.5);
        let alan = Rect::from_min_max(pos2(r.left(), y + 1.0), r.max);
        let a = kucuk(klasor_arama.trim());
        let gor: Vec<usize> = (0..v.klasorler.len()).filter(|i| a.is_empty() || kucuk(&v.klasorler[*i].ad).contains(&a)).collect();
        if gor.is_empty() {
            if v.klasorler.is_empty() {
                if bos(ui, alan.with_max_y(alan.bottom() - 20.0), simge::KLASOR, m("folders.emptyTitle"), m("folders.emptyDescription"), Some((simge::ARTI, m("folders.create")))) {
                    e = yeni();
                }
            } else if bos(ui, alan.with_max_y(alan.bottom() - 20.0), simge::ARA, m("passwords.noResultsTitle"), m("passwords.noResultsDescription"), Some(("", m("passwords.clearFilters")))) {
                klasor_arama.clear();
            }
            return self.yap(ui.ctx(), e);
        }
        kaydir(ui, alan, "klasorler", |ui| {
            let (_, t) = ui.allocate_space(vec2(alan.width(), gor.len() as f32 * 80.0 + 24.0));
            let yer = |i: usize| Rect::from_min_size(pos2(alan.left() + 21.0, t.top() + 14.0 + i as f32 * 80.0), vec2(alan.width() - 42.0, 80.0));
            let oge: Vec<_> = gor.iter().map(|i| (v.klasorler[*i].id.as_str(), false)).collect();
            let ham: Vec<_> = v.klasorler.iter().map(|k| k.id.as_str()).collect();
            let (yerler, birak) = sirala(ui, "klasorler", &oge, &ham, &yer, suruk);
            if let Some((id, once)) = birak {
                e = Some(Eylem::KlasorTasi(id, once));
            }
            for (i, q) in yerler {
                if !ui.is_rect_visible(q) {
                    continue;
                }
                let k = &v.klasorler[gor[i]];
                let secili = klasor.as_ref() == Some(&k.id);
                let c = tus(ui, q, ("klasor", &k.id));
                let p = ui.painter();
                if yer(i) != q && ui.input(|i| i.pointer.primary_down()) && suruk.is_some() {
                    kutu(p, q, 14.0, h(0x1c2645), say(MOR, 0.4));
                } else if secili {
                    p.rect_filled(q.shrink2(vec2(0.0, 4.0)), 14.0, say(MOR, 0.12));
                } else {
                    p.rect_filled(q.shrink2(vec2(0.0, 4.0)), 14.0, beyaz(0.02 * uzeri(ui, &c)));
                }
                logo::rozet_kutu(p, Rect::from_center_size(pos2(q.left() + 32.0, q.center().y), Vec2::splat(48.0)), k.logo.as_deref(), None, &k.ad);
                let g = kesik(p, &k.ad, f(13.0, K::Yari), INK, q.width() - 112.0);
                p.galley(pos2(q.left() + 68.0, q.center().y - 12.0 - g.size().y / 2.0), g, INK);
                let n = v.kayitlar.iter().filter(|x| x.klasor.as_ref() == Some(&k.id)).count();
                yaz_sol(p, q.left() + 68.0, q.center().y + 13.0, &md("common.itemsCount", "count", n), f(11.0, K::Normal), SOLUK);
                if a.is_empty() && v.klasorler.len() > 1 {
                    tutamak(ui, pos2(q.right() - 20.0, q.center().y - 18.5), q, &k.id, "klasorler", &oge, "folders.reorderFolder", suruk);
                }
                if c.clicked() {
                    e = Some(Eylem::Git(Hedef::Klasor(Some(k.id.clone()))));
                }
            }
        });
        self.yap(ui.ctx(), e);
    }

    pub(super) fn klasor_ici(&mut self, ui: &mut Ui, r: Rect, geri: bool) {
        let mut e = None;
        let Self { kasa, klasor, suruk, kopya, .. } = self;
        let Some(v) = kasa.veri() else { return };
        let Some(k) = klasor.as_deref().and_then(|i| v.klasor(i)) else {
            *klasor = None;
            return;
        };
        let p = ui.painter().clone();
        let genis = r.width() >= 480.0;
        let (ust, kenar) = if genis { (84.0, 24.0) } else { (119.0, 21.0) };
        let y = r.top() + if genis { 42.0 } else { 37.5 };
        let mut x = r.left() + kenar;
        if geri {
            if ikon_dugme(ui, pos2(x + 18.0, y), "klasor-geri", simge::GERI, 16.0, SOLUK, m("quickAdd.back")) {
                e = Some(Eylem::Git(Hedef::Klasor(None)));
            }
            x += 48.0;
        }
        let logo_boy = if genis { 48.0 } else { 40.0 };
        logo::rozet_kutu(&p, Rect::from_min_size(pos2(x, y - logo_boy / 2.0), Vec2::splat(logo_boy)), k.logo.as_deref(), None, &k.ad);
        x += logo_boy + 12.0;
        // Geniş ekranda düğmeler sağda, dar ekranda ekle düğmesi alt satırda
        let mut sag = r.right() - kenar;
        let ekle = m("folders.addEntry");
        let q = if genis {
            let w = dugme_eni(&p, simge::ARTI, ekle);
            sag -= w + 8.0;
            Rect::from_min_size(pos2(sag + 8.0, y - 16.0), vec2(w, 32.0))
        } else {
            Rect::from_min_size(pos2(r.left() + kenar, r.top() + 75.0), vec2(r.width() - 2.0 * kenar, 32.0))
        };
        if dugme(ui, q, "klasor-ekle", simge::ARTI, ekle, Tur::Ana) {
            e = Some(Eylem::Git(Hedef::Yeni(Some(k.id.clone()))));
        }
        if ikon_dugme(ui, pos2(sag - 18.0, y), "klasor-duzenle", simge::KALEM, 16.0, SOLUK, m("folders.editFolder")) {
            e = Some(Eylem::Ac(Pencere::Klasor { id: k.id.clone(), ad: k.ad.clone(), logo: k.logo.clone() }));
        }
        sag -= 40.0;
        let hepsi: Vec<usize> = (0..v.kayitlar.len()).filter(|i| v.kayitlar[*i].klasor.as_ref() == Some(&k.id)).collect();
        let g = kesik(&p, &k.ad, f(15.0, K::Yari), INK, sag - x);
        p.galley(pos2(x, y - 11.0 - g.size().y / 2.0), g, INK);
        yaz_sol(&p, x, y + 13.5, &md("common.itemsCount", "count", hepsi.len()), f(11.0, K::Normal), SOLUK);
        yatay(&p, r.x_range().shrink(if genis { 0.0 } else { kenar }), r.top() + ust + 0.5);

        let alan = Rect::from_min_max(pos2(r.left(), r.top() + ust + 1.0), r.max);
        if hepsi.is_empty() && !genis {
            let g = paragraf(&p, m("folders.emptyFolderDescription"), f(11.0, K::Normal), SOLUK, 230.0f32.min(alan.width() - 2.0 * kenar - 34.0), 20.0);
            let k = Rect::from_min_size(alan.min + vec2(kenar, 12.0), vec2(alan.width() - 2.0 * kenar, 260.0));
            kutu(&p, k, 14.0, beyaz(0.02), beyaz(0.06));
            let (orta, ust) = (k.center().x, k.center().y - (59.5 + g.size().y) / 2.0);
            simge(&p, simge::ANAHTAR, pos2(orta, ust + 10.0), 20.0, 2.0, MOR);
            yaz(&p, pos2(orta, ust + 41.0), Align2::CENTER_CENTER, m("folders.emptyFolderTitle"), f(13.0, K::Orta), INK);
            ortali(&p, pos2(orta, ust + 59.5), &g);
            return self.yap(ui.ctx(), e);
        }
        if hepsi.is_empty() {
            if bos(ui, alan, simge::KLASOR_ACIK, m("folders.emptyFolderTitle"), m("folders.emptyFolderDescription"), Some((simge::ARTI, ekle))) {
                e = Some(Eylem::Git(Hedef::Yeni(Some(k.id.clone()))));
            }
            return self.yap(ui.ctx(), e);
        }
        let sutun = if alan.width() >= 540.0 { 2 } else { 1 };
        let (ky, adim, ara) = (11.0, 105.0, 24.0);
        kaydir(ui, alan, ("klasor-ici", &k.id), |ui| {
            let kw = (alan.width() - 2.0 * kenar - (sutun - 1) as f32 * ara) / sutun as f32;
            let (_, t) = ui.allocate_space(vec2(alan.width(), hepsi.len().div_ceil(sutun) as f32 * adim + 2.0 * ky));
            let yer = |i: usize| Rect::from_min_size(pos2(alan.left() + kenar + (i % sutun) as f32 * (kw + ara), t.top() + ky + (i / sutun) as f32 * adim), vec2(kw, adim));
            let oge: Vec<_> = hepsi.iter().map(|i| (v.kayitlar[*i].id.as_str(), false)).collect();
            let ham: Vec<_> = oge.iter().map(|o| o.0).collect();
            let (yerler, birak) = sirala(ui, "klasor-ici", &oge, &ham, &yer, suruk);
            if let Some((id, once)) = birak {
                e = Some(Eylem::KlasorIciTasi(id, once));
            }
            let son = yerler.len();
            for (n, (i, q)) in yerler.into_iter().enumerate() {
                if !ui.is_rect_visible(q) {
                    continue;
                }
                let k = &v.kayitlar[hepsi[i]];
                let elde = suruk.is_some() && n + 1 == son;
                if elde {
                    kutu(ui.painter(), q.expand2(vec2(9.0, 0.0)), 14.0, h(0x1c2645), say(MOR, 0.4));
                } else if i >= sutun {
                    yatay(ui.painter(), q.x_range(), q.top() + 0.5);
                }
                let cok = hepsi.len() > 1;
                if let Some(x) = kart(ui, q, k, v, false, cok, false, kopya.as_ref().map_or("", |k| &k.0)) {
                    e = Some(x);
                }
                if cok {
                    tutamak(ui, pos2(q.right() - 16.0, tutamak_y(q, k)), q, &k.id, "klasor-ici", &oge, "folders.reorderEntry", suruk);
                }
            }
        });
        self.yap(ui.ctx(), e);
    }
}
