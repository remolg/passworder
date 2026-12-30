#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use eframe::egui::ViewportBuilder;
use passworder::{arayuz, sistem, tercih::Tercih};
use std::path::PathBuf;

fn main() -> eframe::Result {
    // Denemede başka klasör verilebilir; o zaman eski kasa da o klasörün içinde aranır, gerçeğine bakılmaz.
    let kok = |ad: &str| PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(ad);
    let (klasor, eski) = match std::env::var_os("PASSWORDER_VERI").map(PathBuf::from) {
        Some(k) => (k.clone(), k.join("eski")),
        None => (kok("passworder-rust"), kok("passworder")),
    };
    if let Err(e) = std::fs::create_dir_all(&klasor) {
        eprintln!("{}: {e}", klasor.display());
    }
    // Açık bir kopya varsa o öne gelir
    if !sistem::tek_kopya(&klasor) {
        return Ok(());
    }
    let gizli = std::env::args().any(|a| a == "--hidden");
    let t = Tercih::oku(&klasor);
    let mut v = ViewportBuilder::default()
        .with_title("Passworder")
        .with_decorations(false)
        .with_min_inner_size(if t.masaustu { arayuz::MASAUSTU_EN_AZ } else { arayuz::KUCUK })
        .with_inner_size(if t.masaustu { t.boyut.into() } else { arayuz::KUCUK })
        .with_maximized(t.masaustu && t.kapli);
    // Görüntü alınarak yapılan denemede pencere, o sırada yazı yazılan pencerenin önüne geçmesin
    if cfg!(debug_assertions) && std::env::var_os("PASSWORDER_GORUNTU").is_some() {
        v = v.with_active(false);
    }
    if let Some(k) = t.konum.filter(|_| t.masaustu) {
        v = v.with_position([k.0, k.1]);
    }
    if let Ok(i) = eframe::icon_data::from_png_bytes(include_bytes!("../varlik/icon.png")) {
        v = v.with_icon(i);
    }
    let secenek = eframe::NativeOptions { viewport: v, renderer: eframe::Renderer::Glow, ..Default::default() };
    eframe::run_native("passworder", secenek, Box::new(move |cc| Ok(Box::new(arayuz::Uygulama::yeni(cc, klasor, eski, t, gizli)))))
}
