//! Uygulamanın kabuğu: başlık, menü, altbilgi, bildirimler ve ekranlar arası geçiş.
mod ayar;
mod cam;
pub mod cizim;
#[cfg(debug_assertions)]
mod deneme;
mod diger;
mod eylem;
mod form;
mod kilit;
mod klasor;
mod liste;
pub mod logo;
mod pencere;
pub mod simge;
pub mod yazilar;

use crate::kasa::{Kasa, Sonuc, veri::Veri};
use crate::sistem::{self, Sistem};
use crate::tercih::Tercih;
use cizim::*;
use eframe::egui::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use eylem::{Eylem, Hedef};
use pencere::Pencere;
use simge::simge;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use yazilar::{m, md};
use zeroize::{Zeroize, Zeroizing};

pub const KUCUK: Vec2 = vec2(360.0, 650.0);
pub const MASAUSTU_EN_AZ: Vec2 = vec2(640.0, 480.0);
/// Menü, liste ve detayın yan yana durduğu en dar genişlik.
const GENIS: f32 = 860.0;
const BASLIK: f32 = 41.0;
const ALT: f32 = 37.0;
const MENU: f32 = 168.0;
/// Geniş düzende listenin eni.
const LISTE: f32 = 360.0;

#[derive(Clone, Copy, PartialEq, Debug, Hash)]
pub enum Bolum {
    Kasa,
    Klasor,
    Ekle,
    Uret,
    Denetim,
    Ayar,
}
const BOLUMLER: [(Bolum, &str, &str); 6] = [
    (Bolum::Kasa, simge::LISTE, "nav.passwords"),
    (Bolum::Klasor, simge::KLASOR, "nav.folders"),
    (Bolum::Ekle, simge::ANAHTAR, "nav.quickAdd"),
    (Bolum::Uret, simge::DEGNEK, "nav.generator"),
    (Bolum::Denetim, simge::KALP, "nav.health"),
    (Bolum::Ayar, simge::AYAR, "nav.settings"),
];

struct Bildirim {
    yazi: String,
    hata: bool,
    bitis: Instant,
}

pub struct Uygulama {
    kasa: Kasa,
    eski: PathBuf,
    pub tercih: Tercih,
    bolum: Bolum,
    menu: bool,
    bildirim: Option<Bildirim>,
    etkinlik: Instant,
    kilit: kilit::Kilit,
    kuruldu: bool,
    /// Bilgisayar açılışında tepside başlatıldı; ilk kareden sonra pencere saklanır.
    gizli: bool,
    kare: u8,
    /// Pencere boyutu değişti; bu anda dosyaya yazılır.
    boyut_yaz: Option<Instant>,
    hwnd: isize,
    genis: bool,
    form: Option<form::Form>,
    ekle: Option<form::Form>,
    arama: String,
    arama_odak: bool,
    etiket: Option<String>,
    etiket_acik: bool,
    /// Kayıt türü süzgeci: yalnız notlar ya da yalnız şifreler.
    yalniz_not: Option<bool>,
    suruk: Option<liste::Suruk>,
    kopya: Option<(String, Instant)>,
    klasor: Option<String>,
    klasor_arama: String,
    cop: bool,
    /// Kayıt kapanınca dönülecek bölüm.
    geri: Bolum,
    pencere: Option<Pencere>,
    perde: Option<pencere::Perde>,
    sistem: Option<Sistem>,
    /// Panoya yazdığımız değer ve silineceği an.
    pano: Option<(Zeroizing<String>, Instant)>,
    /// Kısayol, kayıt kimliği ve hangi alan.
    kisayollar: Vec<(String, String, usize)>,
    yaziyor: bool,
    surum: Option<String>,
    surum_soruldu: Option<Instant>,
    /// Deneme klasörüyle açıldı: güncelleme sorulmaz, Windows ayarına dokunulmaz.
    deneme: bool,
    tasiniyor: bool,
    yaslanacak: u8,
    ayar_sekme: usize,
    /// Ayarlarda açık duran seçenek listesi.
    ayar_acik: Option<usize>,
    ana_degis: pencere::Kutular,
    uretilen: String,
    uret_yaz: bool,
    #[cfg(debug_assertions)]
    komut: deneme::Deneme,
}

