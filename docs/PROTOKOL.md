# Attack Shark R1 – 2.4G alıcı protokolü

Kaynaklar:
- 2026-11-28 tarihli yakalama: orijinal yazılım v1.1 (AttackShark.exe 1.0.0.2), 29 işaretli adım. Ham log yayımlanmıyor, ilgili paketler `tests/fixtures/` içinde.
- Aynı gün `r1ctl` ile yapılan canlı testler (✅🔬 ile işaretli).

İşaretler: ✅ yakalamayla doğrulandı · 🔬 canlı testle doğrulandı · ⚠ tahmin.
`idx` = feature report tamponundaki bayt sırası (`idx0` = report ID).

## Cihaz

| | |
|---|---|
| USB | VID `1D57`, PID `FA60` ("2.4G Wireless Device", rev 1114). Uygulama `FA65`'i de tanıyor. |
| Ayar kanalı | Arayüz **MI_02**, collection 04 (usage page `0x000B`). 64 baytlık Feature report'lar (ID dahil). |
| Durum kanalı | MI_02, collection 03 (usage page `0x000A`), 5 baytlık Input report, ID `03`. |
| Linux | İkisi de aynı `hidraw` düğümünde (arayüz 2). |
| Kablo 🔬 | Fare kabloyla takılınca kendisi `1D57:FA61` olarak görünüyor (seri `R1MOUSE-001`), report düzeni aynı. Kablodayken alıcı (`FA60`) kalp atışı göndermiyor; ayarlar kablo üzerinden okunup yazılıyor. Uzun bir GET'ten hemen sonraki ilk SetFeature bir kez hata 31 ile reddediliyor, tekrar denenince geçiyor. |
| Bluetooth 🔬 | Fare BLE cihazı `R1mouse…` olarak eşleşiyor (HID-over-GATT, Battery servisi `180F`). Bu modda ayar kanalı yok, alıcı da sessiz. Windows'ta bağlı olup olmadığı DEVPROPKEY `{83DA6326-97A6-4088-9453-A1923F573B29}` pid 15 ile okunuyor. |

Yazma: `SetFeature` (64 bayt). Okuma: `GetFeature`.

## Model ailesi 🔬

Attack Shark'ın sitesindeki R1, X8, X11, X11SE, X1, X3 MAX, V3, V3 PRO, V6, G3 ve G3 PRO paketlerinin içindeki kurulum dosyası **bayt bayt aynı** (CRC `84ad5f99`). Program 18 fare profili taşıyor (`res/MS/MS_1..18`) ve hepsi aynı `FA60` alıcısını kullanıyor.
Model, her durum paketinin **ikinci baytından** ayırt ediliyor: `03 <model> 40 a b`. R1 = `10`. Üreticinin programı bu baytı ilk pakette okuyup profili seçiyor (`AttackShark.exe` 0x413918). Kablodayken her modelin kendi PID'i, Bluetooth'ta ise `VID 045E` + kendi PID'i var.

| Profil | Model kodu | Kablo PID | BT PID (045E) |
|---|---|---|---|
| MS_1 | `85` | `2055` | `0085` |
| MS_2 | `4D` | `201B` | `004D` |
| MS_3 | `10` | `FA61` | `0040` | **R1** ✅
| MS_4 | `55` | `FA55` | `0055` |
| MS_5 | `4E` | `201C` | `004E` |
| MS_6 | `B1` | `2111` | `00B1` |
| MS_7 | `BE` | `211D` | `00BE` |
| MS_8 | `01` | `211F` | `0001` |
| MS_9 | `03` | `2121` | `0003` |
| MS_10 | `07` | `2125` | `0007` |
| MS_11 | `02` | `2120` | `0002` |
| MS_12 | `06` | `2124` | `0006` |
| MS_13 | `08` | `2126` | `0008` |
| MS_14 | `04` | `2122` | `0004` |
| MS_15 | `0E` | `212C` | `000E` |
| MS_16 | `E5` | `2155` | `00E5` |
| MS_17 | `24` | `2224` | `0224` |
| MS_18 | `EA` | `215A` | `00EA` |

