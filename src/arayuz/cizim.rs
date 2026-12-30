//! Renkler, yazı tipleri ve ekranların ortak küçük çizim parçaları.
use super::simge::{self, simge};
use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};
use eframe::egui::*;
use std::sync::Arc;

pub const fn h(k: u32) -> Color32 {
    Color32::from_rgb((k >> 16) as u8, (k >> 8) as u8, k as u8)
}
pub const INK: Color32 = h(0xeef0f6);
pub const SOLUK: Color32 = h(0xa9afc1);
pub const SILIK: Color32 = h(0x7d8397);
pub const MOR: Color32 = h(0x6467f2);
pub const MOR2: Color32 = h(0x9fa7ff);
pub const TEHLIKE: Color32 = h(0xe77474);
pub const TAM: Color32 = h(0x121a30);

/// Rengin saydam hali (0..1).
pub fn say(k: Color32, a: f32) -> Color32 {
    k.gamma_multiply(a)
}
/// Saydam beyaz: çizgiler ve kutu zeminleri.
pub fn beyaz(a: f32) -> Color32 {
    Color32::from_white_alpha((a * 255.0).round() as u8)
}

/// egui'nin kendi parçaları (yazı kutusu, ipucu, kaydırma çubuğu) da aynı renkte olsun.
pub fn renkleri_kur(ctx: &Context) {
    ctx.set_theme(Theme::Dark);
    ctx.global_style_mut(|s| {
        let v = &mut s.visuals;
        v.override_text_color = Some(INK);
        v.panel_fill = TAM;
        v.window_fill = h(0x1b2442);
        v.window_stroke = Stroke::new(1.0, beyaz(0.1));
        v.selection.bg_fill = say(MOR, 0.32);
        v.selection.stroke = Stroke::new(1.0, INK);
        v.text_cursor.stroke = Stroke::new(1.5, MOR2);
        v.extreme_bg_color = beyaz(0.04);
        s.spacing.scroll = style::ScrollStyle::floating();
        let k = &mut s.spacing.scroll;
        (k.bar_width, k.floating_width, k.floating_allocated_width) = (4.0, 4.0, 0.0);
        (k.bar_inner_margin, k.bar_outer_margin) = (0.0, 1.0);
        (k.dormant_handle_opacity, k.active_handle_opacity, k.interact_handle_opacity) = (0.24, 0.24, 0.45);
        (k.dormant_background_opacity, k.active_background_opacity, k.interact_background_opacity) = (0.0, 0.0, 0.0);
        let w = &mut s.visuals.widgets;
        for w in [&mut w.inactive, &mut w.hovered, &mut w.active] {
            w.fg_stroke.color = h(0xa0a3ff);
            w.corner_radius = 2.into();
        }
        s.interaction.selectable_labels = false;
        s.interaction.tooltip_delay = 0.5;
    });
}

/// Pencere zemini: yukarıdan aşağı koyulaşan lacivert, sol üstte hafif mor ışık.
pub fn zemin(p: &Painter, r: Rect) {
    let mut m = Mesh::default();
    for (i, (o, k)) in [(0.0, 0x18213c), (0.24, 0x161f38), (0.48, 0x141d34), (0.72, 0x121a2f), (1.0, 0x101827)].into_iter().enumerate() {
        let y = r.top() + r.height() * o;
        m.colored_vertex(pos2(r.left(), y), h(k));
        m.colored_vertex(pos2(r.right(), y), h(k));
        if i > 0 {
            let n = i as u32 * 2;
            m.add_triangle(n - 2, n - 1, n);
            m.add_triangle(n - 1, n, n + 1);
        }
    }
    p.add(m);
    let (mut m, cap) = (Mesh::default(), r.size().max_elem() * 0.9);
    m.colored_vertex(r.min, say(MOR, 0.10));
    let n = 24u32;
    for i in 0..=n {
        let a = std::f32::consts::FRAC_PI_2 * i as f32 / n as f32;
        let yon = vec2(a.cos(), a.sin());
        m.colored_vertex(r.min + yon * cap * 0.34, say(MOR, 0.045));
        m.colored_vertex(r.min + yon * cap * 0.72, Color32::TRANSPARENT);
        if i > 0 {
            let k = 1 + i * 2;
            m.add_triangle(0, k - 2, k);
            m.add_triangle(k - 2, k - 1, k);
            m.add_triangle(k - 1, k, k + 1);
        }
    }
    p.with_clip_rect(r).add(m);
}

