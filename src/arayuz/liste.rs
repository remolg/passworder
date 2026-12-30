//! Kasa listesi, kayıt kartı ve sürükleyerek sıralama.
use super::*;
use crate::kasa::{totp, veri::Kayit};
use yazilar::{aranan_hal, sira_hali};

/// Süren sürükleme: hangi liste, hangi öğe, o anki sıra ve tutulan nokta.
pub struct Suruk {
    liste: &'static str,
    id: String,
    sira: Vec<String>,
    fark: Vec2,
}

/// Öğeleri yerlerine koyar, sürükleneni fareyle taşır. Bırakılınca (id, önüne geçeceği öğe) döner.
/// `oge`: görünen sıra ve öğenin grubu; öğe kendi grubunun dışına çıkamaz. `ham`: kasadaki sıra.
pub fn sirala(ui: &Ui, liste: &'static str, oge: &[(&str, bool)], ham: &[&str], yer: &dyn Fn(usize) -> Rect, suruk: &mut Option<Suruk>) -> (Vec<(usize, Rect)>, Option<(String, Option<String>)>) {
    let duz = || (0..oge.len()).map(|i| (i, yer(i))).collect::<Vec<_>>();
    let Some(s) = suruk.as_mut().filter(|s| s.liste == liste) else { return (duz(), None) };
    let bul = |id: &str| oge.iter().position(|o| o.0 == id);
    let (Some(ben), Some(q), true) = (bul(&s.id), ui.input(|i| i.pointer.latest_pos()), s.sira.len() == oge.len() && s.sira.iter().all(|x| bul(x).is_some())) else {
        *suruk = None;
        return (duz(), None);
    };
    let elde = yer(0).translate(q - s.fark - yer(0).min);
    let simdi = s.sira.iter().position(|x| *x == s.id).unwrap_or(0);
    let ayni = |x: &str| bul(x).is_some_and(|i| oge[i].1 == oge[ben].1);
    let uzak = |i: &usize| yer(*i).center().distance_sq(elde.center());
    let hedef = (0..s.sira.len()).filter(|i| ayni(&s.sira[*i])).min_by(|a, b| uzak(a).total_cmp(&uzak(b))).unwrap_or(simdi);
    if hedef != simdi {
        let x = s.sira.remove(simdi);
        s.sira.insert(hedef, x);
    }
    let koken = yer(0).min;
    let mut c: Vec<_> = Vec::new();
    for (n, id) in s.sira.iter().enumerate().filter(|x| *x.1 != s.id) {
        let t = yer(n);
        let a = |yon: &str, v: f32| ui.ctx().animate_value_with_time(Id::unique(("yer", liste, id, yon)), v, 0.16);
        let v = vec2(a("x", t.left() - koken.x), a("y", t.top() - koken.y));
        c.extend(bul(id).map(|i| (i, Rect::from_min_size(koken + v, t.size()))));
    }
    c.push((ben, elde));
    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    ui.ctx().request_repaint();
    if ui.input(|i| i.pointer.primary_down()) {
        // Kenara yaklaşınca liste kaysın
        let k = ui.clip_rect();
        let hiz = (k.top() + 40.0 - q.y).max(0.0) - (q.y - k.bottom() + 40.0).max(0.0);
        ui.scroll_with_delta_animation(vec2(0.0, hiz * 0.25), style::ScrollAnimation::none());
        return (c, None);
    }
    let s = suruk.take().unwrap();
    if s.sira.iter().zip(oge).all(|(a, b)| a == b.0) {
        return (duz(), None);
    }
    let sonraki = s.sira.get(hedef + 1).filter(|x| ayni(x)).cloned();
    let once = sonraki.or_else(|| {
        let onceki = s.sira.get(hedef.checked_sub(1)?)?;
        let i = ham.iter().position(|x| x == onceki)? + 1;
        ham[i..].iter().find(|x| **x != s.id).map(|x| x.to_string())
    });
    (c, Some((s.id, once)))
}