Durum paketi işleyicileri 18 modelde aynı şablonun kopyası (`0x40` kalp atışı, `0x50` onay), yani pil, şarj ve bağlantı bilgisi tüm modellerde aynı biçimde. Ayar paketleri modele göre farklı olabilir (tuş sayısı, DPI üst sınırı). Bu yüzden `r1ctl` yalnızca R1'e (`10`) yazıyor ve onu okuyor. Diğer modelleri tanıyıp sadece dinliyor, onlara hiçbir şey göndermiyor. Hangi profilin hangi ürün olduğu henüz eşleştirilmedi.

## Blok okuma

```
SET  a0 <ID> <uzunluk> [00 <profil>]   ("0a" için 00 01; 🔬 son bayt profil numarası)
~150 ms bekle
GET  a0  → a0 01                   (01 = hazır; 00 = henüz değil)
GET  <ID> (<uzunluk> bayt)
```
🔬 Alıcı isteği bazen kablosuz hatta kaybediyor: `a0` hiç `01` olmuyor. İşlenen istekler her zaman ~150 ms'de hazır oluyor. **500 ms içinde hazır olmazsa istek yeniden gönderilmeli** (`r1ctl` 5 kez dener; 20/20 başarılı).
🔬 Fare uykudayken okuma istekleri cevapsız kalıyor ve fareyi uyandırmıyor.

| ID | Uzunluk | İçerik |
|---|---|---|
| `0a` | 128 | Ayar bloğu (aşağıda) |
| `0b` | 8 | `0b 08 01 09 …` → `01`: ⚠ bağlantı durumu, `09`: pil seviyesi |
| `06` | 16 | 🔬 Polling: `06 10 <kod> <0xFF−kod>` |
| `07` | 16 | `07 10 00 ff 08 f7` (anlamı bilinmiyor) |
| `0c` | 16 | `0c 10 01 fe 05 fa` (anlamı bilinmiyor) |
| `09` | 64 | sıfırlar |
| `10`, `22` | – | yanıt yok |

### `0a` bloğu yerleşimi 🔬

```
0a 80 01 01 fe | DPI idx3..49 (47) | 00 | chk | 0f | güç idx3..10 (8) | chk | 02 | tuşlar idx3..56 (54) | chk
 0              5                    52   53    54   55                  63    64   65                     119
```
Her alt bloğun sağlaması (checksum), yazma paketindekiyle aynı kuralla hesaplanıyor. Yazılan değerler bir sonraki okumada aynen geri geliyor.

## Durum paketi (Input `03`, 5 bayt)

