//! Hazır logolar, özel logo ve logosu olmayan kaydın baş harfleri.
use super::cizim::*;
use eframe::egui::*;
use std::cell::RefCell;
use std::collections::HashMap;

/// Kimlik (aynı zamanda etiketi), ad, resim.
pub static LOGOLAR: [(&str, &str, &[u8]); 35] = [
    ("metamask", "MetaMask", include_bytes!("../../varlik/logo/metamask.png")),
    ("wordpress", "WordPress", include_bytes!("../../varlik/logo/wordpress.png")),
    ("gmail", "Gmail", include_bytes!("../../varlik/logo/gmail.png")),
    ("mail", "Mail", include_bytes!("../../varlik/logo/mail.png")),
    ("steam", "Steam", include_bytes!("../../varlik/logo/steam.png")),
    ("instagram", "Instagram", include_bytes!("../../varlik/logo/instagram.png")),
    ("discord", "Discord", include_bytes!("../../varlik/logo/discord.png")),
    ("microsoft", "Microsoft", include_bytes!("../../varlik/logo/microsoft.png")),
    ("lol", "League of Legends", include_bytes!("../../varlik/logo/lol.png")),
    ("valorant", "Valorant", include_bytes!("../../varlik/logo/valorant.png")),
    ("tft", "Teamfight Tactics", include_bytes!("../../varlik/logo/tft.png")),
    ("ea", "EA", include_bytes!("../../varlik/logo/ea.png")),
    ("facebook", "Facebook", include_bytes!("../../varlik/logo/facebook.png")),
    ("adobe", "Adobe", include_bytes!("../../varlik/logo/adobe.png")),
    ("amazon", "Amazon", include_bytes!("../../varlik/logo/amazon.png")),
    ("apple", "Apple", include_bytes!("../../varlik/logo/apple.png")),
    ("binance", "Binance", include_bytes!("../../varlik/logo/binance.png")),
    ("epic-games", "Epic Games", include_bytes!("../../varlik/logo/epic-games.png")),
    ("figma", "Figma", include_bytes!("../../varlik/logo/figma.png")),
    ("github", "GitHub", include_bytes!("../../varlik/logo/github.png")),
    ("gitlab", "GitLab", include_bytes!("../../varlik/logo/gitlab.png")),
    ("google", "Google", include_bytes!("../../varlik/logo/google.png")),
    ("icloud", "iCloud", include_bytes!("../../varlik/logo/icloud.png")),
    ("linkedin", "LinkedIn", include_bytes!("../../varlik/logo/linkedin.png")),
    ("netflix", "Netflix", include_bytes!("../../varlik/logo/netflix.png")),
    ("notion", "Notion", include_bytes!("../../varlik/logo/notion.png")),
    ("outlook", "Outlook", include_bytes!("../../varlik/logo/outlook.png")),
    ("reddit", "Reddit", include_bytes!("../../varlik/logo/reddit.png")),
    ("snapchat", "Snapchat", include_bytes!("../../varlik/logo/snapchat.png")),
    ("spotify", "Spotify", include_bytes!("../../varlik/logo/spotify.png")),
    ("telegram", "Telegram", include_bytes!("../../varlik/logo/telegram.png")),
    ("tiktok", "TikTok", include_bytes!("../../varlik/logo/tiktok.png")),
    ("whatsapp", "WhatsApp", include_bytes!("../../varlik/logo/whatsapp.png")),
    ("x", "X", include_bytes!("../../varlik/logo/x.png")),
    ("youtube", "YouTube", include_bytes!("../../varlik/logo/youtube.png")),
];
const OZEL_SINIR: usize = 64 * 1024;

thread_local!(static ONBELLEK: RefCell<HashMap<String, Option<TextureHandle>>> = RefCell::default());

pub fn ad(id: &str) -> Option<&'static str> {
    LOGOLAR.iter().find(|l| l.0 == id).map(|l| l.1)
}

