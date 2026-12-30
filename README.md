# Passworder

Passworder, gizlilik ve yerel veri güvenliği odağında geliştirilmiş bir masaüstü şifre yöneticisidir. Uygulama kullanıcı hesabı, bulut senkronizasyonu veya harici servis gerektirmeden çalışır; internete yalnızca yeni sürüm olup olmadığını sormak için bağlanır. Kasa verileri yalnızca kullanıcının kendi cihazında, şifrelenmiş biçimde saklanır.

![Passworder kasa ekranı](varlik/readme/3.png)

## Kullanım

0.3.0 ile uygulama baştan Rust ile yazıldı. Bu sürüm yalnız Windows içindir ve GitHub Releases bölümünden indirilir. Electron ile yazılmış eski sürümler (0.1.9 ve öncesi) aynı bölümdedir.

- `Passworder-0.3.0-win-x64.exe` dosyasını indirip açın; kurulum gerekmez.
- Dosya imzalı değildir. Windows "bilinmeyen yayımcı" uyarısı gösterirse **Ek bilgi** ve **Yine de çalıştır** seçilir.
- 0.1.8 ve 0.1.9 kullananlar bu dosyayı elle indirir; eski sürümün güncelleme düğmesi 0.3.0'ı kurmaz.
- Uygulama tamamen yerel çalışır; hesap oluşturmak gerekmez.
- Eski sürümün kasası, ilk açılıştaki **Eski Passworder kasamı getir** düğmesiyle kopyalanır; eski kasa yerinde kalır.
- "Not ve anahtar" kaydı bulunan bir kasa eski sürümde kaydedilirse bu kayıtların anahtarları silinir. Yeni kasayı eski sürümde açmayın.
- Ana şifre unutulursa kasa içeriği geri alınamaz. Bu bilgi güvenlik nedeniyle hiçbir yerde saklanmaz.

## Özellikler

### Yerel ve Şifreli Kasa

- Kasa verileri cihazda şifrelenmiş JSON dosyası olarak tutulur.
- Anahtar türetme işlemi `scrypt` ile yapılır.
- Kasa içeriği `AES-256-GCM` ile korunur.
- Yanlış ana şifre denemelerinde bekleme süresi artar.
- Sunucu, telemetri, bulut yedekleme veya uzaktan erişim mekanizması bulunmaz.

### Kayıt Yönetimi

- Servis adı, kullanıcı adı, şifre, URL, not ve etiket alanlarıyla kayıt oluşturma.
- Şifre istemeyen "Not ve anahtar" kaydı: uzun notlar ve API anahtarları için.
- Klasörler ile kayıtları gruplama, favorileri üstte tutma.
- Kayıt ve klasör sıralamasını sürükle-bırak yöntemiyle düzenleme.
- Servis ve klasör logoları için yerleşik logo seçici.
- Hızlı arama, etiket filtreleme ve yalnız şifreleri ya da yalnız notları gösterme.
- 30 gün saklayan çöp kutusu ve şifre geçmişi.
- Küçük pencere ya da büyütülebilen masaüstü modu.

### Güvenlik Araçları

- Ayarlanabilir uzunluk ve karakter seçenekleriyle şifre üretici.
- İki adımlı doğrulama (TOTP) kodları; anahtar QR kodundan okunabilir.
- Zayıf ve tekrar eden şifreleri gösteren şifre sağlığı ekranı.
- Genel kısayollarla kopyalama ve otomatik yazma.
- Belirlenen süre sonunda, bilgisayar kilitlenince ve uykuya geçince otomatik kasa kilitleme.
- Kopyalanan kullanıcı adı veya şifreyi belirli süre sonra panodan temizleme.
- Şifreli dışa ve içe aktarma; Chrome, Bitwarden ve KeePass dosyalarından aktarma.

![Passworder detay ekranı](varlik/readme/1.png)

## Teknik Yapı

| Alan | Kullanılan Teknoloji |
| :--- | :--- |
| Dil | Rust |
| Arayüz | egui / eframe |
| Kripto | RustCrypto (`aes-gcm`, `scrypt`) |
| Windows işleri | windows-sys |
| Depolama | Yerel şifrelenmiş JSON kasa |

## Geliştirme

Windows'ta [rustup](https://rustup.rs) ile Rust, `winget install MartinStorsjo.LLVM-MinGW.UCRT` ile derleyici araçları ve Git Bash gerekir. `yap.sh` araçların yolunu bulup `cargo` komutunu çalıştırır.

```bash
sh yap.sh run
sh yap.sh test
sh yap.sh build --release
```

Üretim derlemesi `target/release/passworder.exe` dosyasına yazılır. Denemelerde `PASSWORDER_VERI` ortam değişkeniyle ayrı bir veri klasörü verilebilir; gerçek kasaya dokunulmaz.

Electron sürümünün kaynağı git geçmişinde durur.

## Güvenlik Notları

- Ana şifre uygulama tarafından saklanmaz.
- Kasa dosyasının yedeğini almak kullanıcının sorumluluğundadır.
- Bulut senkronizasyonu kullanılacaksa şifrelenmiş kasa dosyasının hangi ortamda tutulacağı kullanıcı tarafından dikkatle seçilmelidir.
- Güncellemeler yayınlanabilir; en güncel kurulum dosyaları için GitHub Releases bölümü takip edilmelidir.

![Passworder ek ekran](varlik/readme/2.png)

## İletişim

| Platform | Bilgi |
| :--- | :--- |
| Discord | remolgcum |
| E-posta | sadikahmet252525@gmail.com |
| Geliştirici | remolg |

---

Passworder, şifrelerini yerel ve şifreli bir kasada saklamak isteyen kullanıcılar için hazırlanmış modern bir masaüstü uygulamasıdır.