| Paket | Anlam |
|---|---|
| `03 10 40 AA BB` | 🔬 Kalp atışı, ~2 saniyede bir. **Alıcı** (kablodayken fare) gönderiyor, fare uyurken de geliyor. `BB` = pil seviyesi (0–10, ⚠ %10'luk adım). `AA` = bağlantı bayrakları: kablosuzda `01`, kabloda şarj olurken `03` → bit 1 (`0x02`) = **şarj oluyor**. |
| `03 10 50 00 NN` | ✅ Yazma **onayı**: `NN` = yazılan report ID. |
| `03 10 50 01 NN` | 🔬 Yazma **reddedildi** (aralık dışı değer). |

## Report `04` – DPI, ripple, angle snap (✅🔬)

```
04 38 01 | AS RC EN M1 M2 | D1..D8 | 00×8 | AK | RGB×8 | 02 0f | CK
```

| idx | Alan |
|---|---|
| 3 | Angle snap (0/1) ✅ |
| 4 | Ripple control (0/1) ✅🔬 |
| 5 | Etkin kademe maskesi, `3f` = 6 kademe |
| 6–7 | Yüksek DPI aralığı maskesi (bit i = kademe i+1); ikisi de aynı değer ⚠ |
| 8–15 | Kademe 1–8 DPI ham değeri (kullanılmayan kademe `01`) |
| 16–23 | `00` |
| 24 | Aktif kademe (1'den başlar) ✅ |
| 25–48 | 8 kademenin LED rengi (RGB) |
| 49–50 | `02 0f` (sabit) |
| 51 | `sum(idx3..idx49) & 0xFF` ✅ |

DPI kodlaması (yakalanan 8 değerle tutarlı):
- Normal aralık: `floor(dpi·3/128)` → 400=`09`, 800=`12`, 1200=`1c`, 2400=`38`, 3200=`4b`, 5000=`75`
- Yüksek aralık (maske biti 1): `round(dpi·3/256)` → 16000=`bc`, 18000=`d3`
- `r1ctl` ham değer 255'i aştığında yüksek aralığa geçiyor (~10 880 DPI). ⚠ Ara değerlerdeki gerçek hassasiyet ölçülmedi.

## Report `05` – Güç ve tuş tepki süresi (✅🔬)

```
05 0f 01 | 00 DH DL 00 ff 00 SL DB | 02 | CK
```

| idx | Alan |
|---|---|
| 4–5 | Derin uyku ⚠: üreticinin ürettiği değerler 60 dk=`33 c8`, 58=`33 a8`, 31=`13 f8`, 30=`13 e8`. "Yarım bayt" formülü bu dört değere uyuyor ama firmware bu formüle uyan bazı değerleri reddediyor (64, 80, 96, 100, 112 reddedildi; 29, 31, 59, 61, 120, 126, 127 kabul edildi). **`r1ctl` bu alanı yazmıyor, olduğu gibi koruyor.** |
| 9 | Uyku süresi, 30 saniyelik birim. 🔬 Firmware **4…255** aralığını kabul ediyor (2 dk – 127,5 dk); 0–3 reddediliyor. Yani uyku tamamen kapatılamıyor. |
| 10 | Tuş tepki süresi (debounce), 2 ms birim: 4 ms=`02`, 8 ms=`04` ✅, 6 ms=`03` 🔬 |
| 11 | `02` (sabit) |
| 12 | `sum(idx3..idx10) & 0xFF` ✅ |

## Report `06` – Polling rate (✅🔬)

`06 09 01 VV ~VV` · `VV`: `01`=1000, `02`=500, `04`=250, `08`=125 Hz. Geri okuma için `06` bloğu kullanılıyor.

## Report `08` – Tuş atama (✅🔬)

```
08 3b 01 | 18 × [kod 00 00] | 00 | CK      CK = sum(idx3..idx57)
```

Mevcut tablo: `02 03 04 0d 3c 0f 06 05 01×8 09 0a`

| Giriş (0'dan) | Fiziksel tuş | Kod |
|---|---|---|
| 0 | 1 · Sol | `02` sol tık |
| 1 | 2 · Sağ | `03` sağ tık |
| 2 | 3 · Orta | `04` orta |
| 6 | 4 · Yan ön ✅ | `06` ileri |
| 7 | 5 · Yan arka | `05` geri |
| 3 | 6 · DPI tuşu ⚠ | `0d` DPI döngüsü |

Doğrulanan kodlar: `06` ileri, `0e` DPI +, `1b` ses + ✅. `02`–`06` HID tuş sırasına uyuyor (sol, sağ, orta, geri, ileri). `0d`/`0f` ⚠ DPI döngüsü / DPI −. `01` ⚠ devre dışı, `09`/`0a` ⚠ tekerlek.

## Yapılmayanlar

- Makro (`07`/`09`?)
- Bluetooth üzerinden ayar (fare BLE'de ayar kanalı sunmuyor)
- 🔬 Güç bloğu sabahki yedekte uyku `3c`, tepki `02` iken, sonradan **her iki yolda da** (alıcı ve kablo) uyku `3d`, tepki `01` okundu. Sağlama baytı aynı kaldı. Bu kablo/alıcı farkı değil, değerin kendisi değişmiş. Nedeni bilinmiyor.
- DPI LED rengini değiştirme (R1 arayüzünde böyle bir seçenek yok)
