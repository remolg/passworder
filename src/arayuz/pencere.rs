//! Ortada açılan pencereler: onaylar, klasör düzenleme, içe ve dışa aktarma.
use super::*;
use crate::sistem::{self, Secim};
use std::sync::{Arc, OnceLock};
use zeroize::Zeroize;

/// Penceredeki yazı kutuları ve altlarındaki hata; kapanınca kutular bellekten silinir.
#[derive(Default)]
pub struct Kutular(pub [String; 3], pub Option<&'static str>);
impl Drop for Kutular {
    fn drop(&mut self) {
        self.0.iter_mut().for_each(Zeroize::zeroize);
    }
}

pub enum Pencere {
    Kaydedilmemis(Hedef),
    Sil(String),
    KaliciSil(String),
    CopuBosalt,
    /// Boş kimlik yeni klasör demektir.
    Klasor { id: String, ad: String, logo: Option<String> },
    /// Kimlik, ad ve logo; vazgeçilirse düzenleme penceresine dönülür.
    KlasorSil(String, String, Option<String>),
    DisaAktar(Kutular),
    IceAktar(Kutular),
    Disaridan(Kutular),
}

impl Pencere {
    fn hata_yaz(&mut self, e: &'static str) {
        if let Pencere::DisaAktar(k) | Pencere::IceAktar(k) | Pencere::Disaridan(k) = self {
            k.1 = Some(e);
        }
    }
}

/// Pencerenin arkasında duran, bulanıklaştırılmış ekran.
pub enum Perde {
    Bekliyor(Instant, Arc<OnceLock<ColorImage>>),
    Hazir(Option<TextureHandle>),
}

enum Cevap {
    Vazgec,
    Tamam,
    /// "Kaydetme" ya da "klasörü sil" gibi ikinci yol.
    Diger,
}

impl Uygulama {
    /// Pencere açılmadan önceki ekranı ister; görüntü gelene kadar `None` döner.
    fn perde_hazir(&mut self, ctx: &Context) -> Option<Option<TextureId>> {
        if let Some(Perde::Bekliyor(t, g)) = &self.perde {
            if let Some(g) = g.get() {
                let g = bulanik(g, 6.0 * ctx.pixels_per_point());
                self.perde = Some(Perde::Hazir(Some(ctx.load_texture("perde", g, TextureOptions::LINEAR))));
            } else if t.elapsed().as_millis() > 200 {
                self.perde = Some(Perde::Hazir(None));
            }
        }
        match &self.perde {
            Some(Perde::Hazir(t)) => return Some(t.as_ref().map(TextureHandle::id)),
            Some(Perde::Bekliyor(..)) => {}
            None => {
                let g = Arc::new(OnceLock::new());
                let (hedef, c) = (g.clone(), ctx.clone());
                ctx.request_screenshot(move |r| {
                    let _ = hedef.set(ColorImage::clone(&r));
                    c.request_repaint();
                });
                self.perde = Some(Perde::Bekliyor(Instant::now(), g));
            }
        }
        ctx.request_repaint_after_secs(0.05);
        None
    }

    pub(super) fn pencere_ciz(&mut self, ui: &Ui, alan: Rect) {
        let Some(mut pen) = self.pencere.take() else {
            self.perde = None;
            return;
        };
        let Some(arka) = self.perde_hazir(ui.ctx()) else {
            self.pencere = Some(pen);
            return;
        };
        let boy_id = Id::unique("pencere-boyu");
        let w = (alan.width() - 24.0).min(340.0);
        let boy: f32 = ui.ctx().data(|d| d.get_temp(boy_id)).unwrap_or(240.0);
        let r = Rect::from_center_size(alan.center(), vec2(w, boy.min(alan.height() - 16.0)));
        let mut cevap = None;
        let yeni_boy = Area::new(Id::unique("pencere"))
            .order(Order::Foreground)
            .fixed_pos(alan.min)
            .constrain(false)
            .show(ui.ctx(), |ui| {
                ui.set_clip_rect(alan);
                // Katmanın boyu pencere kadar sayılmazsa fare tekerleği içeri ulaşmaz
                ui.expand_to_include_rect(alan);
                let dis = ui.interact(alan, Id::unique("pencere-disi"), Sense::click_and_drag());
                if dis.clicked() && dis.interact_pointer_pos().is_some_and(|q| !r.contains(q)) {
                    cevap = Some(Cevap::Vazgec);
                }
                if let Some(t) = arka {
                    let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
                    ui.painter().add(epaint::RectShape::filled(alan, 10.0, Color32::WHITE).with_texture(t, uv));
                } else {
                    ui.painter().rect_filled(alan, 10.0, say(h(0x020617), 0.52));
                }
                golge(ui.painter(), r, 14.0, 18, 50, say(h(0x020617), 0.28));
                kutu(ui.painter(), r, 14.0, h(0x151d31), beyaz(0.06));
                // Alt çubuk bulanık kaldığından hata pencerenin altında okunur
                if let Some(b) = self.bildirim.as_ref().filter(|b| b.hata) {
                    let g = kesik(ui.painter(), &b.yazi, f(12.0, K::Orta), TEHLIKE, alan.width() - 24.0);
                    let q = pos2(r.center().x - g.size().x / 2.0, (r.bottom() + 12.0).min(alan.bottom() - 10.0 - g.size().y));
                    ui.painter().galley(q, g, TEHLIKE);
                }
                let mut y = r.top();
                self.pencere_ici(ui, &mut pen, r, &mut y, &mut cevap);
                let q = r.right_top() + vec2(-28.0, 28.0);
                if ikon_dugme(ui, q, "pencere-kapat", simge::CARPI, 16.0, say(INK, 0.8), m("window.close")) {
                    cevap = Some(Cevap::Vazgec);
                }
                y - r.top()
            })
            .inner;
        if (yeni_boy - boy).abs() > 0.5 {
            ui.ctx().data_mut(|d| d.insert_temp(boy_id, yeni_boy));
            ui.ctx().request_repaint();
        }
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            cevap = Some(Cevap::Vazgec);
        }
        let Some(c) = cevap else {
            self.pencere = Some(pen);
            return;
        };
        ui.ctx().data_mut(|d| d.remove::<f32>(boy_id));
        self.pencere_cevap(ui.ctx(), pen, c);
    }

    fn pencere_ici(&self, ui: &mut Ui, pen: &mut Pencere, r: Rect, y: &mut f32, cevap: &mut Option<Cevap>) {
        let ad = |id: &str| {
            let v = self.kasa.veri();
            v.and_then(|v| v.kayit(id).or_else(|| v.cop.iter().map(|c| &c.kayit).find(|k| k.id == id))).map_or(String::new(), |k| k.servis.clone())
        };
        let sil = |s| (simge::COP, m(s), Tur::Tehlike);
        match pen {
            Pencere::Kaydedilmemis(_) => {
                let f = if self.bolum == Bolum::Ekle { &self.ekle } else { &self.form };
                let s = f.as_ref().map_or("", |f| f.k.servis.trim());
                let s = if s.is_empty() { m("quickAdd.title") } else { s };
                bas(ui, r, y, m("unsaved.title"), &md("unsaved.description", "service", s));
                *cevap = alt(ui, r, y, ("", m("unsaved.save"), Tur::Ana), Some(m("unsaved.discard")));
            }
            Pencere::Sil(id) => {
                bas(ui, r, y, m("dialog.deleteEntryTitle"), &md("dialog.deleteEntryConfirm", "service", ad(id)));
                *cevap = alt(ui, r, y, sil("passwords.deleteEntry"), None);
            }
            Pencere::KaliciSil(id) => {
                bas(ui, r, y, m("dialog.purgeEntryTitle"), &md("dialog.purgeEntryConfirm", "service", ad(id)));
                *cevap = alt(ui, r, y, ("", m("passwords.purgeEntry"), Tur::Tehlike), None);
            }
            Pencere::CopuBosalt => {
                bas(ui, r, y, m("dialog.emptyTrashTitle"), m("dialog.emptyTrashConfirm"));
                *cevap = alt(ui, r, y, ("", m("passwords.emptyTrash"), Tur::Tehlike), None);
            }
            Pencere::KlasorSil(_, ad, _) => {
                bas(ui, r, y, m("folders.deleteFolder"), &md("folders.deleteConfirm", "name", ad.as_str()));
                *cevap = alt(ui, r, y, sil("folders.deleteFolder"), None);
            }
            Pencere::Klasor { id, ad, logo } => *cevap = klasor_ici(ui, r, y, id.is_empty(), ad, logo),
            Pencere::DisaAktar(k) => {
                bas_genis(ui, r, y, m("settings.exportDialogTitle"), m("settings.exportDialogDescription"));
                let mut yazildi = false;
                yazildi |= sifre(ui, r, y, 0, &mut k.0[0], "settings.exportMasterPasswordLabel", "settings.exportMasterPasswordPlaceholder");
                yazildi |= sifre(ui, r, y, 1, &mut k.0[1], "settings.exportPasswordLabel", "settings.exportPasswordPlaceholder");
                yazildi |= sifre(ui, r, y, 2, &mut k.0[2], "settings.exportPasswordConfirmLabel", "settings.exportPasswordConfirmPlaceholder");
                hata_satiri(ui, r, y, &mut k.1, yazildi);
                *cevap = gonder(ui, r, y, m("settings.exportConfirm"));
            }
            Pencere::IceAktar(k) => {
                bas_genis(ui, r, y, m("settings.importDialogTitle"), m("settings.importDialogDescription"));
                let mut yazildi = false;
                let g = paragraf(ui.painter(), m("settings.importUnencryptedWarning"), f(12.0, K::Normal), SOLUK, r.width() - 34.0, 20.0);
                let boy = g.size().y;
                ui.painter().galley(pos2(r.left() + 17.0, *y), g, SOLUK);
                *y += boy + 12.0;
                yazildi |= sifre(ui, r, y, 0, &mut k.0[0], "settings.importMasterPasswordLabel", "settings.importMasterPasswordPlaceholder");
                yazildi |= sifre(ui, r, y, 1, &mut k.0[1], "settings.importPasswordLabel", "settings.importPasswordPlaceholder");
                hata_satiri(ui, r, y, &mut k.1, yazildi);
                *cevap = gonder(ui, r, y, m("settings.importConfirm"));
            }
            Pencere::Disaridan(k) => {
                bas_genis(ui, r, y, m("settings.importExternalDialogTitle"), m("settings.importExternalDialogDescription"));
                let mut yazildi = false;
                yazildi |= sifre(ui, r, y, 0, &mut k.0[0], "settings.importMasterPasswordLabel", "settings.importMasterPasswordPlaceholder");
                hata_satiri(ui, r, y, &mut k.1, yazildi);
                *cevap = gonder(ui, r, y, m("settings.importExternalConfirm"));
            }
        }
    }

    fn pencere_cevap(&mut self, ctx: &Context, pen: Pencere, c: Cevap) {
        let gizli = matches!(pen, Pencere::DisaAktar(_) | Pencere::IceAktar(_) | Pencere::Disaridan(_));
        if let Cevap::Vazgec = c {
            if gizli {
                yazilari_unut(ctx);
            }
            if let Pencere::KlasorSil(id, ad, logo) = pen {
                self.pencere = Some(Pencere::Klasor { id, ad, logo });
            }
            return;
        }
        match (pen, c) {
            (Pencere::Kaydedilmemis(h), Cevap::Diger) => {
                if self.bolum == Bolum::Ekle {
                    self.ekle = None;
                    self.bolum = self.geri;
                } else {
                    self.gec(ctx, h);
                }
            }
            (Pencere::Kaydedilmemis(h), _) => {
                let ekle = self.bolum == Bolum::Ekle;
                if self.kaydet() && !ekle {
                    self.gec(ctx, h);
                }
            }
            (Pencere::Sil(id), _) => {
                let s = self.kasa.sil(&id);
                if self.sonuc(s, "notice.entryTrashed") {
                    self.form = None;
                }
            }
            (Pencere::KaliciSil(id), _) => {
                let s = self.kasa.copten_sil(&id);
                self.sonuc(s, "notice.entryPurged");
            }
            (Pencere::CopuBosalt, _) => {
                let s = self.kasa.copu_bosalt();
                self.sonuc(s, "notice.trashEmptied");
            }
            (Pencere::KlasorSil(id, ..), _) => {
                let s = self.kasa.klasor_sil(&id);
                if self.sonuc(s, "notice.folderDeleted") {
                    self.klasor = None;
                }
            }
            (Pencere::Klasor { id, ad, logo }, Cevap::Diger) => self.pencere = Some(Pencere::KlasorSil(id, ad, logo)),
            (Pencere::Klasor { id, ad, logo }, _) => {
                let oldu = if id.is_empty() {
                    let s = self.kasa.klasor_ekle(&ad, logo.clone());
                    self.sonuc(s, "notice.folderCreated")
                } else {
                    let s = self.kasa.klasor_duzenle(&id, &ad, logo.clone());
                    self.sonuc(s, "notice.folderUpdated")
                };
                if !oldu {
                    self.pencere = Some(Pencere::Klasor { id, ad, logo });
                }
            }
            // Dosya seçilene kadar pencere açık kalır; sonuç `aktar` ile tamamlanır
            (mut p, _) => {
                let ne = match &p {
                    Pencere::DisaAktar(k) => match disa_denetle(k) {
                        Ok(()) => self.kasa.ana_sifre_dogru(&k.0[0]).map(|_| Secim::DisaAktar),
                        Err(e) => Err(e),
                    },
                    Pencere::IceAktar(k) => self.kasa.ana_sifre_dogru(&k.0[0]).map(|_| Secim::IceAktar),
                    Pencere::Disaridan(k) => self.kasa.ana_sifre_dogru(&k.0[0]).map(|_| Secim::Disaridan),
                    _ => return,
                };
                match ne {
                    Ok(n) => sistem::dosya_sec(n),
                    Err(e) => p.hata_yaz(e),
                }
                self.pencere = Some(p);
            }
        }
    }

    /// Dosya seçildi: açık penceredeki şifrelerle aktarır.
    pub(super) fn aktar(&mut self, ctx: &Context, ne: Secim, yol: &std::path::Path) {
        let Some(mut pen) = self.pencere.take() else { return };
        let ozet = match (&pen, ne) {
            (Pencere::DisaAktar(k), Secim::DisaAktar) => {
                match self.kasa.disa_aktar(yol, &k.0[1], &k.0[0]) {
                    Err(e) => {
                        pen.hata_yaz(e);
                        self.pencere = Some(pen);
                    }
                    s => {
                        self.sonuc(s, "notice.exportCompleted");
                        yazilari_unut(ctx);
                    }
                }
                return;
            }
            (Pencere::IceAktar(k), Secim::IceAktar) => self.kasa.ice_aktar(yol, &k.0[1], &k.0[0]),
            (Pencere::Disaridan(k), Secim::Disaridan) => self.kasa.disaridan_aktar(yol, &k.0[0]),
            _ => {
                self.pencere = Some(pen);
                return;
            }
        };
        match ozet {
            Ok(o) => {
                let disaridan = ne == Secim::Disaridan;
                let s = m(match (disaridan, o.sifresiz) {
                    (true, _) => "notice.importExternalCompleted",
                    (_, true) => "notice.importCompletedUnencrypted",
                    _ => "notice.importCompleted",
                });
                let s = [("{added}", o.eklenen), ("{updated}", o.guncellenen), ("{skipped}", o.atlanan), ("{foldersAdded}", o.klasor)]
                    .iter()
                    .fold(s.to_string(), |s, (ad, n)| s.replace(ad, &n.to_string()));
                yazilari_unut(ctx);
                self.bildir(s);
                if let Some(b) = &mut self.bildirim {
                    b.bitis += Duration::from_secs(4);
                }
                // Açık kayıt güncellenmiş olabilir
                self.form = None;
            }
            Err(e) => {
                pen.hata_yaz(e);
                self.pencere = Some(pen);
            }
        }
    }
}

