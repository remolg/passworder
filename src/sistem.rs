//! Windows işleri: tepsi, genel kısayollar, ekran kilidi, pano, dosya seçme, otomatik yazma, açılışta başlama.
use crate::arayuz::yazilar::m;
use std::ffi::{OsStr, c_void};
use std::os::windows::{ffi::OsStrExt, process::CommandExt};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::{Dwm::*, Gdi::*};
use windows_sys::Win32::System::{DataExchange::*, LibraryLoader::GetModuleHandleW, Memory::*, Registry::*, RemoteDesktop::*, Threading::CreateMutexW};
use windows_sys::Win32::UI::Controls::Dialogs::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Arka plandaki pencerenin arayüze bildirdikleri.
#[derive(Clone, Debug, PartialEq)]
pub enum Olay {
    Goster,
    AcKapat,
    Gizle,
    Cik,
    Kilitle,
    EkranDegisti,
    /// Genel kısayol; numara kaydedilirken verilir.
    Kisayol(usize),
    YazmaBitti(Result<(), &'static str>),
    /// Seçilen dosya (seçilmediyse boş) ve ne için istendiği.
    Dosya(Secim, Option<PathBuf>),
    YeniSurum(String),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Secim {
    Logo,
    Qr,
    DisaAktar,
    IceAktar,
    Disaridan,
}

const TEPSI: u32 = WM_APP + 1;
const GOSTER: u32 = WM_APP + 2;
const KISAYOL: u32 = WM_APP + 3;
const YENILE: u32 = WM_APP + 4;
const ID_GOSTER: i32 = 1;
const ID_ESC: i32 = 2;
const ID_ILK: i32 = 100;
const SINIF: &str = "PassworderRustTepsi";

static ANA: AtomicIsize = AtomicIsize::new(0);
static IPTAL: AtomicBool = AtomicBool::new(false);
static YOLLA: OnceLock<Box<dyn Fn(Olay) + Send + Sync>> = OnceLock::new();
static TEPSI_YENI: OnceLock<u32> = OnceLock::new();

fn yolla(o: Olay) {
    if let Some(y) = YOLLA.get() {
        y(o);
    }
}
fn genis(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}
fn ana() -> HWND {
    ANA.load(SeqCst) as HWND
}
/// Veri klasörüne özel ad: deneme kopyası asıl uygulamayla karışmasın.
fn kopya_adi(klasor: &Path) -> String {
    let h = klasor.to_string_lossy().to_lowercase().bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    format!("passworder-rust-{h:016x}")
}

/// Uygulama zaten açıksa onu öne getirir ve `false` döner.
pub fn tek_kopya(klasor: &Path) -> bool {
    let ad = genis(kopya_adi(klasor));
    unsafe {
        // Tutamak bilerek kapatılmaz: uygulama açık kaldıkça kilit sürer
        if CreateMutexW(null(), 0, ad.as_ptr()).is_null() || GetLastError() != ERROR_ALREADY_EXISTS {
            return true;
        }
        for _ in 0..30 {
            let h = FindWindowW(genis(SINIF).as_ptr(), ad.as_ptr());
            if !h.is_null() {
                let mut pid = 0;
                GetWindowThreadProcessId(h, &mut pid);
                AllowSetForegroundWindow(pid);
                PostMessageW(h, GOSTER, 0, 0);
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    false
}

pub struct Sistem {
    tepsi: isize,
    pub gelen: Receiver<Olay>,
    kayitli: Vec<(i32, String)>,
}

/// winit gölge için pencerenin üstünde bir piksellik boş şerit bırakıyor; içerik pencerenin tamamını kaplasın.
/// Alt+F4 ve görev çubuğundan kapatma da çarpı gibi tepsiye gizler; çıkış tepsi menüsündedir.
unsafe extern "system" fn cerceve(w: HWND, m: u32, a: WPARAM, b: LPARAM, _: usize, _: usize) -> LRESULT {
    if m == WM_CLOSE {
        gizle();
        return 0;
    }
    unsafe { if m == WM_NCCALCSIZE && a != 0 && IsZoomed(w) == 0 { 0 } else { DefSubclassProc(w, m, a, b) } }
}

impl Sistem {
    /// `uyandir`: olay geldiğinde arayüzü uyandırır.
    pub fn yeni(pencere: isize, klasor: &Path, uyandir: impl Fn() + Send + Sync + 'static) -> Self {
        ANA.store(pencere, SeqCst);
        let (ver, gelen): (Sender<Olay>, _) = channel();
        let ver = std::sync::Mutex::new(ver);
        let _ = YOLLA.set(Box::new(move |o| {
            if ver.lock().is_ok_and(|v| v.send(o).is_ok()) {
                uyandir();
            }
        }));
        let (hv, ha) = channel();
        let ad = genis(kopya_adi(klasor));
        std::thread::spawn(move || unsafe { tepsi_dongusu(&ad, hv) });
        let tepsi = ha.recv_timeout(Duration::from_secs(5)).unwrap_or(0);
        unsafe {
            let yuvarlak = DWMWCP_ROUND;
            DwmSetWindowAttribute(pencere as HWND, DWMWA_WINDOW_CORNER_PREFERENCE as u32, &yuvarlak as *const _ as _, 4);
            let kenar = windows_sys::Win32::UI::Controls::MARGINS { cxLeftWidth: 0, cxRightWidth: 0, cyTopHeight: 0, cyBottomHeight: 1 };
            DwmExtendFrameIntoClientArea(pencere as HWND, &kenar);
            SetWindowSubclass(pencere as HWND, Some(cerceve), 1, 0);
            SetWindowPos(pencere as HWND, null_mut(), 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
        Self { tepsi, gelen, kayitli: Vec::new() }
    }

    fn sor(&self, w: usize, l: isize) -> bool {
        self.tepsi != 0 && unsafe { SendMessageW(self.tepsi as HWND, KISAYOL, w, l) } != 0
    }
    fn birak(&self, id: i32) {
        self.sor(id as usize, 0);
    }
    fn al(&self, id: i32, s: &str) -> bool {
        let Some((d, t)) = tus_kodu(s) else { return false };
        self.sor(id as usize, ((d as isize) << 16) | t as isize | (1 << 30))
    }
    /// Pencereyi açıp gizleyen kısayol. Alınamazsa eskisi yerinde kalır.
    pub fn goster_kisayolu(&mut self, s: &str) -> bool {
        let eski = self.kayitli.iter().position(|k| k.0 == ID_GOSTER).map(|i| self.kayitli.remove(i).1);
        if eski.is_some() {
            self.birak(ID_GOSTER);
        }
        if s.is_empty() {
            return true;
        }
        let oldu = self.al(ID_GOSTER, s);
        let gecerli = if oldu { Some(s.to_string()) } else { eski.filter(|e| self.al(ID_GOSTER, e)) };
        self.kayitli.extend(gecerli.map(|g| (ID_GOSTER, g)));
        oldu
    }
    /// Kayıt kısayollarını istenen hale getirir; `Olay::Kisayol` içindeki sayı bu listenin sırasıdır.
    /// Başka programın kullandığı için alınamayanların sırası döner.
    pub fn kayit_kisayollari(&mut self, liste: &[String]) -> Vec<usize> {
        let goster = self.kayitli.iter().find(|k| k.0 == ID_GOSTER).map(|k| k.1.clone());
        let istenen: Vec<(i32, String)> = liste
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.is_empty() && !crate::kasa::kisayol::fare_mi(s) && Some(*s) != goster.as_ref())
            .map(|(i, s)| (ID_ILK + i as i32, s.clone()))
            .collect();
        if self.kayitli.iter().filter(|k| k.0 >= ID_ILK).eq(istenen.iter()) {
            return Vec::new();
        }
        for (id, _) in self.kayitli.iter().filter(|k| k.0 >= ID_ILK) {
            self.birak(*id);
        }
        self.kayitli.retain(|k| k.0 < ID_ILK);
        let olmayan = istenen.iter().filter(|(id, s)| !self.al(*id, s)).map(|k| (k.0 - ID_ILK) as usize).collect();
        // Alınamayan da listede durur; her karede yeniden denenmesin
        self.kayitli.extend(istenen);
        olmayan
    }
    pub fn tepsiyi_yenile(&self) {
        unsafe { PostMessageW(self.tepsi as HWND, YENILE, 0, 0) };
    }

    /// Kullanıcı adı ve şifreyi öndeki pencereye yazar. Beklerken Esc iptal eder.
    pub fn otomatik_yaz(&self, kullanici: String, sifre: String, gecikme: Duration, enter: bool) {
        IPTAL.store(false, SeqCst);
        self.sor(ID_ESC as usize, VK_ESCAPE as isize | (1 << 30));
        let tepsi = self.tepsi;
        std::thread::spawn(move || {
            let (kullanici, sifre) = (zeroize::Zeroizing::new(kullanici), zeroize::Zeroizing::new(sifre));
            let s = yazdir(&kullanici, &sifre, gecikme, enter);
            unsafe { SendMessageW(tepsi as HWND, KISAYOL, ID_ESC as usize, 0) };
            yolla(Olay::YazmaBitti(s));
        });
    }

    /// Simge ve kısayollar uygulama kapanırken geri verilir.
    pub fn kapat(&mut self) {
        unsafe { SendMessageW(self.tepsi as HWND, WM_CLOSE, 0, 0) };
        self.tepsi = 0;
    }
}

// ---- Tepsi penceresi (kendi iş parçacığında) ----

unsafe fn tepsi_dongusu(ad: &[u16], hazir: Sender<isize>) {
    unsafe {
        let ben = GetModuleHandleW(null());
        let sinif = genis(SINIF);
        let wc = WNDCLASSW { lpfnWndProc: Some(tepsi_isle), hInstance: ben, lpszClassName: sinif.as_ptr(), ..std::mem::zeroed() };
        RegisterClassW(&wc);
        let h = CreateWindowExW(WS_EX_TOOLWINDOW, sinif.as_ptr(), ad.as_ptr(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), ben, null());
        let _ = TEPSI_YENI.set(RegisterWindowMessageW(genis("TaskbarCreated").as_ptr()));
        WTSRegisterSessionNotification(h, NOTIFY_FOR_THIS_SESSION);
        tepsi_simge(h, NIM_ADD);
        let _ = hazir.send(h as isize);
        let mut msg = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe fn tepsi_simge(h: HWND, is: NOTIFY_ICON_MESSAGE) {
    unsafe {
        let mut n: NOTIFYICONDATAW = std::mem::zeroed();
        n.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        n.hWnd = h;
        n.uID = 1;
        n.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        n.uCallbackMessage = TEPSI;
        // Simge exe'ye 1 numarayla gömülüdür (build.rs)
        n.hIcon = LoadIconW(GetModuleHandleW(null()), 1 as _);
        for (a, b) in n.szTip.iter_mut().zip("Passworder".encode_utf16()) {
            *a = b;
        }
        Shell_NotifyIconW(is, &n);
    }
}

unsafe extern "system" fn tepsi_isle(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            TEPSI => match l as u32 {
                WM_LBUTTONUP | WM_LBUTTONDBLCLK => yolla(Olay::Goster),
                WM_RBUTTONUP => tepsi_menusu(h),
                _ => {}
            },
            GOSTER => yolla(Olay::Goster),
            YENILE => tepsi_simge(h, NIM_MODIFY),
            KISAYOL => {
                UnregisterHotKey(h, w as i32);
                if l == 0 {
                    return 1;
                }
                let d = (l as u32 >> 16) & 0xf;
                return RegisterHotKey(h, w as i32, d | MOD_NOREPEAT, l as u32 & 0xffff) as LRESULT;
            }
            WM_HOTKEY => match w as i32 {
                ID_GOSTER => yolla(Olay::AcKapat),
                ID_ESC => IPTAL.store(true, SeqCst),
                n if n >= ID_ILK => yolla(Olay::Kisayol((n - ID_ILK) as usize)),
                _ => {}
            },
            WM_WTSSESSION_CHANGE if w as u32 == WTS_SESSION_LOCK => yolla(Olay::Kilitle),
            WM_POWERBROADCAST if w as u32 == PBT_APMSUSPEND => yolla(Olay::Kilitle),
            WM_DISPLAYCHANGE => yolla(Olay::EkranDegisti),
            WM_SETTINGCHANGE if w as u32 == SPI_SETWORKAREA => yolla(Olay::EkranDegisti),
            WM_CLOSE => {
                tepsi_simge(h, NIM_DELETE);
                WTSUnRegisterSessionNotification(h);
                DestroyWindow(h);
            }
            WM_DESTROY => PostQuitMessage(0),
            _ if Some(&msg) == TEPSI_YENI.get() => tepsi_simge(h, NIM_ADD),
            _ => return DefWindowProcW(h, msg, w, l),
        }
        0
    }
}

unsafe fn tepsi_menusu(h: HWND) {
    unsafe {
        let menu = CreatePopupMenu();
        AppendMenuW(menu, MF_STRING, 1, genis(m("tray.open")).as_ptr());
        AppendMenuW(menu, MF_STRING, 2, genis(m("tray.hide")).as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, 3, genis(m("tray.quit")).as_ptr());
        let mut q = POINT { x: 0, y: 0 };
        GetCursorPos(&mut q);
        // Menü dışına basınca kapanması için
        SetForegroundWindow(h);
        let s = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, q.x, q.y, 0, h, null());
        PostMessageW(h, WM_NULL, 0, 0);
        DestroyMenu(menu);
        match s {
            1 => yolla(Olay::Goster),
            2 => yolla(Olay::Gizle),
            3 => yolla(Olay::Cik),
            _ => {}
        }
    }
}

// ---- Pencere ----

pub fn gorunur() -> bool {
    unsafe { IsWindowVisible(ana()) != 0 && IsIconic(ana()) == 0 }
}
pub fn onde() -> bool {
    unsafe { GetForegroundWindow() == ana() }
}
pub fn goster() {
    unsafe {
        ShowWindow(ana(), if IsIconic(ana()) != 0 { SW_RESTORE } else { SW_SHOW });
        SetForegroundWindow(ana());
    }
}
pub fn gizle() {
    unsafe { ShowWindow(ana(), SW_HIDE) };
}
/// Pencereyi gizlemeden görünmez yapar; gizli başlatırken ilk kare ekranda parlamasın.
pub fn perdele(pencere: isize, evet: bool) {
    let v = evet as i32;
    unsafe { DwmSetWindowAttribute(pencere as HWND, DWMWA_CLOAK as u32, &v as *const _ as _, 4) };
}
pub fn sol_basili() -> bool {
    basili(if unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0 { VK_RBUTTON } else { VK_LBUTTON })
}
fn basili(t: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(t as i32) < 0 }
}
pub fn win_basili() -> bool {
    basili(VK_LWIN) || basili(VK_RWIN)
}

/// Çalışma alanı ve pencere, gerçek piksel olarak.
fn alanlar() -> Option<(RECT, RECT, f32)> {
    unsafe {
        let mut b: MONITORINFO = std::mem::zeroed();
        b.cbSize = size_of::<MONITORINFO>() as u32;
        let mut p: RECT = std::mem::zeroed();
        let olur = GetMonitorInfoW(MonitorFromWindow(ana(), MONITOR_DEFAULTTONEAREST), &mut b) != 0 && GetWindowRect(ana(), &mut p) != 0;
        let olcek = windows_sys::Win32::UI::HiDpi::GetDpiForWindow(ana()) as f32 / 96.0;
        olur.then_some((b.rcWork, p, if olcek > 0.0 { olcek } else { 1.0 }))
    }
}
const PAY: f32 = 16.0;

/// Bir eksendeki yer: 0 baş, 1 orta, 2 son.
fn eksen(n: u8, bas: i32, son: i32, boy: i32, pay: i32) -> i32 {
    match n {
        0 => bas + pay,
        1 => bas + (son - bas - boy) / 2,
        _ => son - boy - pay,
    }
}
/// Küçük pencereyi seçilen köşeye (`None`: elle bırakıldığı orana) koyar.
pub fn yasla(kose: Option<u8>, yer: (f32, f32)) {
    let Some((c, p, o)) = alanlar() else { return };
    let (w, h, pay) = (p.right - p.left, p.bottom - p.top, (PAY * o) as i32);
    let (x, y) = match kose {
        Some(k) => (eksen(k % 3, c.left, c.right, w, pay), eksen(k / 3, c.top, c.bottom, h, pay)),
        None => {
            let ara = |bas: i32, son: i32, boy: i32, t: f32| bas + ((son - bas - boy).max(0) as f32 * t).round() as i32;
            (ara(c.left, c.right, w, yer.0), ara(c.top, c.bottom, h, yer.1))
        }
    };
    unsafe { SetWindowPos(ana(), null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
}
/// Pencerenin bırakıldığı yer: köşelerden birine yakınsa o, değilse çalışma alanındaki oran.
pub fn nerede() -> Option<(Option<u8>, (f32, f32))> {
    let (c, p, o) = alanlar()?;
    let (w, h, pay) = (p.right - p.left, p.bottom - p.top, (PAY * o) as i32);
    let kose = (0..9u8).find(|k| {
        let (x, y) = (eksen(k % 3, c.left, c.right, w, pay), eksen(k / 3, c.top, c.bottom, h, pay));
        (x - p.left).abs() <= pay && (y - p.top).abs() <= pay
    });
    let oran = |a: i32, bas: i32, son: i32, boy: i32| ((a - bas) as f32 / (son - bas - boy).max(1) as f32).clamp(0.0, 1.0);
    Some((kose, (oran(p.left, c.left, c.right, w), oran(p.top, c.top, c.bottom, h))))
}

// ---- Kısayol tuşları ----

/// "Control+Alt+K" → değiştiriciler ve tuş kodu.
fn tus_kodu(s: &str) -> Option<(u32, u16)> {
    let (mut d, mut t) = (0, None);
    for p in s.split('+') {
        match p {
            "Command" => d |= MOD_WIN,
            "Control" => d |= MOD_CONTROL,
            "Alt" => d |= MOD_ALT,
            "Shift" => d |= MOD_SHIFT,
            _ => {
                t = Some(match p {
                    "Insert" => VK_INSERT,
                    "Home" => VK_HOME,
                    "End" => VK_END,
                    "PageUp" => VK_PRIOR,
                    "PageDown" => VK_NEXT,
                    "Up" => VK_UP,
                    "Down" => VK_DOWN,
                    "Left" => VK_LEFT,
                    "Right" => VK_RIGHT,
                    "Capslock" => VK_CAPITAL,
                    "Numlock" => VK_NUMLOCK,
                    "Scrolllock" => VK_SCROLL,
                    "PrintScreen" => VK_SNAPSHOT,
                    // Tuşun klavyedeki yeri dile göre değişir; yerinden (tarama kodu) çözülür
                    "Backquote" => yerden(0x29),
                    "Minus" => yerden(0x0c),
                    "Equal" => yerden(0x0d),
                    "BracketLeft" => yerden(0x1a),
                    "BracketRight" => yerden(0x1b),
                    "Backslash" => yerden(0x2b),
                    "Semicolon" => yerden(0x27),
                    "Quote" => yerden(0x28),
                    "Comma" => yerden(0x33),
                    "Period" => yerden(0x34),
                    "Slash" => yerden(0x35),
                    _ if p.len() == 1 => p.as_bytes()[0] as u16,
                    _ => VK_F1 + p.strip_prefix('F')?.parse::<u16>().ok().filter(|n| (1..=24).contains(n))? - 1,
                });
            }
        }
    }
    t.filter(|t| *t != 0).map(|t| (d, t))
}
fn yerden(tarama: u32) -> u16 {
    unsafe { MapVirtualKeyW(tarama, MAPVK_VSC_TO_VK) as u16 }
}

// ---- Otomatik yazma ----

fn yazdir(kullanici: &str, sifre: &str, gecikme: Duration, enter: bool) -> Result<(), &'static str> {
    let iptal = || IPTAL.load(SeqCst);
    let bekle = |sure: Duration, bitti: &dyn Fn() -> bool| {
        let son = Instant::now() + sure;
        while Instant::now() < son && !iptal() {
            if bitti() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(15));
        }
        bitti()
    };
    bekle(gecikme, &|| false);
    // Kısayolun tuşları basılıyken yazılanlar komuta dönüşür
    const DEGISTIREN: [u16; 5] = [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN];
    let birakildi = bekle(Duration::from_secs(3), &|| !DEGISTIREN.into_iter().any(basili));
    if iptal() {
        return Err("errors.autotypeCancelled");
    }
    let hedef = unsafe { GetForegroundWindow() };
    if hedef.is_null() || hedef == ana() {
        return Err("errors.autotypeUnavailable");
    }
    let adim = |g: &[INPUT]| {
        if iptal() || unsafe { GetForegroundWindow() } != hedef {
            return Err("errors.autotypeCancelled");
        }
        // Yönetici olarak çalışan pencereye yazmayı Windows engeller
        if unsafe { SendInput(g.len() as u32, g.as_ptr(), size_of::<INPUT>() as i32) } as usize != g.len() {
            return Err("errors.autotypeBlocked");
        }
        std::thread::sleep(Duration::from_millis(4));
        Ok(())
    };
    // Hâlâ basılı kalan tuş bırakılmış sayılır
    if !birakildi {
        DEGISTIREN.into_iter().filter(|t| basili(*t)).try_for_each(|t| adim(&[girdi(t, 0, KEYEVENTF_KEYUP)]))?;
    }
    let yaz = |s: &str| s.encode_utf16().try_for_each(|b| adim(&[girdi(0, b, KEYEVENTF_UNICODE), girdi(0, b, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)]));
    let tus = |t: u16| {
        adim(&[girdi(t, 0, 0), girdi(t, 0, KEYEVENTF_KEYUP)])?;
        std::thread::sleep(Duration::from_millis(60));
        Ok(())
    };
    if !kullanici.is_empty() {
        yaz(kullanici)?;
        tus(VK_TAB)?;
    }
    yaz(sifre)?;
    if enter { tus(VK_RETURN) } else { Ok(()) }
}
fn girdi(vk: u16, tarama: u16, bayrak: u32) -> INPUT {
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: tarama, dwFlags: bayrak, time: 0, dwExtraInfo: 0 } } }
}

// ---- Pano ----

struct Pano;
impl Pano {
    fn ac() -> Option<Self> {
        // Pano o an başka programda açıksa kısa süre beklenir
        (0..10).find_map(|i| {
            if i > 0 {
                std::thread::sleep(Duration::from_millis(15));
            }
            (unsafe { OpenClipboard(ana()) } != 0).then_some(Pano)
        })
    }
    fn koy(&self, bicim: u32, v: &[u8]) -> bool {
        unsafe {
            let g = GlobalAlloc(GMEM_MOVEABLE, v.len().max(1));
            let p = GlobalLock(g) as *mut u8;
            if p.is_null() {
                return false;
            }
            std::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len());
            GlobalUnlock(g);
            !SetClipboardData(bicim, g).is_null()
        }
    }
    fn al(&self, bicim: u32) -> Option<Vec<u8>> {
        unsafe {
            let g = GetClipboardData(bicim);
            if g.is_null() {
                return None;
            }
            let (p, n) = (GlobalLock(g) as *const u8, GlobalSize(g));
            if p.is_null() || n > 80 << 20 {
                return None;
            }
            let v = std::slice::from_raw_parts(p, n).to_vec();
            GlobalUnlock(g);
            Some(v)
        }
    }
}
impl Drop for Pano {
    fn drop(&mut self) {
        unsafe { CloseClipboard() };
    }
}
const METIN: u32 = 13;
const DIB: u32 = 8;