/// Sürükleme tutamağı; basılınca sürüklemeyi başlatır.
pub fn tutamak(ui: &Ui, orta: Pos2, kart: Rect, id: &str, liste: &'static str, oge: &[(&str, bool)], ipucu: &'static str, suruk: &mut Option<Suruk>) {
    let c = ui.interact(Rect::from_center_size(orta, vec2(24.0, 28.0)), Id::unique(("tutamak", liste, id)), Sense::drag()).on_hover_cursor(CursorIcon::Grab);
    simge(ui.painter(), simge::TUTAMAK, orta, if liste == "klasorler" { 14.0 } else { 16.0 }, 2.0, say(SOLUK, 0.65).lerp_to_gamma(INK, uzeri(ui, &c)));
    if c.drag_started() {
        let q = ui.input(|i| i.pointer.press_origin()).unwrap_or(orta);
        *suruk = Some(Suruk { liste, id: id.into(), sira: oge.iter().map(|o| o.0.to_string()).collect(), fark: q - kart.min });
    }
    c.on_hover_text(m(ipucu));
}

/// Satırdaki tutamağın dikey yeri; kod varsa ad satırı yukarıda durur.
pub fn tutamak_y(q: Rect, k: &Kayit) -> f32 {
    q.center().y - if totp::kod(&k.totp, 0).is_some() { 23.5 } else { 15.5 }
}

/// E-postanın yerel bölümünü gizler: `ali•••••@ornek.com`.
pub fn gizli_ad(s: &str) -> String {
    let Some((yerel, alan)) = s.split_once('@').filter(|x| x.0.chars().count() > 1) else { return s.into() };
    let n = yerel.chars().count();
    let acik = n.div_ceil(3).clamp(1, 3);
    format!("{}{}@{alan}", yerel.chars().take(acik).collect::<String>(), "•".repeat((n - acik).max(2)))
}

/// Süzgece uyan kayıtlar; yıldızlılar önce.
pub fn suz(v: &Veri, arama: &str, etiket: Option<&str>, yalniz_not: Option<bool>) -> Vec<usize> {
    let (a, etiket) = (aranan_hal(arama), etiket.map(aranan_hal));
    let uyar = |k: &Kayit| {
        if yalniz_not.is_some_and(|n| n != k.notlu) {
            return false;
        }
        if etiket.as_ref().is_some_and(|e| !k.etiketler.iter().any(|x| aranan_hal(x) == *e)) {
            return false;
        }
        if a.is_empty() {
            return true;
        }
        // Alanlar tek metin sayılır: "gmail ali" hem servise hem kullanıcı adına uyar
        let logo = k.logo.as_deref().unwrap_or("");
        let klasor = k.klasor.as_deref().and_then(|i| v.klasor(i)).map_or("", |k| &k.ad);
        let mut alanlar = vec![&k.servis, logo::ad(logo).unwrap_or(""), logo, klasor, &k.kullanici, &k.url, &k.notlar];
        alanlar.extend(k.etiketler.iter().map(String::as_str));
        alanlar.extend(k.anahtarlar.iter().map(|x| x.ad.as_str()));
        alanlar.retain(|x| !x.is_empty());
        aranan_hal(&alanlar.join(" ")).contains(&a)
    };
    let mut c: Vec<usize> = (0..v.kayitlar.len()).filter(|i| uyar(&v.kayitlar[*i])).collect();
    c.sort_by_key(|i| !v.kayitlar[*i].yildiz);
    c
}

pub fn dolu_kod(k: &str) -> String {
    format!("{} {}", &k[..k.len() / 2], &k[k.len() / 2..])
}

