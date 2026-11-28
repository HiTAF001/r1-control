# Attack Shark R1 - capture marker
# Writes a "### MARK" line for each step into capture/app/capture_log.txt
# so it is clear which packet belongs to which setting.
import datetime
import pathlib
import tkinter as tk
from tkinter import ttk

LOG = pathlib.Path(__file__).resolve().parents[2] / "capture" / "app" / "capture_log.txt"

ADIMLAR = [
    ("hazirlik", "Orijinal Attack Shark uygulamasını sağ alttaki tepsi simgesinden tamamen kapat. "
                 "Sonra 'Uygulamayı aç' düğmesine bas, Windows'un yönetici iznini onayla. "
                 "Uygulama açılıp fareyi görene kadar bekle, mevcut ayarlarının ekran görüntüsünü al."),
    ("bos_bekleme", "Hiçbir şeye dokunma, 10 saniye bekle (arka planda giden düzenli paketleri ayırmak için)."),
    ("dpi1_400", "DPI 1. kademe: kutuya 400 yaz → Apply."),
    ("dpi1_800", "DPI 1. kademe: tekrar 800 yap → Apply."),
    ("dpi6_16000", "DPI 6. kademe: 16000 yap → Apply."),
    ("dpi6_18000", "DPI 6. kademe: tekrar 18000 yap → Apply."),
    ("aktif_kademe_3", "DPI 3. kademenin altındaki noktaya tıkla (aktif kademe 3 olsun) → Apply."),
    ("aktif_kademe_2", "Tekrar 2. kademenin noktasına tıkla (eski haline) → Apply."),
    ("prate_125", "Polling rate: 125Hz. (Önce şu anki değeri not kutusuna yaz, ör. 'eski 1000')"),
    ("prate_250", "Polling rate: 250Hz."),
    ("prate_500", "Polling rate: 500Hz."),
    ("prate_1000", "Polling rate: 1000Hz (eski değerin farklıysa sonra ona dönersin)."),
    ("tepki_8ms", "Key Response Time: 8 MS yap. Tam olarak hangi değer olduğunu not kutusuna yaz."),
    ("tepki_4ms", "Key Response Time: tekrar 4 MS yap."),
    ("ripple_ac", "Ripple Control: On."),
    ("ripple_kapa", "Ripple Control: Off."),
    ("angle_ac", "Angle Snap: On."),
    ("angle_kapa", "Angle Snap: Off."),
    ("uyku_10", "Sleep Time'ı 10 dk civarına çek. Tam değeri yaz."),
    ("uyku_30", "Sleep Time'ı tekrar 30 dk yap."),
    ("derin_uyku_30", "Deep Sleep Time'ı 30 dk civarına çek. Tam değeri yaz."),
    ("derin_uyku_60", "Deep Sleep Time'ı tekrar 60 dk yap."),
    ("tus4_dpi_up", "4. tuşu (Forward, YAN tuş) 'DPI +' / 'DPI Up' yap. Gerekirse kaydet/uygula."),
    ("tus4_ses", "4. tuşu 'Volume Up' (ses aç) yap."),
    ("tus4_klavye", "4. tuşu bir klavye tuşuna ata (ör. Shortcut → 'A'). Ne seçtiğini yaz. Seçenek yoksa atla."),
    ("tus4_forward", "4. tuşu tekrar 'Forward' yap."),
    ("pil", "Hiçbir şeye dokunma, 10 saniye bekle (pil göstergesi paketleri)."),
    ("geri_al", "Polling rate eskiden farklıysa ona geri getir; başka değişen bir şey kaldıysa düzelt."),
    ("bitti", "Bitti! Uygulamayı kapatabilirsin."),
]


def zaman():
    return datetime.datetime.now().strftime("%H:%M:%S.%f")[:-3]


def yaz(satir):
    LOG.parent.mkdir(parents=True, exist_ok=True)
    with open(LOG, "a", encoding="utf-8", newline="") as f:
        f.write(f"{zaman()} {satir}\r\n")


class App:
    def __init__(self, root):
        self.root = root
        self.i = -1
        root.title("Attack Shark R1 – yakalama işaretçisi")
        root.attributes("-topmost", True)
        root.geometry("430x330+40+40")
        pad = {"padx": 10, "pady": 4}
        self.baslik = ttk.Label(root, text="", font=("Segoe UI", 11, "bold"))
        self.baslik.pack(anchor="w", **pad)
        self.metin = tk.Message(root, text="", width=400, font=("Segoe UI", 10))
        self.metin.pack(anchor="w", **pad)
        ttk.Label(root, text="Not (seçtiğin değer vs.):").pack(anchor="w", padx=10)
        self.not_ = ttk.Entry(root, width=55)
        self.not_.pack(anchor="w", **pad)
        f = ttk.Frame(root)
        f.pack(fill="x", **pad)
        ttk.Button(f, text="Notu kaydet", command=self.not_kaydet).pack(side="left")
        ttk.Button(f, text="Uygulamayı aç", command=self.uygulama).pack(side="left", padx=6)
        self.ileri = ttk.Button(f, text="▶ Başla", command=self.sonraki)
        self.ileri.pack(side="right")
        self.durum = ttk.Label(root, text=f"Log: {LOG}", foreground="#666", wraplength=400)
        self.durum.pack(anchor="w", **pad)
        self.goster()

    def goster(self):
        if self.i < 0:
            self.baslik.config(text="Hazır olduğunda 'Başla'ya bas")
            self.metin.config(text="Her adımda önce ▶ düğmesine bas, SONRA uygulamada o ayarı değiştir. "
                                   "İki adım arasında 2-3 saniye bekle.")
            return
        ad, aciklama = ADIMLAR[self.i]
        self.baslik.config(text=f"Adım {self.i + 1}/{len(ADIMLAR)}: {ad}")
        self.metin.config(text=aciklama)
        self.ileri.config(text="▶ Sıradaki adım" if self.i < len(ADIMLAR) - 1 else "Kapat")

    def uygulama(self):
        import os
        exe = LOG.parent / "AttackShark.exe"
        try:
            os.startfile(str(exe))  # requireAdministrator -> Windows asks for permission
            yaz("### NOT: kopya uygulama baslatildi")
            self.durum.config(text="Uygulama başlatıldı (yönetici iznini onayla).")
        except OSError as e:
            self.durum.config(text=f"Açılamadı: {e}")

    def not_kaydet(self):
        t = self.not_.get().strip()
        if t:
            yaz(f"### NOT [{ADIMLAR[max(self.i, 0)][0]}]: {t}")
            self.not_.delete(0, "end")
            self.durum.config(text=f"Not kaydedildi: {t}")

    def sonraki(self):
        self.not_kaydet()
        if self.i >= len(ADIMLAR) - 1:
            self.root.destroy()
            return
        self.i += 1
        ad, _ = ADIMLAR[self.i]
        yaz(f"### MARK {self.i + 1:02d} {ad}")
        self.goster()


if __name__ == "__main__":
    r = tk.Tk()
    App(r)
    r.mainloop()