/// Metni panoya koyar; pano geçmişine ve bulut panosuna girmesin diye işaretler.
pub fn pano_yaz(s: &str) -> bool {
    let Some(p) = Pano::ac() else { return false };
    unsafe { EmptyClipboard() };
    let b = zeroize::Zeroizing::new(s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<u8>>());
    let oldu = p.koy(METIN, &b);
    for (ad, v) in [("ExcludeClipboardContentFromMonitorProcessing", 1u32), ("CanIncludeInClipboardHistory", 0), ("CanUploadToCloudClipboard", 0)] {
        p.koy(unsafe { RegisterClipboardFormatW(genis(ad).as_ptr()) }, &v.to_le_bytes());
    }
    oldu
}
pub fn pano_oku() -> Option<zeroize::Zeroizing<String>> {
    let b = zeroize::Zeroizing::new(Pano::ac()?.al(METIN)?);
    let u = zeroize::Zeroizing::new(b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect::<Vec<u16>>());
    Some(String::from_utf16_lossy(&u).into())
}
/// Pano hâlâ bizim koyduğumuz metni taşıyorsa boşaltır.
pub fn pano_sil(bizim: &str) {
    if pano_oku().is_some_and(|s| *s == bizim) {
        if let Some(_p) = Pano::ac() {
            unsafe { EmptyClipboard() };
        }
    }
}
pub fn pano_resim() -> Option<image::DynamicImage> {
    let p = Pano::ac()?;
    if let Some(r) = p.al(unsafe { RegisterClipboardFormatW(genis("PNG").as_ptr()) }) {
        if let Ok(r) = image::load_from_memory(&r) {
            return Some(r);
        }
    }
    let d = image::codecs::bmp::BmpDecoder::new_without_file_header(std::io::Cursor::new(p.al(DIB)?)).ok()?;
    image::DynamicImage::from_decoder(d).ok()
}