/// Kayıt satırı: rozet ve ad kaydı açar, kullanıcı adı, şifre ve kod satırları kopyalar.
/// Not kaydında bunların yerinde türü ve anahtar sayısı durur.
pub fn kart(ui: &Ui, r: Rect, k: &Kayit, v: &Veri, secili: bool, tutamakli: bool, klasor_ikonu: bool, kopya: &str) -> Option<Eylem> {
    let p = ui.painter();
    let mut e = None;
    if secili {
        p.rect_filled(r.expand2(vec2(9.0, -6.0)), 14.0, say(MOR, 0.12));
    }
    let l = Rect::from_min_size(pos2(r.left(), r.center().y - 35.5), Vec2::splat(72.0));
    let rozet = tus(ui, l, ("kart", &k.id));
    logo::rozet_kutu(p, l, k.logo.as_deref(), k.ozel_logo.as_deref(), &k.servis);
    let (x, son) = (l.right() + 12.0, r.right());
    let kodlu = totp::kod(&k.totp, chrono::Utc::now().timestamp_millis());
    let [y1, y2, y3] = if kodlu.is_some() { [-33.5, -7.5, 24.5] } else { [-25.5, 0.3, 24.5] }.map(|d| r.center().y + d);
    let mut sag = if tutamakli { 36.0 } else { 0.0 };
    if klasor_ikonu {
        if let Some(kl) = k.klasor.as_deref().and_then(|i| v.klasor(i)) {
            let q = pos2(son - sag - 16.0, y1 + 10.0);
            simge(p, simge::KLASOR, q, 14.0, 2.0, say(MOR, 0.85));
            ui.interact(Rect::from_center_size(q, Vec2::splat(28.0)), Id::unique(("kart-klasor", &k.id)), Sense::hover()).on_hover_text(&kl.ad);
        }
        sag += 32.0;
    }
    let g = kesik(p, &k.servis, f(14.0, K::Orta), Color32::PLACEHOLDER, son - sag - 12.0 - x - if k.yildiz { 18.0 } else { 0.0 });
    let w = g.size().x;
    // Yalnız adın kendisi renk değiştirir; satırın boş yerleri tepki vermez
    let ad = tus(ui, Rect::from_min_max(pos2(x, y1 - 10.0), pos2(x + w + if k.yildiz { 18.0 } else { 0.0 }, y1 + 10.0)), ("kart-ad", &k.id));
    if rozet.clicked() || ad.clicked() {
        e = Some(Eylem::Git(Hedef::Kayit(k.id.clone())));
    }
    p.galley(pos2(x, y1 - g.size().y / 2.0), g, INK.lerp_to_gamma(MOR, uzeri(ui, &ad)));
    if k.yildiz {
        yildiz(p, pos2(x + w + 12.0, y1 + 2.0), 12.0, MOR);
    }
    let mut satir = |y: f32, w: f32, ne: &str, ikon: &str, metin: &str, ipucu: &'static str| {
        let iz = format!("{}:{ne}", k.id);
        let c = tus(ui, Rect::from_min_max(pos2(x - 2.0, y - 10.0), pos2(x + w, y + 10.0)), ("kopya", &iz));
        let oldu = kopya == iz;
        let u = uzeri(ui, &c);
        let renk = if oldu { MOR } else { SOLUK.lerp_to_gamma(INK, u) };
        simge(p, if oldu { simge::TIK } else { ikon }, pos2(x + 7.0, y), 14.0, 2.0, renk);
        if c.clicked() {
            e = Some(Eylem::Kopyala(metin.into(), iz));
        }
        c.widget_info(|| WidgetInfo::labeled(Role::Button, true, m(ipucu)));
        renk
    };
    if k.kullanici.is_empty() && k.notlu {
        simge(p, simge::NOT, pos2(x + 7.0, y2), 14.0, 2.0, SOLUK);
        yaz_sol(p, x + 20.0, y2, m("passwords.note"), f(12.0, K::Normal), SOLUK);
    } else if k.kullanici.is_empty() {
        simge(p, simge::KISI, pos2(x + 7.0, y2), 14.0, 2.0, SILIK);
        yaz_sol(p, x + 20.0, y2, m("passwords.noUsername"), f(12.0, K::Normal), SILIK);
    } else {
        // Eskisi gibi: uzun ad noktalanmaz, kartın sonunda kesilir
        let g = p.layout_no_wrap(gizli_ad(&k.kullanici), f(12.0, K::Normal), Color32::PLACEHOLDER);
        let renk = satir(y2, (g.size().x + 26.0).min(son - x), "ad", simge::KISI, &k.kullanici, "passwords.copyUsername");
        let sinir = Rect::from_x_y_ranges(x..=son, p.clip_rect().y_range());
        p.with_clip_rect(p.clip_rect().intersect(sinir)).galley(pos2(x + 20.0, y2 - g.size().y / 2.0), g, renk);
    }
    // Şifre noktaları hep aynı sayıda: şifrenin uzunluğu listeden anlaşılmaz
    let adim = en(p, "•", f(11.0, K::Kod)) + 1.32;
    let kod_pay = 107.0;
    let yer = son - x - 20.0 - if kodlu.is_some() { kod_pay } else { 0.0 };
    if k.sifre.is_empty() {
        let n = k.anahtarlar.len();
        let yazi = match n {
            0 => m("passwords.noKeys").to_string(),
            1 => m("passwords.keyCountOne").to_string(),
            _ => md("passwords.keyCount", "count", n),
        };
        let renk = if n == 0 { SILIK } else { SOLUK };
        simge(p, simge::ANAHTAR, pos2(x + 7.0, y3), 14.0, 2.0, renk);
        yaz_sol(p, x + 20.0, y3, &yazi, f(12.0, K::Normal), renk);
    } else {
        let n = MASKE.chars().count().min((yer / adim).floor().max(1.0) as usize);
        let renk = satir(y3, 24.0 + n as f32 * adim, "sifre", simge::ANAHTAR, &k.sifre, "passwords.copyPassword");
        aralikli(p, pos2(x + 20.0, y3 + 1.0), Align2::LEFT_CENTER, &"•".repeat(n), f(11.0, K::Kod), renk, 1.32);
    }
    if let Some((kod, kalan)) = kodlu {
        let iz = format!("{}:totp", k.id);
        let c = tus(ui, Rect::from_min_max(pos2(son - kod_pay + 14.0, y3 - 16.0), pos2(son - 18.0, y3 + 16.0)), ("kopya", &iz));
        let oldu = kopya == iz;
        let u = uzeri(ui, &c);
        let renk = if oldu { MOR } else { INK.lerp_to_gamma(MOR, u) };
        halka(p, pos2(son - 8.0, y3 - 1.0), 6.5, kalan as f32 / 30.0);
        let yari = kod.len() / 2;
        for (s, d) in [(&kod[..yari], -8.0), (&kod[yari..], 8.0)] {
            aralikli(p, pos2(son - 56.0, y3 + d + 1.0), Align2::LEFT_CENTER, s, f(11.0, K::Kod), renk, 1.54);
        }
        simge(p, if oldu { simge::TIK } else { simge::KOPYA }, pos2(son - 78.0, y3), 14.0, 2.0, renk);
        if c.clicked() {
            e = Some(Eylem::Kopyala(kod, iz));
        }
        c.widget_info(|| WidgetInfo::labeled(Role::Button, true, m("fields.copyTotp")));
        ui.ctx().request_repaint_after(Duration::from_millis(1000 - chrono::Utc::now().timestamp_millis().rem_euclid(1000) as u64));
    }
    e
}