#[derive(Clone, Copy, PartialEq)]
pub enum K {
    Normal,
    Orta,
    Yari,
    Kalin,
    Siyah,
    Kod,
}

pub fn f(boy: f32, k: K) -> FontId {
    let aile = match k {
        K::Normal => FontFamily::Proportional,
        K::Kod => FontFamily::Monospace,
        K::Orta => FontFamily::Name("orta".into()),
        K::Yari => FontFamily::Name("yari".into()),
        K::Kalin => FontFamily::Name("kalin".into()),
        K::Siyah => FontFamily::Name("siyah".into()),
    };
    FontId::new(boy, aile)
}

pub fn yazilari_kur(ctx: &Context) {
    let mut d = FontDefinitions::default();
    let kok = std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into())).join("Fonts");
    let oku = |ad: &str| std::fs::read(kok.join(ad)).ok().map(|v| &*Box::leak(v.into_boxed_slice()));
    let yedek = d.families[&FontFamily::Proportional].clone();
    let mut kalan = vec![];
    if let Some(v) = oku("seguisym.ttf") {
        d.font_data.insert("sembol".into(), Arc::new(FontData::from_static(v)));
        kalan.push("sembol".to_string());
    }
    kalan.extend(yedek);
    // Eski uygulamanın yazı tipi: 500 ve 600 aynı dosyadan gelir
    for (ad, aile, dosya) in [
        ("normal", FontFamily::Proportional, "segoeui.ttf"),
        ("orta", FontFamily::Name("orta".into()), "seguisb.ttf"),
        ("yari", FontFamily::Name("yari".into()), "seguisb.ttf"),
        ("kalin", FontFamily::Name("kalin".into()), "segoeuib.ttf"),
        ("siyah", FontFamily::Name("siyah".into()), "seguibl.ttf"),
    ] {
        let mut l = kalan.clone();
        if let Some(v) = oku(dosya) {
            d.font_data.insert(ad.into(), Arc::new(FontData::from_static(v)));
            l.insert(0, ad.into());
        }
        d.families.insert(aile, l);
    }
    if let Some(v) = oku("consola.ttf") {
        d.font_data.insert("kod".into(), Arc::new(FontData::from_static(v)));
        d.families.get_mut(&FontFamily::Monospace).unwrap().insert(0, "kod".into());
    }
    ctx.set_fonts(d);
}

// ---- yazı ----

pub fn yaz(p: &Painter, q: Pos2, hiza: Align2, s: &str, font: FontId, renk: Color32) -> Rect {
    p.text(q, hiza, s, font, renk)
}
/// Soldan, dikeyde ortalı tek satır.
pub fn yaz_sol(p: &Painter, x: f32, y: f32, s: &str, font: FontId, renk: Color32) -> Rect {
    p.text(pos2(x, y - 1.0), Align2::LEFT_CENTER, s, font, renk)
}
pub fn en(p: &Painter, s: &str, font: FontId) -> f32 {
    p.layout_no_wrap(s.to_string(), font, Color32::WHITE).size().x
}
/// Sığmazsa sonuna … koyar.
pub fn kesik(p: &Painter, s: &str, font: FontId, renk: Color32, w: f32) -> Arc<Galley> {
    let mut j = LayoutJob::single_section(s.to_string(), TextFormat::simple(font, renk));
    j.wrap = TextWrapping { max_width: w.max(1.0), max_rows: 1, break_anywhere: true, ..Default::default() };
    p.layout_job(j)
}
pub fn paragraf(p: &Painter, s: &str, font: FontId, renk: Color32, w: f32, lh: f32) -> Arc<Galley> {
    let mut b = TextFormat::simple(font, renk);
    b.line_height = Some(lh);
    let mut j = LayoutJob::single_section(s.to_string(), b);
    j.wrap.max_width = w.max(1.0);
    p.layout_job(j)
}

/// Satırları tek tek ortalanmış paragraf; `q` üst orta.
pub fn ortali(p: &Painter, q: Pos2, g: &Galley) {
    let mut j = (*g.job).clone();
    j.halign = Align::Center;
    p.galley(q, p.layout_job(j), SOLUK);
}