fn coz(b: &[u8]) -> Option<image::DynamicImage> {
    let mut o = image::ImageReader::new(std::io::Cursor::new(b)).with_guessed_format().ok()?;
    let mut s = image::Limits::default();
    (s.max_image_width, s.max_image_height, s.max_alloc) = (Some(4096), Some(4096), Some(128 << 20));
    o.limits(s);
    o.decode().ok()
}
fn doku(ctx: &Context, ad: &str, b: &[u8]) -> Option<TextureHandle> {
    let r = coz(b)?.thumbnail(96, 96).to_rgba8();
    let c = ColorImage::from_rgba_unmultiplied([r.width() as usize, r.height() as usize], &r);
    Some(ctx.load_texture(ad, c, TextureOptions { mipmap_mode: Some(TextureFilter::Linear), ..TextureOptions::LINEAR }))
}

/// Seçilen resmi kayda konacak biçime (`data:` adresi) çevirir.
pub fn ozel_oku(yol: &std::path::Path) -> Result<String, &'static str> {
    use base64::Engine;
    if std::fs::metadata(yol).map_or(0, |m| m.len()) > OZEL_SINIR as u64 {
        return Err("errors.customLogoTooLarge");
    }
    let b = std::fs::read(yol).map_err(|_| "errors.customLogoInvalid")?;
    let tur = match image::guess_format(&b) {
        Ok(image::ImageFormat::Png) => "png",
        Ok(image::ImageFormat::Jpeg) => "jpeg",
        Ok(image::ImageFormat::WebP) => "webp",
        _ => return Err("errors.customLogoInvalid"),
    };
    coz(&b).ok_or("errors.customLogoInvalid")?;
    let s = format!("data:image/{tur};base64,{}", base64::engine::general_purpose::STANDARD.encode(&b));
    crate::kasa::veri::ozel_logo(&s).ok_or("errors.customLogoInvalid")
}

fn harfler(ad: &str) -> String {
    let s: String = ad.split_whitespace().take(2).filter_map(|k| k.chars().next()).collect();
    if s.is_empty() { "?".into() } else if super::yazilar::turkce() { s.replace('i', "İ").to_uppercase() } else { s.to_uppercase() }
}

/// Logoyu ortalayıp çizer: özel logo, hazır logo, yoksa baş harfler.
pub fn rozet(p: &Painter, orta: Pos2, boy: f32, logo: Option<&str>, ozel: Option<&str>, isim: &str) {
    let anahtar = ozel.or(logo).unwrap_or("");
    let d = ONBELLEK.with_borrow_mut(|o| {
        if anahtar.is_empty() {
            return None;
        }
        if let Some(d) = o.get(anahtar) {
            return d.clone();
        }
        let d = match ozel {
            Some(v) => {
                use base64::Engine;
                let b = v.split_once(',').and_then(|x| base64::engine::general_purpose::STANDARD.decode(x.1).ok());
                b.and_then(|b| doku(p.ctx(), "ozel", &b))
            }
            None => LOGOLAR.iter().find(|l| l.0 == anahtar).and_then(|l| doku(p.ctx(), l.0, l.2)),
        };
        o.insert(anahtar.to_string(), d.clone());
        d
    });
    match d {
        Some(d) => {
            let s = d.resolution_vec2();
            p.image(d.id(), Rect::from_center_size(orta, s * boy / s.max_elem()), Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
        }
        None => {
            yaz(p, orta - vec2(0.0, if boy >= 30.0 { 1.0 } else { 0.0 }), Align2::CENTER_CENTER, &harfler(isim), f(if boy >= 30.0 { boy * 0.625 } else { 6.0 + boy * 0.5 }, K::Yari), MOR);
        }
    }
}
/// Köşesi yuvarlak kutunun içinde logo.
pub fn rozet_kutu(p: &Painter, r: Rect, logo: Option<&str>, ozel: Option<&str>, isim: &str) {
    let w = r.width();
    p.rect_filled(r, if w > 42.0 { 14.0 } else { 12.0 }, beyaz(if w > 60.0 { 0.03 } else { 0.04 }));
    rozet(p, r.center(), if w > 60.0 { w * 0.445 } else { w * 0.5 }, logo, ozel, isim);
}