impl Uygulama {
    pub fn yeni(cc: &eframe::CreationContext, klasor: PathBuf, eski: PathBuf, tercih: Tercih, gizli: bool) -> Self {
        let hwnd = match cc.window_handle().map(|w| w.as_raw()) {
            Ok(RawWindowHandle::Win32(w)) => w.hwnd.get(),
            _ => 0,
        };
        if gizli {
            sistem::perdele(hwnd, true);
        }
        let ctx = cc.egui_ctx.clone();
        let mut sis = Sistem::yeni(hwnd, &klasor, move || ctx.request_repaint());
        sis.goster_kisayolu(&tercih.goster);
        // Program başka yere taşındıysa Windows ile açılma kaydı yeni yerini göstersin
        if tercih.acilista && !cfg!(debug_assertions) && std::env::var_os("PASSWORDER_VERI").is_none() {
            sistem::acilista(true);
        }
        yazilari_kur(&cc.egui_ctx);
        renkleri_kur(&cc.egui_ctx);
        yazilar::dil(tercih.tr);
        Self {
            kasa: Kasa::yeni(klasor.join("vault.enc.json")),
            eski: eski.join("vault.enc.json"),
            tercih,
            bolum: Bolum::Kasa,
            menu: false,
            bildirim: None,
            etkinlik: Instant::now(),
            kilit: Default::default(),
            kuruldu: false,
            gizli,
            kare: 0,
            boyut_yaz: None,
            hwnd,
            genis: false,
            form: None,
            ekle: None,
            arama: String::new(),
            arama_odak: false,
            etiket: None,
            etiket_acik: false,
            yalniz_not: None,
            suruk: None,
            kopya: None,
            klasor: None,
            klasor_arama: String::new(),
            cop: false,
            geri: Bolum::Kasa,
            pencere: None,
            perde: None,
            sistem: Some(sis),
            pano: None,
            kisayollar: vec![],
            yaziyor: false,
            surum: None,
            surum_soruldu: None,
            deneme: std::env::var_os("PASSWORDER_VERI").is_some(),
            tasiniyor: false,
            yaslanacak: 3,
            ayar_sekme: 0,
            ayar_acik: None,
            ana_degis: Default::default(),
            uretilen: String::new(),
            uret_yaz: false,
            #[cfg(debug_assertions)]
            komut: Default::default(),
        }
    }

    fn veri(&self) -> Option<&Veri> {
        self.kasa.veri()
    }
    fn bildir(&mut self, yazi: impl Into<String>) {
        self.bildirim = Some(Bildirim { yazi: yazi.into(), hata: false, bitis: Instant::now() + Duration::from_secs(4) });
    }
    fn hata(&mut self, anahtar: &'static str) {
        self.bildirim = Some(Bildirim { yazi: m(anahtar).into(), hata: true, bitis: Instant::now() + Duration::from_secs(4) });
    }
    /// Kasa işleminin sonucunu bildirir; olduysa `true`.
    fn sonuc<T>(&mut self, s: Sonuc<T>, olunca: &'static str) -> bool {
        match s {
            Ok(_) => self.bildir(m(olunca)),
            Err(e) => {
                self.hata(e);
                return false;
            }
        }
        true
    }

    /// Kasayı kapatır; ekranda ve bellekte açık kayıttan iz kalmaz.
    pub fn kilitle(&mut self, ctx: &Context) {
        if !self.kasa.acik_mi() {
            return;
        }
        self.kasa.kilitle();
        self.kilit = Default::default();
        self.menu = false;
        self.bolum = Bolum::Kasa;
        self.form = None;
        self.ekle = None;
        self.arama.zeroize();
        self.etiket = None;
        self.etiket_acik = false;
        self.yalniz_not = None;
        self.suruk = None;
        self.kopya = None;
        self.klasor = None;
        self.klasor_arama.zeroize();
        self.cop = false;
        self.pencere = None;
        self.ana_degis = Default::default();
        self.uretilen.zeroize();
        self.yaziyor = false;
        if let Some((s, _)) = self.pano.take() {
            sistem::pano_sil(&s);
        }
        // Yazı kutularının geri alma geçmişi de silinsin
        ctx.memory_mut(|m| m.data.clear());
        self.bildir(m("notice.vaultLocked"));
    }