/// Harf aralığı açık küçük yazı; çizilen genişliği döner.
pub fn aralikli(p: &Painter, q: Pos2, hiza: Align2, s: &str, font: FontId, renk: Color32, ara: f32) -> f32 {
    let mut b = TextFormat::simple(font, renk);
    b.extra_letter_spacing = ara;
    let g = p.layout_job(LayoutJob::single_section(s.to_string(), b));
    let r = hiza.anchor_size(q, g.size());
    p.galley(r.min, g, renk);
    r.width()
}

pub fn buyuk(s: &str) -> String {
    if super::yazilar::turkce() { s.replace('i', "İ").to_uppercase() } else { s.to_uppercase() }
}
/// Alanların üstündeki büyük harfli küçük etiket; `y` yazının üst kenarı.
pub fn etiket_yaz(p: &Painter, x: f32, y: f32, s: &str) -> f32 {
    aralikli(p, pos2(x, y + 6.0), Align2::LEFT_CENTER, &buyuk(s), f(10.0, K::Orta), SOLUK, 1.6)
}
/// Harfleri hafif sıkışık başlık; `y` dikey orta.
pub fn baslik_yaz(p: &Painter, x: f32, y: f32, s: &str, boy: f32) -> f32 {
    aralikli(p, pos2(x, y - 1.0), Align2::LEFT_CENTER, s, f(boy, K::Yari), INK, -0.025 * boy)
}

// ---- parçalar ----

pub fn golge(p: &Painter, r: Rect, k: f32, y: i8, yayilma: u8, renk: Color32) {
    p.add(Shadow { offset: [0, y], blur: yayilma, spread: 0, color: renk }.as_shape(r, k));
}
/// Yumuşak gölgeli, hafif açık yüzey.
pub fn panel(p: &Painter, r: Rect, k: f32) {
    golge(p, r, k, 10, 30, say(h(0x030814), 0.14));
    p.rect_filled(r, k, beyaz(0.02));
}