// ---- Dosya, bağlantı, açılışta başlama ----

fn kabukta_ac(hedef: &OsStr) -> bool {
    unsafe { ShellExecuteW(null_mut(), genis("open").as_ptr(), genis(hedef).as_ptr(), null(), null(), SW_SHOWNORMAL) as usize > 32 }
}
/// Yalnız http/https; kullanıcı bilgisi, boşluk ya da açılı ayraç taşıyan adres açılmaz.
pub fn guvenli_url(s: &str) -> Option<String> {
    let s = s.trim();
    // "javascript:…" gibi başka düzenler adres sayılmaz; "sunucu:8080" olur
    let duzen = s.split_once(':').is_some_and(|(_, g)| !g.starts_with("//") && !g.starts_with(|c: char| c.is_ascii_digit()));
    if duzen {
        return None;
    }
    let tam = if s.contains("://") { s.to_string() } else { format!("https://{s}") };
    let k = tam.to_ascii_lowercase();
    let geri = k.strip_prefix("https://").or_else(|| k.strip_prefix("http://"))?;
    let alan = geri.split(['/', '?', '#', '\\']).next()?;
    let olur = !alan.is_empty() && !alan.contains('@') && !tam.chars().any(|c| c.is_whitespace() || c.is_control() || "<>\"\\".contains(c));
    olur.then_some(tam)
}
pub fn url_ac(s: &str) -> bool {
    guvenli_url(s).is_some_and(|u| kabukta_ac(u.as_ref()))
}
/// Dosyayı klasöründe seçili gösterir; dosya yoksa klasörünü açar.
pub fn dosya_goster(d: &Path) -> bool {
    if d.is_file() {
        let secim = format!("/select,\"{}\"", d.display());
        return std::process::Command::new("explorer.exe").raw_arg(secim).spawn().is_ok();
    }
    d.parent().is_some_and(|k| k.is_dir() && kabukta_ac(k.as_os_str()))
}