/// Ortalanmış başlık, açıklama ve isteğe bağlı düğme. Açıklaması yoksa üstünde ikon durur.
pub fn bos(ui: &Ui, r: Rect, ikon: &str, baslik: &str, aciklama: &str, dugme_: Option<(&str, &str)>) -> bool {
    let p = ui.painter();
    let x = r.center().x;
    if aciklama.is_empty() {
        let y = r.center().y;
        p.circle_filled(pos2(x, y - 50.0), 28.0, beyaz(0.03));
        simge(p, ikon, pos2(x, y - 50.0), 24.0, 2.0, MOR);
        yaz(p, pos2(x, y), Align2::CENTER_CENTER, baslik, f(15.0, K::Orta), INK);
        return false;
    }
    let klasor = ikon == simge::KLASOR;
    let g = paragraf(p, aciklama, f(12.0, K::Normal), SOLUK, (r.width() - 48.0).min(if klasor { 230.0 } else { 220.0 }), 24.0);
    let boy = if klasor { 76.0 } else { 0.0 } + 30.5 + g.size().y + if dugme_.is_some() { 52.0 } else { 0.0 };
    let mut y = r.center().y - boy / 2.0;
    if klasor {
        p.rect_filled(Rect::from_center_size(pos2(x, y + 28.0), Vec2::splat(56.0)), 16.0, beyaz(0.04));
        simge(p, ikon, pos2(x, y + 28.0), 24.0, 2.0, MOR);
        y += 76.0;
    }
    yaz(p, pos2(x, y + 11.0), Align2::CENTER_CENTER, baslik, f(15.0, K::Orta), INK);
    y += 30.5;
    ortali(p, pos2(x, y), &g);
    y += g.size().y + 20.0;
    dugme_.is_some_and(|(ikon, yazi)| {
        let w = dugme_eni(p, ikon, yazi);
        dugme(ui, Rect::from_min_size(pos2(x - w / 2.0, y), vec2(w, 32.0)), ("bos", yazi), ikon, yazi, if ikon == simge::ARTI { Tur::Ana } else { Tur::Duz })
    })
}