fn disa_denetle(k: &Kutular) -> Sonuc<()> {
    let [ana, sifre, tekrar] = &k.0;
    if ana.is_empty() {
        Err("errors.currentPasswordRequired")
    } else if sifre.is_empty() {
        Err("errors.exportPasswordRequired")
    } else if sifre.chars().count() < 8 {
        Err("errors.exportPasswordTooShort")
    } else if sifre != tekrar {
        Err("errors.exportPasswordMismatch")
    } else {
        Ok(())
    }
}
/// Şifre kutularının geri alma geçmişi arayüz belleğinde kalmasın.
pub fn yazilari_unut(ctx: &Context) {
    ctx.memory_mut(|m| m.data.clear());
}

fn metin(ui: &Ui, x: f32, y: &mut f32, w: f32, s: &str, font: FontId, renk: Color32, lh: f32) {
    let g = paragraf(ui.painter(), s, font, renk, w, lh);
    let boy = g.size().y;
    ui.painter().galley(pos2(x, *y), g, renk);
    *y += boy;
}
/// Görüntüyü yarıya küçültüp üç kez ortalayarak bulanıklaştırır; `yayilma` özgün piksel cinsindendir.
fn bulanik(g: &ColorImage, yayilma: f32) -> ColorImage {
    let [w, h] = [(g.resolution()[0] / 2).max(1), (g.resolution()[1] / 2).max(1)];
    let mut p: Vec<[u16; 3]> = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let mut t = [0u16; 3];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let q = g.pixels()[(y * 2 + dy).min(g.resolution()[1] - 1) * g.resolution()[0] + (x * 2 + dx).min(g.resolution()[0] - 1)];
                (0..3).for_each(|k| t[k] += u16::from(q[k]));
            }
            // Ara adımlarda yuvarlama birikmesin diye 16 kat duyarlı tutulur
            p.push(t.map(|v| v * 4));
        }
    }
    let r = ((yayilma * yayilma + 1.0).sqrt() / 2.0).round().max(1.0) as usize;
    let mut satir = vec![[0u16; 3]; w.max(h)];
    for _ in 0..3 {
        (0..h).for_each(|y| ortala(&mut p, &mut satir, y * w, 1, w, r));
        (0..w).for_each(|x| ortala(&mut p, &mut satir, x, w, h, r));
    }
    ColorImage::new([w, h], p.iter().map(|q| Color32::from_rgb((q[0] / 16) as u8, (q[1] / 16) as u8, (q[2] / 16) as u8)).collect())
}
/// Bir satırı ya da sütunu `2r+1` genişliğindeki ortalamasıyla değiştirir.
fn ortala(p: &mut [[u16; 3]], satir: &mut [[u16; 3]], bas: usize, adim: usize, n: usize, r: usize) {
    (0..n).for_each(|i| satir[i] = p[bas + i * adim]);
    let al = |i: isize| satir[i.clamp(0, n as isize - 1) as usize];
    let (r, en) = (r as isize, 2 * r as u32 + 1);
    let mut t = [0u32; 3];
    (-r..=r).for_each(|i| (0..3).for_each(|k| t[k] += u32::from(al(i)[k])));
    for i in 0..n {
        p[bas + i * adim] = t.map(|v| ((v + en / 2) / en) as u16);
        let (ekle, cik) = (al(i as isize + r + 1), al(i as isize - r));
        (0..3).for_each(|k| t[k] = t[k] + u32::from(ekle[k]) - u32::from(cik[k]));
    }
}