/// Dosya penceresini ayrı iş parçacığında açar; sonuç `Olay::Dosya` ile gelir.
pub fn dosya_sec(ne: Secim) {
    std::thread::spawn(move || yolla(Olay::Dosya(ne, dosya_penceresi(ne))));
}
fn dosya_penceresi(ne: Secim) -> Option<PathBuf> {
    let suz = match ne {
        Secim::Logo => "PNG, JPG, WebP\0*.png;*.jpg;*.jpeg;*.webp\0\0",
        Secim::Qr => "PNG, JPG, WebP, BMP\0*.png;*.jpg;*.jpeg;*.webp;*.bmp\0\0",
        Secim::DisaAktar => "JSON\0*.json\0\0",
        Secim::IceAktar => "Passworder\0*.json\0\0",
        Secim::Disaridan => "CSV, JSON\0*.csv;*.json\0\0",
    };
    let suz: Vec<u16> = suz.encode_utf16().collect();
    let kaydet = ne == Secim::DisaAktar;
    let ad = if kaydet { format!("passworder-export-{}.json", chrono::Local::now().format("%Y-%m-%d")) } else { String::new() };
    let mut yol: Vec<u16> = ad.encode_utf16().collect();
    yol.resize(4096, 0);
    let belgeler = genis(PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join("Documents"));
    unsafe {
        let mut o: OPENFILENAMEW = std::mem::zeroed();
        o.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        o.hwndOwner = ana();
        o.lpstrFilter = suz.as_ptr();
        o.lpstrFile = yol.as_mut_ptr();
        o.nMaxFile = yol.len() as u32;
        o.Flags = OFN_EXPLORER | OFN_NOCHANGEDIR | OFN_HIDEREADONLY | if kaydet { OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST } else { OFN_FILEMUSTEXIST | OFN_DONTADDTORECENT };
        let uzanti = genis("json");
        if kaydet {
            o.lpstrInitialDir = belgeler.as_ptr();
            o.lpstrDefExt = uzanti.as_ptr();
        }
        if (if kaydet { GetSaveFileNameW(&mut o) } else { GetOpenFileNameW(&mut o) }) == 0 {
            return None;
        }
    }
    let n = yol.iter().position(|c| *c == 0)?;
    Some(PathBuf::from(<std::ffi::OsString as std::os::windows::ffi::OsStringExt>::from_wide(&yol[..n])))
}