/// Arama kutusu.
pub fn arama(ui: &mut Ui, r: Rect, id: Id, s: &mut String) -> Response {
    let c = girdi(ui, r, id, s, m("passwords.searchPlaceholder"), 36.0, 12.0, false);
    simge(ui.painter(), simge::ARA, pos2(r.left() + 20.0, r.center().y), 16.0, 2.0, SOLUK);
    c
}

/// Dikey kaydırılan bölge.
pub fn kaydir<R>(ui: &mut Ui, r: Rect, id: impl std::hash::Hash + std::fmt::Debug, ic: impl FnOnce(&mut Ui) -> R) -> R {
    let mut c = ui.new_child(UiBuilder::new().max_rect(r).layout(Layout::top_down(Align::Min)));
    c.set_clip_rect(ui.clip_rect().intersect(r));
    c.spacing_mut().item_spacing = Vec2::ZERO;
    ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink(false)
        .scroll_source(scroll_area::ScrollSource { drag: scroll_area::DragScroll::Never, ..Default::default() })
        .show(&mut c, ic)
        .inner
}

impl Uygulama {
    pub(super) fn kasa_listesi(&mut self, ui: &mut Ui, r: Rect) {
        let mut e: Option<Eylem> = None;
        let Self { kasa, arama: aranan, etiket, etiket_acik, yalniz_not, suruk, form, kopya, arama_odak, tercih, .. } = self;
        let Some(v) = kasa.veri() else { return };
        let mut etiketler: Vec<&str> = v.kayitlar.iter().flat_map(|k| &k.etiketler).map(String::as_str).collect();
        // "İş" ile "iş" aynı etikettir; ilk yazılışı görünür
        let mut gorulen = std::collections::HashSet::new();
        etiketler.retain(|e| gorulen.insert(aranan_hal(e)));
        etiketler.sort_by_cached_key(|e| sira_hali(e));
        if etiket.as_deref().is_some_and(|e| !gorulen.contains(&aranan_hal(e))) {
            *etiket = None;
        }
        let p = ui.painter().clone();
        let (sol, sag, mut y) = (r.left() + 21.0, r.right() - 21.0, r.top() + 32.0);
        let baslik_en = baslik_yaz(&p, sol, y, m("nav.passwords"), 14.0);
        let w = dugme_eni(&p, simge::ARTI, m("passwords.new"));
        let d = Rect::from_min_size(pos2(sag - w, y - 16.0), vec2(w, 32.0));
        if dugme(ui, d, "yeni", simge::ARTI, m("passwords.new"), Tur::Ana) {
            e = Some(Eylem::Git(Hedef::Yeni(None)));
        }
        let mut bas = d.left() - 8.0;
        if !etiketler.is_empty() {
            let w = dugme_eni(&p, simge::OK_ASAGI, m("passwords.tags"));
            let d = Rect::from_min_size(pos2(bas - w, y - 16.0), vec2(w, 32.0));
            let ok = if *etiket_acik { simge::OK_YUKARI } else { simge::OK_ASAGI };
            if dugme(ui, d, "etiketler", ok, m("passwords.tags"), if etiket.is_some() { Tur::Secili } else { Tur::Duz }) {
                *etiket_acik = !*etiket_acik;
            }
            bas = d.left() - 8.0;
        }
        // Tür seçici: seçili olana yeniden basınca hepsi görünür; yer darsa yalnız simgeler kalır
        let turler = [(simge::ANAHTAR, "passwords.filterPasswords"), (simge::NOT, "passwords.filterNotes")];
        let enler = turler.map(|(_, ad)| en(&p, m(ad), f(12.0, K::Orta)) + 42.0);
        let yazili = bas - enler[0] - enler[1] > sol + baslik_en + 16.0;
        let enler = if yazili { enler } else { [34.0; 2] };
        let tk = Rect::from_min_max(pos2(bas - enler[0] - enler[1], y - 16.0), pos2(bas, y + 16.0));
        kutu(&p, tk, 10.0, beyaz(0.03), beyaz(0.08));
        for (i, (ikon, ad)) in turler.into_iter().enumerate() {
            let q = Rect::from_min_size(pos2(tk.left() + if i == 0 { 0.0 } else { enler[0] }, tk.top()), vec2(enler[i], 32.0)).shrink(3.0);
            let c = tus(ui, q, ("tur-suz", i));
            let bu = *yalniz_not == Some(i == 1);
            if bu {
                p.rect_filled(q, 7.0, say(MOR, 0.22));
            }
            let renk = if bu { INK } else { SOLUK.lerp_to_gamma(INK, uzeri(ui, &c)) };
            let x = if yazili { q.left() + 15.0 } else { q.center().x };
            simge(&p, ikon, pos2(x, y), 14.0, 2.0, if bu { MOR2 } else { renk });
            if yazili {
                yaz_sol(&p, x + 13.0, y, m(ad), f(12.0, K::Orta), renk);
            }
            if c.clicked() {
                *yalniz_not = (!bu).then_some(i == 1);
            }
            c.widget_info(|| WidgetInfo::selected(Role::Button, true, bu, m(ad)));
            if !yazili {
                c.on_hover_text(m(ad));
            }
        }
        let suzgec = !aranan.trim().is_empty() || etiket.is_some() || yalniz_not.is_some();
        y += 28.0;
        if *etiket_acik && !etiketler.is_empty() {
            // Çiplerin yeri önce hesaplanır, kart arkalarına çizilir; çok etiket kartın içinde kayar
            let en = sag - sol - 30.0;
            let (mut q, mut cipler) = (Pos2::ZERO, vec![]);
            for t in etiketler {
                let g = kesik(&p, &format!("#{t}"), f(10.0, K::Orta), Color32::PLACEHOLDER, en - 22.0);
                let w = g.size().x + 22.0;
                if q.x + w > en && q.x > 0.0 {
                    q = pos2(0.0, q.y + 33.0);
                }
                cipler.push((t, g, Rect::from_min_size(q, vec2(w, 25.0))));
                q.x += w + 8.0;
            }
            let boy = q.y + 25.0;
            let ust = y + if suzgec { 41.5 } else { 40.0 };
            let alan = Rect::from_min_max(pos2(sol + 13.0, ust), pos2(sag - 13.0, ust + boy.min(120.0)));
            let k = Rect::from_min_max(pos2(sol, y), pos2(sag, alan.bottom() + 13.0));
            kutu(&p, k, 14.0, beyaz(0.02), beyaz(0.06));
            let orta = (y + 13.0 + ust - 12.0) / 2.0;
            aralikli(&p, pos2(sol + 13.0, orta - 1.0), Align2::LEFT_CENTER, &buyuk(m("passwords.filterByTag")), f(10.0, K::Normal), SOLUK, 1.6);
            if suzgec {
                let g = kesik(&p, m("passwords.clearFilters"), f(11.0, K::Orta), MOR, 140.0);
                let q = Rect::from_min_size(pos2(sag - 13.0 - g.size().x, orta - g.size().y / 2.0), g.size());
                let c = tus(ui, q, "suzgec-temizle");
                p.galley(q.min, g, say(MOR, ara(1.0, 0.85, uzeri(ui, &c))));
                if c.clicked() {
                    aranan.clear();
                    (*etiket, *yalniz_not) = (None, None);
                }
            }
            kaydir(ui, alan, "etiketler", |ui| {
                let (_, ic) = ui.allocate_space(vec2(alan.width(), boy));
                for (t, g, q) in cipler {
                    let q = q.translate(ic.min.to_vec2());
                    let secili = etiket.as_deref().is_some_and(|e| aranan_hal(e) == aranan_hal(t));
                    let c = tus(ui, q, ("etiket", t));
                    let u = uzeri(ui, &c);
                    let (cizgi, renk) = if secili { (say(MOR, 0.45), MOR) } else { (beyaz(ara(0.06, 0.12, u)), SOLUK.lerp_to_gamma(INK, u)) };
                    kutu(ui.painter(), q, 12.5, if secili { Color32::TRANSPARENT } else { beyaz(0.03) }, cizgi);
                    ui.painter().galley(q.center() - g.size() / 2.0 - vec2(0.0, 1.0), g, renk);
                    if c.clicked() {
                        *etiket = (!secili).then(|| t.to_string());
                    }
                }
            });
            y = k.bottom() + 12.0;
        }
        let c = arama(ui, Rect::from_min_max(pos2(sol, y), pos2(sag, y + 40.0)), Id::unique("arama"), aranan);
        if std::mem::take(arama_odak) {
            c.request_focus();
        }
        y += 52.0;
        yatay(&p, Rangef::new(sol, sag), y + 0.5);
        let alan = Rect::from_min_max(pos2(r.left(), y + 1.0), r.max);
        let gorunen = suz(v, aranan, etiket.as_deref(), *yalniz_not);
        let suzgec = !aranan.trim().is_empty() || etiket.is_some() || yalniz_not.is_some();
        if gorunen.is_empty() {
            let (b, a, d) = if suzgec {
                ("passwords.noResultsTitle", "passwords.noResultsDescription", ("", m("passwords.clearFilters")))
            } else {
                ("passwords.emptyTitle", "passwords.emptyDescription", (simge::ARTI, m("passwords.createFirst")))
            };
            if bos(ui, alan.with_max_y(alan.bottom() - 20.0), if suzgec { simge::ARA } else { simge::KALKAN }, m(b), m(a), Some(d)) {
                if suzgec {
                    aranan.clear();
                    (*etiket, *yalniz_not) = (None, None);
                } else {
                    e = Some(Eylem::Git(Hedef::Yeni(None)));
                }
            }
        } else {
            let secili = form.as_ref().map(|f| f.k.id.as_str());
            let kopya = kopya.as_ref().map_or("", |k| &k.0);
            // Yer oldukça yan yana sütunlar; 360'lık listede tek sütun kalır
            let (en, ara) = (alan.width() - 46.0, 24.0);
            let sutun = ((en + ara) / (300.0 + ara)).floor().max(1.0) as usize;
            let kw = (en - (sutun - 1) as f32 * ara) / sutun as f32;
            // Yayılmış ve daralmış liste kendi kaydırma yerini ayrı tutar; kayıt kapanınca kalınan yere dönülür
            let ek = kaydir(ui, alan, ("kasa-listesi", secili.is_some()), |ui| {
                let (_, t) = ui.allocate_space(vec2(alan.width(), gorunen.len().div_ceil(sutun) as f32 * 105.0 + 19.0));
                let yer = |i: usize| Rect::from_min_size(pos2(alan.left() + 21.0 + (i % sutun) as f32 * (kw + ara), t.top() - 1.0 + (i / sutun) as f32 * 105.0), vec2(kw, 105.0));
                // Yayılmış listeden kayıt açılınca o kayıt daralan listede de görünsün
                let once = ui.data_mut(|d| std::mem::replace(d.get_temp_mut_or_default::<bool>(Id::unique("kasa-secili")), secili.is_some()));
                if let (false, Some(i)) = (once, gorunen.iter().position(|i| secili == Some(v.kayitlar[*i].id.as_str()))) {
                    ui.scroll_to_rect_animation(yer(i), Some(Align::Center), style::ScrollAnimation::none());
                }
                let oge: Vec<_> = gorunen.iter().map(|i| (v.kayitlar[*i].id.as_str(), v.kayitlar[*i].yildiz)).collect();
                let ham: Vec<_> = v.kayitlar.iter().map(|k| k.id.as_str()).collect();
                let (yerler, tasinan) = sirala(ui, "kasa", &oge, &ham, &yer, suruk);
                let mut e = tasinan.map(|(a, b)| Eylem::Tasi(a, b));
                let sirali = !suzgec && gorunen.len() > 1;
                for (i, q) in yerler {
                    if !ui.is_rect_visible(q) {
                        continue;
                    }
                    let k = &v.kayitlar[gorunen[i]];
                    // Masaüstünde satırın boş yeri de kaydı açar; kopyalanan satırlar bunun üstünde kalır
                    let bos_yer = tercih.masaustu.then(|| tus(ui, q, ("kart-bos", &k.id)));
                    if suruk.as_ref().is_some_and(|s| s.id == k.id) {
                        kutu(ui.painter(), q.expand2(vec2(9.0, 0.0)), 14.0, h(0x1c2645), say(MOR, 0.4));
                    } else if i >= sutun {
                        yatay(ui.painter(), q.x_range(), q.top() + 0.5);
                    }
                    let c = kart(ui, q, k, v, secili == Some(k.id.as_str()), sirali, true, kopya);
                    if sirali {
                        tutamak(ui, pos2(q.right() - 16.0, tutamak_y(q, k)), q, &k.id, "kasa", &oge, "passwords.reorder", suruk);
                    }
                    let ac = bos_yer.filter(Response::clicked).map(|_| Eylem::Git(Hedef::Kayit(k.id.clone())));
                    e = e.or(c).or(ac);
                }
                e
            });
            e = e.or(ek);
        }
        self.yap(ui.ctx(), e);
    }
}

