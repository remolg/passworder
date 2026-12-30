//! Yalnız hata ayıklama derlemesinde: `komut.txt` içindeki satırları fare ve klavye olayı gibi işler.
use super::*;
use std::collections::VecDeque;

#[derive(Default)]
pub struct Deneme {
    sira: VecDeque<Vec<Event>>,
    yer: Pos2,
    resim: Option<std::path::PathBuf>,
}

impl Deneme {
    fn oku(&mut self, yol: &std::path::Path) {
        let Ok(s) = std::fs::read_to_string(yol) else { return };
        if std::fs::remove_file(yol).is_err() {
            return;
        }
        let dugme = |q: Pos2, b: PointerButton, pressed: bool| Event::PointerButton { pos: q, button: b, pressed, modifiers: Modifiers::NONE };
        for satir in s.lines() {
            let (ne, kalan) = satir.trim().split_once(' ').unwrap_or((satir.trim(), ""));
            let n: Vec<f32> = kalan.split(' ').filter_map(|x| x.parse().ok()).collect();
            let sol = PointerButton::Primary;
            match (ne, n.as_slice()) {
                ("tik", [x, y]) => {
                    let q = pos2(*x, *y);
                    self.sira.extend([vec![Event::PointerMoved(q)], vec![dugme(q, sol, true)], vec![dugme(q, sol, false)], vec![]]);
                }
                ("ustune", [x, y]) => self.sira.push_back(vec![Event::PointerMoved(pos2(*x, *y))]),
                ("surukle", [x, y, x2, y2]) => {
                    let (a, b) = (pos2(*x, *y), pos2(*x2, *y2));
                    self.sira.extend([vec![Event::PointerMoved(a)], vec![dugme(a, sol, true)]]);
                    self.sira.extend((1..=12).map(|i| vec![Event::PointerMoved(a.lerp(b, i as f32 / 12.0))]));
                    self.sira.extend([vec![], vec![], vec![dugme(b, sol, false)]]);
                }
                ("kaydir", [x, y, d]) => {
                    self.sira.push_back(vec![Event::PointerMoved(pos2(*x, *y))]);
                    self.sira.push_back(vec![Event::MouseWheel { unit: MouseWheelUnit::Point, delta: vec2(0.0, *d), phase: TouchPhase::Move, source: MouseWheelSource::Wheel, modifiers: Modifiers::NONE }]);
                }
                ("resim", _) => self.resim = Some(kalan.into()),
                ("yaz", _) => self.sira.push_back(vec![Event::Text(kalan.into())]),
                ("tus", _) => {
                    let mut m = Modifiers::NONE;
                    let mut tus = None;
                    for x in kalan.split('+') {
                        match x {
                            "Ctrl" => (m.ctrl, m.command) = (true, true),
                            "Alt" => m.alt = true,
                            "Shift" => m.shift = true,
                            _ => tus = Key::from_name(x),
                        }
                    }
                    if let Some(key) = tus {
                        let o = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: m };
                        self.sira.extend([vec![o(true)], vec![o(false)]]);
                    }
                }
                _ => {}
            }
        }
    }
    pub fn isle(&mut self, yol: &std::path::Path, girdi: &mut RawInput) {
        if self.sira.is_empty() {
            self.oku(yol);
        }
        // Pencere arkada da olsa kısayol kutuları denensin
        girdi.focused = true;
        // Gerçek fare ve klavye denemeyi bozmasın; sıra boşken olay üretilmez ki otomatik kilit denenebilsin
        girdi.events.retain(|e| !matches!(e, Event::Key { .. } | Event::Text(_) | Event::Ime(_) | Event::Paste(_) | Event::PointerMoved(_) | Event::PointerGone | Event::PointerButton { .. } | Event::MouseWheel { .. }));
        if let Some(o) = self.sira.pop_front() {
            let mut basili = Modifiers::NONE;
            girdi.events.push(Event::PointerMoved(self.yer));
            for e in &o {
                match e {
                    Event::PointerMoved(q) => self.yer = *q,
                    Event::Key { modifiers, .. } => basili = *modifiers,
                    _ => {}
                }
            }
            girdi.events.push(Event::ModifiersChanged(basili));
            girdi.events.extend(o);
        }
    }
    /// Her çizimde çağrılır: kare iki kez çizilirse çizimden önce verilen istek eskimiş sayılıp atılıyor
    pub fn uyandir(&mut self, ctx: &Context) {
        // Görüntü uygulamanın kendi çiziminden alınır: görünmeyen masaüstünde de çalışır
        if self.sira.is_empty()
            && let Some(yol) = self.resim.take()
        {
            ctx.request_screenshot(move |g| {
                let mut b = format!("P6 {} {} 255\n", g.resolution()[0], g.resolution()[1]).into_bytes();
                g.pixels().iter().for_each(|q| b.extend([q[0], q[1], q[2]]));
                let _ = std::fs::write(yol, b);
            });
        }
        ctx.request_repaint_after(Duration::from_millis(if self.sira.is_empty() { 60 } else { 16 }));
    }
}