/// Oturum açılınca gizli başlatma kaydı.
pub fn acilista(evet: bool) -> bool {
    let (yer, ad) = (genis("Software\\Microsoft\\Windows\\CurrentVersion\\Run"), genis("Passworder Rust"));
    unsafe {
        if !evet {
            return matches!(RegDeleteKeyValueW(HKEY_CURRENT_USER, yer.as_ptr(), ad.as_ptr()), ERROR_SUCCESS | ERROR_FILE_NOT_FOUND);
        }
        let Ok(exe) = std::env::current_exe() else { return false };
        let v = genis(format!("\"{}\" --hidden", exe.display()));
        RegSetKeyValueW(HKEY_CURRENT_USER, yer.as_ptr(), ad.as_ptr(), REG_SZ, v.as_ptr() as *const c_void, v.len() as u32 * 2) == ERROR_SUCCESS
    }
}

// ---- Güncelleme ----

pub const SURUM_SAYFASI: &str = "https://github.com/remolg/passworder/releases/latest";

/// Yeni sürüm varsa `Olay::YeniSurum` gönderir. Dışarıya sürüm sorusundan başka veri gitmez.
pub fn surum_sor() {
    std::thread::spawn(|| {
        let Some(b) = indir("api.github.com", "/repos/remolg/passworder/releases/latest") else { return };
        let v: serde_json::Value = serde_json::from_slice(&b).unwrap_or_default();
        if let Some(s) = v["tag_name"].as_str().map(|s| s.trim_start_matches('v')).filter(|s| surum(s) > surum(env!("CARGO_PKG_VERSION"))) {
            yolla(Olay::YeniSurum(s.chars().take(20).collect()));
        }
    });
}
fn surum(s: &str) -> Option<[u32; 3]> {
    let mut p = s.split(['-', '+']).next()?.split('.').map(|x| x.parse().ok());
    Some([p.next()??, p.next()??, p.next()??])
}
fn indir(sunucu: &str, yol: &str) -> Option<Vec<u8>> {
    use windows_sys::Win32::Networking::WinHttp::*;
    struct T(*mut c_void);
    impl Drop for T {
        fn drop(&mut self) {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
    let t = |p: *mut c_void| (!p.is_null()).then_some(T(p));
    unsafe {
        let o = t(WinHttpOpen(genis("Passworder").as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0))?;
        WinHttpSetTimeouts(o.0, 8000, 8000, 8000, 8000);
        let b = t(WinHttpConnect(o.0, genis(sunucu).as_ptr(), 443, 0))?;
        let i = t(WinHttpOpenRequest(b.0, genis("GET").as_ptr(), genis(yol).as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE))?;
        if WinHttpSendRequest(i.0, null(), 0, null(), 0, 0, 0) == 0 || WinHttpReceiveResponse(i.0, null_mut()) == 0 {
            return None;
        }
        let (mut cikti, mut parca) = (Vec::new(), [0u8; 8192]);
        loop {
            let mut n = 0;
            if WinHttpReadData(i.0, parca.as_mut_ptr() as _, parca.len() as u32, &mut n) == 0 || cikti.len() > 1 << 20 {
                return None;
            }
            if n == 0 {
                return Some(cikti);
            }
            cikti.extend_from_slice(&parca[..n as usize]);
        }
    }
}

/// Doğrulayıcı kurulum karesini okur; kodun içindeki gizli anahtarı döndürür.
pub fn kare_kod(r: image::DynamicImage) -> Result<String, &'static str> {
    if r.width() as u64 * r.height() as u64 > 12_000_000 {
        return Err("errors.totpQrTooLarge");
    }
    let g = r.to_luma8();
    let mut ters = g.clone();
    image::imageops::invert(&mut ters);
    let metin = [g, ters]
        .into_iter()
        .find_map(|g| {
            let (w, h) = (g.width() as usize, g.height() as usize);
            let mut k = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| g.get_pixel(x as u32, y as u32)[0]);
            k.detect_grids().into_iter().find_map(|q| q.decode().ok()).map(|x| x.1)
        })
        .ok_or("errors.totpQrNotFound")?;
    let k = metin.trim().to_lowercase();
    if metin.trim().is_empty() {
        return Err("errors.totpQrNotFound");
    }
    if metin.len() > 4096 || ["http:", "https:", "javascript:", "data:", "file:"].iter().any(|b| k.starts_with(b)) {
        return Err("errors.totpQrInvalid");
    }
    // Toplu aktarma karesi için ileti ayrıdır
    crate::kasa::totp::anahtar(&metin).map_err(|e| if e == "errors.totpQrUnsupported" { e } else { "errors.totpQrInvalid" })
}
pub fn kare_kod_dosya(yol: &Path) -> Result<String, &'static str> {
    if std::fs::metadata(yol).is_ok_and(|m| m.len() > 8 << 20) {
        return Err("errors.totpQrTooLarge");
    }
    // Boyut, resim açılmadan önce başlıktan okunur
    let b = image::ImageReader::open(yol).ok().and_then(|r| r.with_guessed_format().ok()).and_then(|r| r.into_dimensions().ok()).ok_or("errors.totpQrNotFound")?;
    if b.0 as u64 * b.1 as u64 > 12_000_000 {
        return Err("errors.totpQrTooLarge");
    }
    let r = std::fs::read(yol).ok().and_then(|b| image::load_from_memory(&b).ok()).ok_or("errors.totpQrNotFound")?;
    kare_kod(r)
}