    fn mod_degistir(&mut self, ctx: &Context) {
        let yeni = !self.tercih.masaustu;
        if yeni {
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(MASAUSTU_EN_AZ));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(self.tercih.boyut.into()));
            if let Some(k) = self.tercih.konum {
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(k.into()));
            } else if let Some(c) = ViewportCommand::center_on_screen(ctx) {
                ctx.send_viewport_cmd(c);
            }
            ctx.send_viewport_cmd(ViewportCommand::Maximized(self.tercih.kapli));
        } else {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(KUCUK));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(KUCUK));
        }
        self.tercih.masaustu = yeni;
        self.yaslanacak = 3;
        self.menu = false;
        self.tercih.yaz();
    }

    fn baslik(&mut self, ui: &Ui, r: Rect, genis: bool) {
        let ctx = ui.ctx().clone();
        let kapli = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let p = ui.painter();
        yatay(p, r.x_range(), r.bottom() - 0.5);
        let tut = ui.interact(r, Id::unique("baslik"), Sense::click_and_drag());
        if self.tercih.masaustu && tut.double_clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!kapli));
        } else if tut.drag_started() && (self.tercih.masaustu || !self.tercih.kilitli) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            self.tasiniyor = !self.tercih.masaustu;
        }
        let (y, mut x) = (r.center().y, r.left() + 31.0);
        let acik = self.kasa.acik_mi();
        if !genis && acik {
            let (ikon, ad) = if self.menu { (simge::MENU, "window.closeMenu") } else { (simge::MENU, "window.openMenu") };
            if ikon_dugme(ui, pos2(27.0 + r.left(), y), "menu", ikon, 16.0, SOLUK, m(ad)) {
                self.menu = !self.menu;
            }
            x += 40.0;
        }
        p.circle_filled(pos2(x, y), 18.0, beyaz(0.03));
        simge(p, simge::KALKAN, pos2(x, y + 0.5), 16.0, 2.0, MOR);
        aralikli(p, pos2(x + 30.0, y - 1.0), Align2::LEFT_CENTER, "PASSWORDER", f(10.0, K::Siyah), MOR, 1.6);

        let mut x = r.right() - 27.0;
        let mut dugme = |ikon, ad: &'static str| {
            let b = ikon_dugme(ui, pos2(x, y), ad, ikon, 16.0, SOLUK, m(ad));
            x -= 32.0;
            b
        };
        if dugme(simge::CARPI, "window.close") {
            sistem::gizle();
        }
        if self.tercih.masaustu && dugme(if kapli { simge::GERI_KARE } else { simge::KARE }, if kapli { "window.restore" } else { "window.maximize" }) {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!kapli));
        }
        let mod_ = if self.tercih.masaustu { (simge::KUCULT, "window.shrink") } else { (simge::BUYUT, "window.expand") };
        let degis = dugme(mod_.0, mod_.1);
        if dugme(simge::EKSI, "window.minimize") {
            sistem::gizle();
        }
        let kilitle = acik && dugme(simge::KILIT, "window.lockVault");
        if degis {
            self.mod_degistir(&ctx);
        }
        if kilitle {
            self.kilitle(&ctx);
        }
    }

    /// Küçük moddaki dar menü: ikon üstte, adı altta.
    fn menu_dar(&mut self, ui: &Ui, r: Rect) {
        let p = ui.painter();
        p.add(cam::cam(r, 12.0, [0x14, 0x1d, 0x34]));
        for (i, (b, ikon, ad)) in BOLUMLER.into_iter().enumerate() {
            let o = Rect::from_min_size(r.min + vec2(9.0, 12.0 + i as f32 * 64.0), vec2(68.0, 60.0));
            let c = tus(ui, o, ("bolum", b));
            let (secili, u) = (self.bolum == b, uzeri(ui, &c));
            if secili {
                p.rect_filled(Rect::from_min_size(o.min + vec2(0.0, 8.0), vec2(2.0, 44.0)), 1.0, MOR);
            } else {
                p.rect_filled(o, 12.0, beyaz(0.03 * u));
            }
            let renk = if secili { MOR } else { SOLUK.lerp_to_gamma(INK, u) };
            simge(p, ikon, pos2(o.center().x, o.top() + 20.0), 16.0, 2.0, renk);
            let yazi = buyuk(m(ad));
            // Harf aralığı son harften sonra da var: eskisi gibi yarım aralık sola kayar
            aralikli(p, pos2(o.center().x - 0.5, o.top() + 41.0), Align2::CENTER_CENTER, &yazi, f(8.0, K::Normal), renk, 1.28);
            // Eskisi gibi: bölüm seçilince menü açık kalır, dışına basınca kapanır
            if c.clicked() {
                self.git(ui.ctx(), Hedef::Bolum(b));
            }
        }
    }

    fn menu_ciz(&mut self, ui: &Ui, r: Rect) {
        let p = ui.painter();
        p.rect_filled(r, 0.0, say(h(0x0c1528), 0.72));
        p.vline(r.right() - 0.5, r.y_range(), Stroke::new(1.0, beyaz(0.05)));
        for (i, (b, ikon, ad)) in BOLUMLER.into_iter().enumerate() {
            let o = Rect::from_min_size(r.min + vec2(10.0, 14.0 + i as f32 * 46.0), vec2(r.width() - 20.0, 42.0));
            let c = tus(ui, o, ("bolum", b));
            let secili = self.bolum == b;
            p.rect_filled(o, 12.0, if secili { say(MOR, 0.12) } else { beyaz(0.03 * uzeri(ui, &c)) });
            if secili {
                p.rect_filled(Rect::from_min_size(o.min + vec2(0.0, 10.0), vec2(2.0, 22.0)), 1.0, MOR);
            }
            let renk = if secili { MOR } else { SOLUK };
            simge(p, ikon, pos2(o.left() + 22.0, o.center().y), 16.0, 1.9, renk);
            yaz_sol(p, o.left() + 42.0, o.center().y - 1.0, m(ad), f(13.0, K::Orta), renk);
            if c.clicked() {
                self.menu = false;
                self.git(ui.ctx(), Hedef::Bolum(b));
            }
        }
    }

    fn altbilgi(&mut self, ui: &Ui, r: Rect) {
        let p = ui.painter();
        yatay(p, r.x_range(), r.top() + 0.5);
        let (y, sol) = (r.center().y, r.left() + 17.0);
        let bilgi = match self.veri() {
            Some(v) => md("common.itemsCount", "count", v.kayitlar.len()),
            None => m("status.lockedVault").into(),
        };
        let bilgi = buyuk(&bilgi);
        golge(p, Rect::from_center_size(pos2(sol, y), Vec2::splat(8.0)), 4.0, 0, 10, say(h(0x6366f1), 0.55));
        p.circle_filled(pos2(sol, y), 4.0, MOR);
        let w = aralikli(p, pos2(sol + 12.0, y - 1.0), Align2::LEFT_CENTER, &bilgi, f(10.0, K::Normal), h(0xaeb7d8), 1.4);
        let kilit_hatasi = self.kilit.hata.filter(|(_, kasadan)| *kasadan && !self.kasa.acik_mi()).map(|(s, _)| Bildirim { yazi: m(s).into(), hata: true, bitis: Instant::now() });
        if let Some(b) = kilit_hatasi.as_ref().or(self.bildirim.as_ref()) {
            let renk = if b.hata { TEHLIKE } else { MOR2 };
            let bas = sol + 12.0 + w + 14.0;
            let g = kesik(p, &b.yazi, f(11.0, K::Orta), renk, r.right() - 13.0 - bas);
            let c = ui.interact(Rect::from_min_max(pos2(bas, r.top()), r.max), Id::unique("bildirim"), Sense::hover());
            p.galley(pos2(r.right() - 13.0 - g.size().x, y - g.size().y / 2.0), g, renk);
            c.on_hover_text(&b.yazi);
            return;
        }
        if self.surum.is_some() {
            let yazi = m("status.updateAvailable");
            let w = en(p, yazi, f(11.0, K::Orta));
            let k = Rect::from_min_max(pos2(r.right() - 36.0 - w, r.top() + 6.0), pos2(r.right() - 12.0, r.bottom() - 6.0));
            simge(p, simge::INDIR, pos2(k.left() + 8.0, y), 14.0, 2.0, MOR);
            yaz_sol(p, k.left() + 22.0, y, yazi, f(11.0, K::Orta), MOR);
            if tus(ui, k, "yeni-surum").on_hover_text(m("status.updateAvailableTitle")).clicked() {
                sistem::url_ac(sistem::SURUM_SAYFASI);
            }
            return;
        }
        let w = en(p, "made by remolg", f(11.0, K::Orta)) + 14.0 * 0.44;
        let k = Rect::from_min_max(pos2(r.right() - 13.0 - w, r.top() + 6.0), pos2(r.right() - 12.0, r.bottom() - 6.0));
        if tus(ui, k, "remolg").clicked() {
            sistem::url_ac("https://gitgit.me/remolg");
        }
        aralikli(p, pos2(k.left(), y), Align2::LEFT_CENTER, "made by remolg", f(11.0, K::Orta), MOR2, 0.44);
    }

    /// Açık bölümün içeriği.
    fn govde(&mut self, ui: &mut Ui, r: Rect, genis: bool) {
        let (sol, sag) = r.split_left_right_at_x(r.left() + LISTE);
        let form = self.form.is_some();
        if genis && (self.bolum == Bolum::Klasor || self.bolum == Bolum::Kasa && form) {
            ui.painter().vline(sol.right() - 0.5, r.y_range(), Stroke::new(1.0, beyaz(0.05)));
        }
        match self.bolum {
            Bolum::Ekle => self.detay(ui, r),
            // Kayıt açılınca liste sola çekilir, kapanınca yine bütün alana yayılır
            Bolum::Kasa if genis && form => {
                self.kasa_listesi(ui, sol);
                self.detay(ui, sag);
            }
            Bolum::Kasa if form => self.detay(ui, r),
            Bolum::Kasa => self.kasa_listesi(ui, r),
            Bolum::Klasor if genis => {
                self.klasor_listesi(ui, sol);
                if self.form.is_some() {
                    self.detay(ui, sag);
                } else if self.klasor.is_some() {
                    self.klasor_ici(ui, sag, false);
                } else {
                    liste::bos(ui, sag, simge::KLASOR, m("folders.pick"), "", None);
                }
            }
            Bolum::Klasor if form => self.detay(ui, r),
            Bolum::Klasor if self.klasor.is_some() => self.klasor_ici(ui, r, true),
            Bolum::Klasor => self.klasor_listesi(ui, r),
            Bolum::Uret => self.uretici(ui, r),
            Bolum::Denetim if form => self.detay(ui, r),
            Bolum::Denetim => self.denetim(ui, r),
            Bolum::Ayar if self.cop => self.cop_kutusu(ui, r),
            Bolum::Ayar => self.ayarlar(ui, r),
        }
    }

    /// Çerçevesiz pencereyi kenarından boyutlandırma (yalnız masaüstü modunda).
    fn kenarlar(&self, ui: &Ui, r: Rect) {
        let ctx = ui.ctx();
        if !self.tercih.masaustu || ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
            return;
        }
        let Some(q) = ctx.input(|i| i.pointer.hover_pos()) else { return };
        let (sol, sag) = (q.x < r.left() + 5.0, q.x > r.right() - 5.0);
        let (ust, alt) = (q.y < r.top() + 5.0, q.y > r.bottom() - 5.0);
        use ResizeDirection::*;
        let (yon, imlec) = match (sol, sag, ust, alt) {
            (true, _, true, _) => (NorthWest, CursorIcon::ResizeNwSe),
            (_, true, _, true) => (SouthEast, CursorIcon::ResizeNwSe),
            (_, true, true, _) => (NorthEast, CursorIcon::ResizeNeSw),
            (true, _, _, true) => (SouthWest, CursorIcon::ResizeNeSw),
            (true, ..) => (West, CursorIcon::ResizeHorizontal),
            (_, true, ..) => (East, CursorIcon::ResizeHorizontal),
            (_, _, true, _) => (North, CursorIcon::ResizeVertical),
            (.., true) => (South, CursorIcon::ResizeVertical),
            _ => return,
        };
        ctx.set_cursor_icon(imlec);
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(yon));
        }
    }
}