#[test]
fn eposta_gizleme() {
    for (a, b) in [("ali.ornek@x.com", "ali••••••@x.com"), ("ab@x.com", "a••@x.com"), ("a@x.com", "a@x.com"), ("oyuncu", "oyuncu"), ("", "")] {
        assert_eq!(gizli_ad(a), b);
    }
}

#[test]
fn arama_ve_etiket() {
    let k = |servis: &str, kullanici: &str, etiket: &str| Kayit { servis: servis.into(), kullanici: kullanici.into(), etiketler: vec![etiket.into()], ..Default::default() };
    let mut v = Veri::bos(true);
    v.kayitlar = vec![k("Gmail", "ali", "İş"), k("Örnek", "veli", "iş"), k("Banka", "ali", "Çarşı")];
    v.kayitlar[2].yildiz = true;
    assert_eq!(suz(&v, "", None, None), [2, 0, 1]);
    assert_eq!(suz(&v, " GMAİL ali ", None, None), [0]);
    assert_eq!(suz(&v, "İŞ", None, None), [0, 1]);
    assert_eq!(suz(&v, "", Some("iş"), None), [0, 1]);
    assert!(suz(&v, "yok", None, None).is_empty());
    v.kayitlar[1].notlu = true;
    assert_eq!(suz(&v, "", None, Some(true)), [1]);
    assert_eq!(suz(&v, "", None, Some(false)), [2, 0]);
    assert_eq!(suz(&v, "", Some("iş"), Some(false)), [0]);
    let mut e = vec!["zil", "şal", "İz", "çay", "ırk", "sen", "cam", "hız"];
    e.sort_by_cached_key(|x| sira_hali(x));
    assert_eq!(e, ["cam", "çay", "hız", "ırk", "İz", "sen", "şal", "zil"]);
}