#[cfg(test)]
mod testler {
    use super::*;

    /// İnternet ister: `sh yap.sh test surum_sorusu -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn surum_sorusu() {
        let b = indir("api.github.com", "/repos/remolg/passworder/releases/latest").expect("yanıt yok");
        let v: serde_json::Value = serde_json::from_slice(&b).expect("JSON değil");
        println!("son sürüm: {} · bu sürüm: {}", v["tag_name"], env!("CARGO_PKG_VERSION"));
        assert!(surum(v["tag_name"].as_str().expect("sürüm yok").trim_start_matches('v')).is_some());
        assert!(indir("olmayan-sunucu.invalid", "/").is_none());
    }
    #[test]
    fn yalniz_guvenli_adres_acilir() {
        for (s, olur) in [
            ("github.com", true),
            ("192.168.1.1:8080/panel", true),
            ("https://ornek.com/a?b=c", true),
            ("http://ornek.com", true),
            ("javascript:alert(1)", false),
            ("file:///c:/x", false),
            ("https://a@b.com", false),
            ("https://a b.com", false),
            ("", false),
        ] {
            assert_eq!(guvenli_url(s).is_some(), olur, "{s}");
        }
    }
    #[test]
    fn kisayol_kodlari() {
        assert_eq!(tus_kodu("Control+Alt+K"), Some((MOD_CONTROL | MOD_ALT, b'K' as u16)));
        assert_eq!(tus_kodu("F9"), Some((0, VK_F9)));
        assert_eq!(tus_kodu("Shift+7"), Some((MOD_SHIFT, b'7' as u16)));
        assert_eq!(tus_kodu("MouseBack"), None);
    }
    #[test]
    fn surum_siralamasi() {
        assert!(surum("0.10.0") > surum("0.3.0"));
        assert!(surum("1.0.0-beta") > surum("0.9.9"));
        assert_eq!(surum("bozuk"), None);
    }

    #[test]
    fn kare_kod_okunur() {
        let ciz = |metin: &str, ters: bool| {
            let k = qrcode::QrCode::new(metin).unwrap();
            let (w, r) = (k.width() as u32, k.to_colors());
            image::DynamicImage::ImageLuma8(image::GrayImage::from_fn((w + 8) * 5, (w + 8) * 5, |x, y| {
                let (x, y) = ((x / 5).wrapping_sub(4), (y / 5).wrapping_sub(4));
                let koyu = x < w && y < w && r[(y * w + x) as usize] == qrcode::Color::Dark;
                image::Luma([if koyu != ters { 0 } else { 255 }])
            }))
        };
        let bag = "otpauth://totp/Deneme:a@ornek.com?secret=JBSWY3DPEHPK3PXP&issuer=Deneme";
        for ters in [false, true] {
            assert!(kare_kod(ciz(bag, ters)).unwrap().contains("JBSWY3DPEHPK3PXP"));
        }
        assert_eq!(kare_kod(ciz("https://ornek.com", false)), Err("errors.totpQrInvalid"));
        assert_eq!(kare_kod(ciz("otpauth-migration://offline?data=abc", false)), Err("errors.totpQrUnsupported"));
        assert_eq!(kare_kod(image::DynamicImage::new_luma8(80, 80)), Err("errors.totpQrNotFound"));
    }
}