impl Uygulama {
    /// Kasa ekran görüntüsünde ve paylaşımda görünmez; yalnız Geliştirici Modu açıkken görünür.
    fn ekran_koru(&self, ctx: &Context) {
        let deneme = cfg!(debug_assertions) && std::env::var_os("PASSWORDER_GORUNTU").is_some();
        ctx.send_viewport_cmd(ViewportCommand::ContentProtected(!(self.tercih.gelistirici || deneme)));
    }
}

impl eframe::App for Uygulama {
    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if !self.kuruldu {
            self.kuruldu = true;
            self.ekran_koru(ctx);
        }
        // İlk kare çizilince pencere kendiliğinden görünür olur; tepside başladıysa hemen saklanır
        if self.gizli && self.kare > 1 {
            self.gizli = false;
            sistem::gizle();
            sistem::perdele(self.hwnd, false);
        }
        #[cfg(debug_assertions)]
        if std::env::var_os("PASSWORDER_GORUNTU").is_some() {
            self.komut.uyandir(ctx);
        }
        self.kare = self.kare.saturating_add(1);
        if self.gizli {
            ctx.request_repaint();
        }
        self.sistem_isle(ctx);
        self.kilit_sonucu(ctx);
        let an = Instant::now();
        if ctx.input(|i| !i.events.is_empty() || i.pointer.is_moving()) {
            self.etkinlik = an;
        }
        if let Some(dk) = self.veri().map(|v| v.ayar.kilit_dk) {
            let kalan = Duration::from_secs_f64(dk * 60.0).saturating_sub(an - self.etkinlik);
            if kalan.is_zero() {
                self.kilitle(ctx);
            } else {
                ctx.request_repaint_after(kalan.min(Duration::from_secs(10)));
            }
        }
        if let Some(b) = &self.bildirim {
            if b.bitis <= an {
                self.bildirim = None;
            } else {
                ctx.request_repaint_after(b.bitis - an);
            }
        }
        // Masaüstü penceresinin boyutu ve yeri sonraki açılış için hatırlansın
        let (ic, dis, kapli, kucuk) = ctx.input(|i| {
            let v = i.viewport();
            (v.inner_rect, v.outer_rect, v.maximized.unwrap_or(false), v.minimized.unwrap_or(false))
        });
        let once = (self.tercih.kapli, self.tercih.boyut, self.tercih.konum);
        if self.tercih.masaustu && !kucuk {
            self.tercih.kapli = kapli;
            if let (Some(i), Some(d), false) = (ic, dis, kapli) {
                if i.width() >= MASAUSTU_EN_AZ.x && i.height() >= MASAUSTU_EN_AZ.y {
                    self.tercih.boyut = i.size().into();
                    self.tercih.konum = Some(d.min.into());
                }
            }
        }
        // Bilgisayar birden kapansa da kalsın; boyutlandırma sürerken yazılmaz
        if once != (self.tercih.kapli, self.tercih.boyut, self.tercih.konum) {
            self.boyut_yaz = Some(an + Duration::from_secs(1));
        }
        match self.boyut_yaz {
            Some(z) if z <= an => {
                self.boyut_yaz = None;
                self.tercih.yaz();
            }
            Some(z) => ctx.request_repaint_after(z - an),
            None => {}
        }
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let r = ui.ctx().content_rect();
        zemin(ui.painter(), r);
        let genis = r.width() >= GENIS;
        self.genis = genis;
        let (ust, orta) = r.split_top_bottom_at_y(r.top() + BASLIK);
        let (orta, alt) = orta.split_top_bottom_at_y(r.bottom() - ALT);
        if !self.kasa.acik_mi() {
            self.kilit_ekrani(ui, orta);
        } else {
            self.fare_kisayolu(ui.ctx());
            if genis {
                let (sol, sag) = orta.split_left_right_at_x(orta.left() + MENU);
                self.menu_ciz(ui, sol);
                self.govde(ui, sag, true);
            } else {
                self.govde(ui, orta, false);
            }
        }
        let kayma = ui.ctx().animate_bool_with_time_and_easing(Id::unique("menu-kayma"), self.menu, 0.15, emath::easing::cubic_in_out);
        if self.kasa.acik_mi() && !genis && kayma > 0.0 {
            let sol = Rect::from_min_size(orta.min - vec2(85.0 * (1.0 - kayma), 0.0), vec2(85.0, orta.height()));
            Area::new(Id::unique("menu")).order(Order::Foreground).fixed_pos(orta.min).constrain(false).show(ui.ctx(), |ui| {
                ui.set_clip_rect(orta);
                let disari = ui.interact(if self.menu { orta } else { sol }, Id::unique("menu-disi"), Sense::click());
                self.menu_dar(ui, sol);
                if disari.clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    self.menu = false;
                }
            });
        }
        self.pencere_ciz(ui, ui.ctx().content_rect());
        self.altbilgi(ui, alt);
        self.baslik(ui, ust, genis);
        self.kenarlar(ui, r);
        ui.painter().rect_stroke(r, 0.0, Stroke::new(1.0, h(0x1d2334)), StrokeKind::Inside);
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.birak();
    }
    #[cfg(debug_assertions)]
    fn raw_input_hook(&mut self, _: &Context, girdi: &mut RawInput) {
        if std::env::var_os("PASSWORDER_GORUNTU").is_some() {
            let yol = self.kasa.yol().with_file_name("komut.txt");
            self.komut.isle(&yol, girdi);
        }
    }
    fn persist_egui_memory(&self) -> bool {
        false
    }
}