pub fn tus(ui: &Ui, r: Rect, id: impl std::hash::Hash + std::fmt::Debug) -> Response {
    let c = ui.interact(r, Id::unique(("tus", id)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if c.has_focus() {
        ui.painter().rect_stroke(r.expand(1.0), 10.0, Stroke::new(1.5, say(MOR2, 0.8)), StrokeKind::Outside);
    }
    c
}
pub fn kutu(p: &Painter, r: Rect, k: f32, dolgu: Color32, cizgi: Color32) {
    p.rect(r, k, dolgu, Stroke::new(1.0, cizgi), StrokeKind::Inside);
}
pub fn yatay(p: &Painter, x: Rangef, y: f32) {
    p.hline(x, y, Stroke::new(1.0, beyaz(0.05)));
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tur {
    Ana,
    Cerceve,
    /// Kenarsız, yalnız yazı.
    Duz,
    /// Kenarsız düğmenin seçili hali.
    Secili,
    /// Kenarsız, kırmızı yazı.
    Tehlike,
}
fn ikon_olcu(ikon: &str, buyuk: bool) -> (f32, f32) {
    match ikon {
        "" => (0.0, 0.0),
        simge::OK_ASAGI | simge::OK_YUKARI => (14.0, 6.0),
        simge::ARTI => (16.0, 8.0),
        _ if buyuk => (16.0, 8.0),
        _ => (14.0, 8.0),
    }
}
pub fn dugme_eni(p: &Painter, ikon: &str, yazi: &str) -> f32 {
    let (b, a) = ikon_olcu(ikon, false);
    en(p, yazi, f(12.0, K::Orta)) + 26.0 + b + a
}
/// Farenin üstünde olma oranı (0..1): renkler birden değil, eskisi gibi 150 ms'de değişir.
pub fn uzeri(ui: &Ui, c: &Response) -> f32 {
    ui.ctx().animate_bool_with_time_and_easing(c.id, c.hovered(), 0.15, emath::easing::quadratic_in_out)
}
/// İki değer arası: `t` 0 iken `a`, 1 iken `b`.
pub fn ara(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Yazılı düğme. Ok ikonu yazının sağına, diğerleri soluna konur.
pub fn dugme(ui: &Ui, r: Rect, id: impl std::hash::Hash + std::fmt::Debug, ikon: &str, yazi: &str, tur: Tur) -> bool {
    let c = tus(ui, r, id);
    let (p, u) = (ui.painter(), uzeri(ui, &c));
    let yazi_rengi = SOLUK.lerp_to_gamma(INK, u);
    let renk = match tur {
        Tur::Ana => {
            golge(p, r, 10.0, 10, 24, say(h(0x6366f1), 0.2));
            p.rect_filled(r, 10.0, MOR);
            Color32::WHITE
        }
        Tur::Cerceve => {
            kutu(p, r, 10.0, beyaz(ara(0.02, 0.05, u)), beyaz(0.06));
            yazi_rengi
        }
        Tur::Duz => {
            p.rect_filled(r, 10.0, beyaz(0.04 * u));
            yazi_rengi
        }
        Tur::Secili => {
            kutu(p, r, 10.0, say(MOR, ara(0.1, 0.14, u)), say(MOR, 0.45));
            MOR
        }
        Tur::Tehlike => {
            p.rect_filled(r, 10.0, say(TEHLIKE, 0.12 * u));
            TEHLIKE
        }
    };
    let b = r.height() >= 40.0;
    let (boy, ara) = ikon_olcu(ikon, b);
    let g = kesik(p, yazi, f(if b { 14.0 } else { 12.0 }, K::Orta), renk, r.width() - boy - ara - 8.0);
    let (w, y) = (g.size().x + boy + ara, r.center().y);
    let x = r.center().x - w / 2.0;
    let sagda = ikon == simge::OK_ASAGI || ikon == simge::OK_YUKARI;
    if boy > 0.0 {
        simge(p, ikon, pos2(if sagda { x + w - boy / 2.0 } else { x + boy / 2.0 }, y), boy, 2.0, renk);
    }
    p.galley(pos2(if sagda { x } else { x + boy + ara }, r.top().round() + ((r.height() - g.size().y) / 2.0 - if b { 1.0 } else { 0.0 }).floor()), g, renk);
    c.clicked()
}
/// Yalnız ikonlu düğme; üstüne gelince zemini belirir.
pub fn ikon_dugme(ui: &Ui, orta: Pos2, id: impl std::hash::Hash + std::fmt::Debug, ikon: &str, boy: f32, renk: Color32, ipucu: &str) -> bool {
    let r = Rect::from_center_size(orta, Vec2::splat(if boy < 15.0 { 28.0 } else { 32.0 }));
    let c = tus(ui, r, id);
    let u = uzeri(ui, &c);
    ui.painter().rect_filled(r, 10.0, beyaz(0.04 * u));
    simge(ui.painter(), ikon, orta + vec2(0.0, 0.5), boy, 2.0, if renk == SOLUK { SOLUK.lerp_to_gamma(INK, u) } else { renk });
    let bas = c.clicked();
    if !ipucu.is_empty() {
        c.on_hover_text(ipucu);
    }
    bas
}

/// İçi dolu yıldız.
pub fn yildiz(p: &Painter, m: Pos2, boy: f32, renk: Color32) {
    let q = |i: usize, r: f32| {
        let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / 5.0;
        m + r * boy * vec2(a.cos(), a.sin())
    };
    for i in 0..5 {
        p.add(Shape::convex_polygon(vec![m, q(2 * i + 9, 0.2), q(2 * i, 0.42), q(2 * i + 1, 0.2)], renk, Stroke::NONE));
    }
    simge(p, simge::YILDIZ, m, boy, 2.0, renk);
}

pub fn anahtar(ui: &Ui, r: Rect, id: &str, acik: bool) -> bool {
    let a = ui.ctx().animate_bool(Id::unique(("anahtar", id)), acik);
    let c = tus(ui, r, id);
    let p = ui.painter();
    kutu(p, r, r.height() / 2.0, h(0x2b3348).lerp_to_gamma(MOR, a), h(0x40485a).lerp_to_gamma(MOR, a));
    p.circle_filled(pos2(lerp(r.left() + 11.0..=r.right() - 13.0, a), r.center().y), 8.0, h(0x192033));
    c.clicked()
}

/// Doğrulayıcı kodunun kalan süresi.
pub fn halka(p: &Painter, m: Pos2, r: f32, oran: f32) {
    p.circle_stroke(m, r, Stroke::new(2.0, beyaz(0.12)));
    let n = (oran * 40.0).ceil().max(2.0) as usize;
    let q = (0..=n).map(|i| {
        let a = -std::f32::consts::FRAC_PI_2 - std::f32::consts::TAU * oran * i as f32 / n as f32;
        m + r * vec2(a.cos(), a.sin())
    });
    p.add(Shape::line(q.collect(), Stroke::new(2.0, MOR)));
}

/// Çerçeveli tek satır yazı kutusu. `sag`: sağdaki düğmelere ayrılan yer.
/// Gizli değerler hep aynı uzunlukta görünür; noktalar şifrenin boyunu ele vermez.
pub const MASKE: &str = "••••••••••";

pub fn girdi(ui: &mut Ui, r: Rect, id: Id, deger: &mut String, ipucu: &str, sol: f32, sag: f32, gizli: bool) -> Response {
    let odak = ui.memory(|m| m.has_focus(id));
    yazi_kutusu(ui.painter(), r, odak);
    // 1: kutunun kenar çizgisi
    let ipucu = kesik(ui.painter(), ipucu, f(13.0, K::Normal), SILIK, r.width() - sol - sag - 1.0);
    // Yazı tam piksele oturur; kesirli yükseklikte aşağı kaymaz
    let boy = ipucu.size().y;
    let i = Rect::from_min_size(pos2(r.left() + sol + 1.0, r.top().round() + ((r.height() - boy) / 2.0).floor()), vec2(r.width() - sol - sag - 1.0, boy));
    // Kutunun boş yerine basınca da yazı alanı seçilsin
    let bos = ui.interact(r, id.with("bos"), Sense::CLICK).on_hover_cursor(CursorIcon::Text);
    let mut c = ui.new_child(UiBuilder::new().max_rect(i).layout(Layout::left_to_right(Align::Center)));
    c.set_clip_rect(ui.clip_rect().intersect(Rect::from_x_y_ranges(i.x_range().expand(1.0), r.y_range())));
    if deger.is_empty() {
        c.painter().galley(i.min, ipucu, SILIK);
    }
    // Yazılmıyorken gizli değerin uzunluğu belli olmaz
    let ortulu = gizli && !odak && !deger.is_empty();
    if ortulu {
        c.painter().text(i.left_center(), Align2::LEFT_CENTER, MASKE, f(13.0, K::Normal), INK);
    }
    let c = TextEdit::singleline(deger)
        .id(id)
        .password(gizli)
        .frame(Frame::NONE)
        .margin(Margin::ZERO)
        .font(f(13.0, K::Normal))
        .text_color(if ortulu { Color32::TRANSPARENT } else { INK })
        .desired_width(i.width())
        .show(&mut c)
        .response
        .response;
    // Yazı alanı dışına basılınca odağı bıraktığından istek ondan sonra gelir
    if bos.clicked() {
        c.request_focus();
    }
    c
}

/// Yazı kutusunun zemini: ince çizgi 1 piksel içeride, odakta mor çerçeve dışarıda.
pub fn yazi_kutusu(p: &Painter, r: Rect, odak: bool) {
    p.rect_filled(r, 10.0, beyaz(0.04));
    kutu(p, r.shrink(1.0), 9.0, Color32::TRANSPARENT, beyaz(0.04));
    if odak {
        kutu(p, r.expand(1.0), 11.0, Color32::TRANSPARENT, MOR);
    }
}

/// Çok satırlı not kutusu; en az `boy` yüksekliğindedir, yazdıkça uzar. Yüksekliğini döndürür.
pub fn not_kutusu(ui: &mut Ui, q: Pos2, w: f32, boy: f32, id: Id, deger: &mut String, ipucu: &str) -> f32 {
    let odak = ui.memory(|m| m.has_focus(id));
    let yazi = ui.painter().layout(deger.clone(), f(13.0, K::Normal), INK, w - 24.0).size().y;
    let r = Rect::from_min_size(q, vec2(w, boy.max(yazi + 20.0)));
    yazi_kutusu(ui.painter(), r, odak);
    let i = r.shrink2(vec2(12.0, 10.0));
    if deger.is_empty() {
        let g = paragraf(ui.painter(), ipucu, f(13.0, K::Normal), SILIK, i.width(), 18.0);
        ui.painter().with_clip_rect(ui.clip_rect().intersect(i)).galley(i.min, g, SILIK);
    }
    let mut c = ui.new_child(UiBuilder::new().max_rect(i).layout(Layout::top_down(Align::Min)));
    TextEdit::multiline(deger).id(id).frame(Frame::NONE).margin(Margin::ZERO).font(f(13.0, K::Normal)).text_color(INK).desired_width(i.width()).min_size(i.size()).show(&mut c);
    r.height()
}