/// Başlık, açıklama ve altındaki çizgi.
fn bas(ui: &Ui, r: Rect, y: &mut f32, baslik: &str, aciklama: &str) {
    let x = r.left() + 21.0;
    baslik_yaz(ui.painter(), x, *y + 33.0, baslik, 15.0);
    *y += 50.0;
    metin(ui, x, y, r.width() - 70.0, aciklama, f(12.0, K::Normal), SOLUK, 24.0);
    *y += 20.5;
    yatay(ui.painter(), r.x_range().shrink(1.0), *y + 0.5);
}
/// İçe ve dışa aktarma pencerelerinin başlığı.
fn bas_genis(ui: &Ui, r: Rect, y: &mut f32, baslik: &str, aciklama: &str) {
    let x = r.left() + 17.0;
    baslik_yaz(ui.painter(), x, *y + 27.0, baslik, 18.0);
    *y += 40.0;
    metin(ui, x, y, r.width() - 34.0, aciklama, f(14.0, K::Normal), SOLUK, 20.0);
    *y += 17.0;
}
fn sifre(ui: &mut Ui, r: Rect, y: &mut f32, sira: usize, s: &mut String, ad: &'static str, ipucu: &'static str) -> bool {
    let x = r.left() + 17.0;
    etiket_yaz(ui.painter(), x, *y + 7.0, m(ad));
    let c = girdi(ui, Rect::from_min_size(pos2(x, *y + 32.0), vec2(r.width() - 34.0, 40.0)), Id::unique(("pencere-sifre", sira)), s, m(ipucu), 12.0, 12.0, true);
    if sira == 0 {
        ilk_odak(ui, &c);
    }
    *y += 84.0;
    c.changed()
}
/// Aktarma hatası pencerenin içinde yazar; alt çubuk arkada bulanık kaldığından orada okunmaz.
fn hata_satiri(ui: &Ui, r: Rect, y: &mut f32, hata: &mut Option<&'static str>, yazildi: bool) {
    if yazildi {
        *hata = None;
    }
    let Some(s) = hata else { return };
    let g = paragraf(ui.painter(), m(s), f(12.0, K::Normal), TEHLIKE, r.width() - 34.0, 18.0);
    let boy = g.size().y;
    ui.painter().galley(pos2(r.left() + 17.0, *y), g, TEHLIKE);
    *y += boy + 16.0;
}
/// Aktarma pencerelerinin tek düğmesi.
fn gonder(ui: &Ui, r: Rect, y: &mut f32, yazi: &str) -> Option<Cevap> {
    let q = Rect::from_min_size(pos2(r.left() + 17.0, *y), vec2(r.width() - 34.0, 40.0));
    *y += 57.0;
    (dugme(ui, q, "pencere-tamam", "", yazi, Tur::Ana) || ui.input(|i| i.key_pressed(Key::Enter))).then_some(Cevap::Tamam)
}
/// Pencere yeni açıldıysa ilk kutu seçili gelir.
fn ilk_odak(ui: &Ui, c: &Response) {
    if ui.ctx().data(|d| d.get_temp::<f32>(Id::unique("pencere-boyu"))).is_none() {
        c.request_focus();
        let mut s = TextEdit::load_state(ui.ctx(), c.id).unwrap_or_default();
        let hepsi = text::CCursorRange::two(text::CCursor::new(0), text::CCursor::new(usize::MAX));
        s.cursor.set_char_range(Some(hepsi));
        s.store(ui.ctx(), c.id);
    }
}
/// Klasör ekleme ve düzenleme.
fn klasor_ici(ui: &mut Ui, r: Rect, y: &mut f32, yeni: bool, ad: &mut String, logo: &mut Option<String>) -> Option<Cevap> {
    let (b, a) = if yeni { ("folders.create", "folders.createDescription") } else { ("folders.editTitle", "folders.editDescription") };
    *y += 1.0;
    bas(ui, r, y, m(b), m(a));
    *y -= 1.0;
    let pencere = ui.clip_rect().height();
    let govde = Rect::from_min_size(pos2(r.left() + 1.0, *y + 1.0), vec2(r.width() - 2.0, (pencere * 0.58).min(456.0) - 1.0));
    super::liste::kaydir(ui, govde, "klasor-govde", |ui| {
        let q = ui.cursor().min + vec2(20.0, 6.0);
        let w = govde.width() - 44.0;
        etiket_yaz(ui.painter(), q.x, q.y + 21.0, m("folders.name"));
        let c = girdi(ui, Rect::from_min_size(q + vec2(0.0, 46.0), vec2(w, 40.0)), Id::unique("klasor-adi"), ad, m("folders.namePlaceholder"), 12.0, 12.0, false);
        ilk_odak(ui, &c);
        etiket_yaz(ui.painter(), q.x, q.y + 113.0, m("folders.logo"));
        let isim = logo.as_deref().and_then(logo::ad).unwrap_or(m("fields.logoFallback"));
        form::logo_satiri(ui, Rect::from_min_size(q + vec2(0.0, 142.0), vec2(w, 66.0)), isim, logo.as_deref(), None, ad, None);
        let kap = Rect::from_min_size(q + vec2(0.0, 220.0), vec2(w, 210.0));
        let s = super::liste::kaydir(ui, kap.shrink(1.0), "klasor-logolari", |ui| {
            let bas = ui.cursor().min - Vec2::splat(1.0);
            let (s, boy) = form::logo_izgarasi(ui, bas, w, ad, logo.as_deref(), None, false);
            ui.allocate_space(vec2(w - 2.0, boy - 2.0));
            s
        });
        kutu(ui.painter(), kap, 16.0, Color32::TRANSPARENT, beyaz(0.06));
        match s {
            Some(form::LogoSecim::Harf) => *logo = None,
            Some(form::LogoSecim::Hazir(l)) => {
                *logo = Some(l.into());
                if ad.trim().is_empty() {
                    *ad = logo::ad(l).unwrap_or_default().into();
                }
            }
            _ => {}
        }
        ui.allocate_space(vec2(govde.width(), 456.0));
    });
    *y = govde.bottom();
    let p = ui.painter();
    yatay(p, r.x_range().shrink(1.0), *y + 0.5);
    // Düzenlemede silme simgesi satırı biraz yükseltir
    let ek = if yeni { 0.0 } else { 4.0 };
    let q = pos2(r.right() - 21.0, *y + 17.0 + ek / 2.0);
    *y += 66.0 + ek;
    let yazi = m(if yeni { "folders.create" } else { "folders.saveEdit" });
    let dolu = !ad.trim().is_empty();
    let (en_t, en_v) = (dugme_eni(p, "", yazi), dugme_eni(p, "", m("common.cancel")));
    let t = Rect::from_min_size(q - vec2(en_t, 0.0), vec2(en_t, 32.0));
    if !yeni && ikon_dugme(ui, pos2(r.left() + 39.0, q.y + 16.0), "pencere-diger", simge::COP, 16.0, TEHLIKE, m("folders.deleteFolder")) {
        return Some(Cevap::Diger);
    }
    if dugme(ui, Rect::from_min_size(t.min - vec2(en_v + 8.0, 0.0), vec2(en_v, 32.0)), "pencere-vazgec", "", m("common.cancel"), Tur::Duz) {
        return Some(Cevap::Vazgec);
    }
    // Ad yazılmadan düğme soluk durur ve basılmaz
    let bas = ui.add_enabled_ui(dolu, |ui| dugme(ui, t, "pencere-tamam", "", yazi, Tur::Ana)).inner;
    (dolu && (bas || ui.input(|i| i.key_pressed(Key::Enter)))).then_some(Cevap::Tamam)
}
/// Alt düğmeler: dar pencerede alt alta, genişte yan yana. Enter olumlu düğme yerine geçer, silmede geçmez.
fn alt(ui: &Ui, r: Rect, y: &mut f32, tamam: (&str, &str, Tur), diger: Option<&str>) -> Option<Cevap> {
    let siler = matches!(tamam.2, Tur::Tehlike);
    let mut c = (!siler && ui.input(|i| i.key_pressed(Key::Enter))).then_some(Cevap::Tamam);
    let mut hepsi = vec![("pencere-tamam", tamam.0, tamam.1, tamam.2, Cevap::Tamam)];
    if let Some(s) = diger {
        hepsi.push(("pencere-diger", "", s, Tur::Duz, Cevap::Diger));
    }
    hepsi.push(("pencere-vazgec", "", m("common.cancel"), Tur::Duz, Cevap::Vazgec));
    let yan = ui.clip_rect().width() >= 640.0;
    *y += 17.0;
    let mut sag = r.right() - 21.0;
    for (id, ikon, yazi, tur, sonuc) in hepsi {
        let w = if yan { en(ui.painter(), yazi, f(14.0, K::Orta)) + 34.0 + if ikon.is_empty() { 0.0 } else { 24.0 } } else { r.width() - 42.0 };
        if dugme(ui, Rect::from_min_size(pos2(sag - w, *y), vec2(w, 40.0)), id, ikon, yazi, tur) {
            c = Some(sonuc);
        }
        if yan {
            sag -= w + 8.0;
        } else {
            *y += 48.0;
        }
    }
    *y += if yan { 57.0 } else { 9.0 };
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bulanik_duz_rengi_korur_kenari_yumusatir() {
        let duz = ColorImage::filled([40, 30], Color32::from_rgb(10, 200, 77));
        assert!(bulanik(&duz, 6.0).pixels().iter().all(|q| *q == Color32::from_rgb(10, 200, 77)));
        let mut iki = ColorImage::filled([80, 4], Color32::BLACK);
        (0..320).filter(|i| i % 80 >= 40).for_each(|i| iki.pixels_mut()[i] = Color32::WHITE);
        let b = bulanik(&iki, 6.0);
        assert_eq!(b.resolution(), [40, 2]);
        assert!(b.pixels()[2].r() < 3 && b.pixels()[37].r() > 252);
        assert!((100..156).contains(&b.pixels()[20].r()));
        assert!(b.pixels()[..40].windows(2).all(|q| q[0].r() <= q[1].r()));
    }
}
