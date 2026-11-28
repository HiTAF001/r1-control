# R1 Control

**Attack Shark R1** kablosuz fare için açık kaynak, modern yapılandırma aracı. Windows ve Linux'ta çalışan tek bir Rust programı; sürücü, kurulum ya da arka plan servisi gerektirmez.

> 🇬🇧 English: [README.md](README.md)

<p align="center">
  <img src="docs/screenshots/performance.png" width="32%" alt="DPI stages and polling rate">
  <img src="docs/screenshots/buttons.png" width="32%" alt="Button remapping">
  <img src="docs/screenshots/power.png" width="32%" alt="Battery, sleep and debounce">
</p>

**[⬇ Windows / Linux için indir](https://github.com/HiTAF001/r1-control/releases/latest)** · ~85 MB RAM · 4 MB, tek dosya · 17 dil

## Özellikler

| | |
|---|---|
| 🎯 **DPI** | 1–8 kademe, 50–18000 DPI; değer kutuya yazılır (sürükleme yok), ±50 düğmeleri, aktif kademe seçimi |
| ⏱ **Polling rate** | 125 / 250 / 500 / 1000 Hz |
| 🧭 **Sensör** | Ripple control, angle snap |
| 🖱 **Tuşlar** | 6 tuşa işlev atama, numaralı fare fotoğrafı, siyah / kırmızı / beyaz renk seçimi (sol tık kırmızı uyarıyla kilitli) |
| 🔋 **Pil** | Yüzde olarak, canlı; şarj olurken ⚡ işareti |
| 🔌 **Bağlantı modu** | Farenin 2.4 GHz alıcıda mı, USB kabloda mı, Bluetooth'ta mı olduğunu gösterir; kablo takılıp çıkarılınca kendiliğinden geçer |
| 💤 **Güç** | Uyku süresi (2 dk – 127,5 dk), "uyku modunu kapat", tuş tepki süresi (debounce) |
| 🛡 **Güvenli yazma** | Her yazma bayt bayt doğrulanmış formatta gönderilir, fareden onay (ACK) beklenir, gelmezse tekrar denenir. Fare geçersiz değerleri kendisi reddeder. |
| 🌍 **17 dil** | Sistem diline göre kendini ayarlar: English, Türkçe, Deutsch, Français, Español, Português, Italiano, Polski, Suomi, Русский, Українська, Tiếng Việt, Bahasa Indonesia, 日本語, 한국어, 简体中文, العربية. Hakkında sayfasından elle de seçilebilir. |
| 🐧 **Linux** | X11 ve Wayland |
| 💾 **Yedek** | `r1ctl backup` / `r1ctl restore` ile ayarlarını dosyaya al, geri yükle |

Değişiklikler anında fareye yazılır ve farenin kendi hafızasında saklanır; programı kapatsanız da ayarlar kalır.

## Kurulum

### Windows
[Releases](../../releases) sayfasından **`R1Control-Setup.exe`** dosyasını indirip çalıştırın ve **Kur**'a basın.

- Yönetici izni gerekmez; uygulama `%LOCALAPPDATA%\Programs\R1 Control` klasörüne kurulur.
- Başlat menüsüne (isteğe bağlı masaüstüne) kısayol eklenir.
- Windows'un *Ayarlar → Uygulamalar* listesinden kaldırılabilir.
- Kurulum istemeyenler için tek dosyalık `r1ctl-windows-x64-portable.exe` de var.

> İmzasız bir program olduğu için Windows SmartScreen "bilinmeyen yayımcı" uyarısı verebilir: *Ek bilgi → Yine de çalıştır*.
>
> Orijinal Attack Shark yazılımı açıkken ikisini aynı anda kullanmayın.

### Linux
```bash
tar xzf r1ctl-linux-x64.tar.gz && cd r1ctl-linux-x64
sudo cp 70-attack-shark-r1.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger   # sonra alıcıyı çıkarıp takın
./r1ctl
```
udev kuralı, normal kullanıcının alıcıya (`/dev/hidraw*`) erişebilmesi içindir.

### Kaynaktan derleme
```bash
cargo build --release                    # uygulama (Linux için önce: libxkbcommon-dev libxcb-*-dev libgl1-mesa-dev)
cargo build --release -p r1ctl-setup     # Windows kurulum dosyası (uygulamayı içine gömer)
```

## Logo ve fare fotoğrafı

Attack Shark logosu ve R1 fotoğrafı üreticiye aittir, bu depoda **bulunmaz**. Uygulama bunları çalışırken şu sırayla arar:

1. `R1CTL_ASSETS` ortam değişkenindeki klasör
2. programın yanındaki `assets/` klasörü
3. kullanıcı klasörü (`%APPDATA%\r1ctl\assets`, `~/.local/share/r1ctl/assets`)
4. kurulu resmi **Attack Shark Software** (`C:\Program Files (x86)\Attack Shark Software`)

Resmi yazılım Windows'ta kuruluysa hiçbir şey yapmanız gerekmez. Linux'ta veya başka bir bilgisayarda, resmi yazılımın klasörünü bir kez gösterin:

```
r1ctl import-assets "/yol/Attack Shark Software"
```

Görseller bulunamazsa arayüz çizilmiş simgelerle çalışmaya devam eder. Logo, uygulamanın renklerine uyması için maviye çevrilerek gösterilir. Fotoğraf beyaz R1'dir; siyah ve kırmızı sürümler uygulama içinde renklendirilerek üretilir.

## Komut satırı

```
r1ctl                  arayüz
r1ctl info             mevcut ayarları yazdır
r1ctl backup  [dosya]  ayarları yedekle
r1ctl restore [dosya]  yedeği geri yükle (yazdıktan sonra geri okuyup doğrular)
r1ctl monitor [sn]     alıcıdan gelen durum paketlerini izle
r1ctl selftest         geri alınabilir yazma testleri (her değişikliği geri alır)
r1ctl import-assets <klasör>  logo ve fare fotoğrafını resmi yazılımdan kopyala
```

## Nasıl yapıldı

Üreticinin yazılımı ile fare arasındaki trafik, araya konan bir `hid.dll` ile kaydedildi (`tools/hid_proxy`). Her ayar tek tek değiştirilip paketler eşleştirildi (`tools/capture`). Çıkan protokol [docs/PROTOKOL.md](docs/PROTOKOL.md) dosyasında. `src/protocol.rs` testleri, yakalanan 33 paketin tamamını bayt bayt aynen üretiyor.

## Bilinen sınırlar

- **Pil yüzdesi:** Fare pili 0–10 arası bir seviye olarak bildiriyor, uygulama bunu %10'luk adımlarla gösteriyor.
- **Uyku:** Firmware uykunun tamamen kapatılmasına izin vermiyor (0 değerini reddediyor). "Uyku modunu kapat" seçeneği süreyi izin verilen en yüksek değere (127,5 dk) çeker.
- **Derin uyku:** Değeri okunuyor ama kodlaması tam çözülemediği için yazılmıyor; mevcut ayar korunuyor.
- **Diğer Attack Shark fareleri:** Üretici 18 fare için aynı programı dağıtıyor (R1, X8, X11, X11SE, X1, X3 MAX, V3, V3 PRO, V6, G3, G3 PRO ve diğerleri) ve hepsi aynı alıcıyı kullanıyor. R1 Control bu 18 modeli durum paketlerindeki model kodundan tanır, pil, şarj ve bağlantı modunu gösterir. R1 dışındaki bir modele, o model doğrulanana kadar hiçbir şey göndermez. Elinizde böyle bir fare varsa lütfen bir issue açın. Ayrıntılar [docs/PROTOKOL.md](docs/PROTOKOL.md) dosyasında.
- **Makro:** henüz desteklenmiyor.
- **Bluetooth:** Fare Bluetooth üzerinden ayar kabul etmiyor. Uygulama Bluetooth modunu algılar ve 2.4 GHz'e geçmenizi ya da kabloyu takmanızı ister.
- **USB kablo:** Tüm ayarlar kablo üzerinden de çalışır (`1D57:FA61`).
- Yalnızca R1, 2.4 GHz alıcısı (`1D57:FA60`) ve kablo ile test edildi.
- **Arapça:** Harfler doğru birleşiyor ve sağdan sola okunuyor, ama sayfa düzeni soldan sağa kalıyor (egui tam RTL desteklemiyor).
- **Çince / Japonca / Korece:** Sistemdeki yazı tipi kullanılıyor (Windows'ta hazır; Linux'ta `fonts-noto-cjk` gerekir). Yazı tipi yoksa o dil listede pasif görünür.

*Bu proje Attack Shark ile bağlantılı değildir ve onların onayını taşımaz. Tüm markalar sahiplerine aittir.*

## Lisans

MIT
