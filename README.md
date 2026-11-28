# R1 Control

An open-source, modern configuration app for the **Attack Shark R1** wireless mouse. One small Rust program for Windows and Linux — no driver, no background service, no account.

> 🇹🇷 Türkçe: [README.tr.md](README.tr.md)

<p align="center">
  <img src="docs/screenshots/performance.png" width="32%" alt="DPI stages and polling rate">
  <img src="docs/screenshots/buttons.png" width="32%" alt="Button remapping">
  <img src="docs/screenshots/power.png" width="32%" alt="Battery, sleep and debounce">
</p>

**[⬇ Download for Windows / Linux](https://github.com/HiTAF001/r1-control/releases/latest)** · ~85 MB RAM · 4 MB, single file · 17 languages

## Features

| | |
|---|---|
| 🎯 **DPI** | 1–8 stages, 50–18000 DPI; type the value into the box (no dragging), ±50 buttons, pick the active stage |
| ⏱ **Polling rate** | 125 / 250 / 500 / 1000 Hz |
| 🧭 **Sensor** | Ripple control, angle snap |
| 🖱 **Buttons** | Remap 6 buttons on a numbered photo of the mouse; black / red / white colour choice (left click is locked behind a red warning) |
| 🔋 **Battery** | Live percentage, with a ⚡ mark while charging |
| 🔌 **Connection mode** | Shows whether the mouse is on the 2.4 GHz receiver, the USB cable or Bluetooth, and switches over by itself when you plug or unplug the cable |
| 💤 **Power** | Sleep timer (2 – 127.5 min), "disable sleep mode", button response time (debounce) |
| 🛡 **Safe writes** | Every write uses a byte-for-byte verified format, waits for the mouse's acknowledgement (ACK) and is retried if lost over the air. The mouse itself rejects invalid values. |
| 🌍 **17 languages** | Follows the system language: English, Türkçe, Deutsch, Français, Español, Português, Italiano, Polski, Suomi, Русский, Українська, Tiếng Việt, Bahasa Indonesia, 日本語, 한국어, 简体中文, العربية. Can also be picked by hand on the About page. |
| 🐧 **Linux** | X11 and Wayland |
| 💾 **Backup** | `r1ctl backup` / `r1ctl restore` save your settings to a file and bring them back |

Changes are written to the mouse immediately and stored in the mouse's own memory, so they stay even when the app is closed.

## Install

### Windows
Download **`R1Control-Setup.exe`** from the [Releases](../../releases) page, run it and click **Install**.

- No administrator rights needed; the app goes to `%LOCALAPPDATA%\Programs\R1 Control`.
- A Start menu shortcut (and optionally a desktop shortcut) is added.
- Uninstall from Windows *Settings → Apps* like any other app.
- Prefer no installer? There is also a single-file `r1ctl-windows-x64-portable.exe`.

> The program is not code-signed, so Windows SmartScreen may show an "unknown publisher" warning: *More info → Run anyway*.
>
> Don't run the official Attack Shark software at the same time.

### Linux
```bash
tar xzf r1ctl-linux-x64.tar.gz && cd r1ctl-linux-x64
sudo cp 70-attack-shark-r1.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger   # then unplug and replug the receiver
./r1ctl
```
The udev rule lets a normal user access the receiver (`/dev/hidraw*`). Needs glibc 2.35 or newer (Ubuntu 22.04+, Debian 12+, Fedora 36+ …).

### Build from source
```bash
cargo build --release                    # the app (on Linux first install: libxkbcommon-dev libxcb-*-dev libgl1-mesa-dev)
cargo build --release -p r1ctl-setup     # Windows installer (embeds the app)
```

## Logo and mouse photo

The Attack Shark logo and the R1 photo belong to the manufacturer and are **not** part of this repository. At runtime the app looks for them in this order:

1. the folder in the `R1CTL_ASSETS` environment variable
2. an `assets/` folder next to the program
3. the user folder (`%APPDATA%\r1ctl\assets`, `~/.local/share/r1ctl/assets`)
4. an installed copy of the official **Attack Shark Software** (`C:\Program Files (x86)\Attack Shark Software`)

If the official software is installed on Windows, nothing needs to be done. On Linux, on another computer, or before uninstalling the official software, point the app at its folder once:

```
r1ctl import-assets "/path/to/Attack Shark Software"
```

Without the images the interface still works with drawn icons. The logo is recoloured blue to match the app; the photo is the white R1, and the black and red versions are tinted inside the app.

## Command line

```
r1ctl                  graphical interface
r1ctl info             print the current settings
r1ctl backup  [file]   back up the settings
r1ctl restore [file]   restore a backup (reads it back afterwards to verify)
r1ctl monitor [sec]    watch the status packets from the receiver
r1ctl selftest         reversible write tests (every change is undone)
r1ctl import-assets <dir>  copy the logo and mouse photo from the official software
```

## How it was made

The traffic between the manufacturer's software and the mouse was recorded with a proxy `hid.dll` (`tools/hid_proxy`). Each setting was changed one at a time and the packets were matched up (`tools/capture`). The resulting protocol is described in [docs/PROTOKOL.md](docs/PROTOKOL.md) (Turkish). The tests in `src/protocol.rs` reproduce all 33 captured packets byte for byte.

## Known limits

- **Battery percentage:** the mouse reports its battery as a level from 0 to 10, so the app shows it in 10 % steps.
- **Sleep:** the firmware does not allow turning sleep off completely (it rejects 0). "Disable sleep mode" sets the longest allowed time (127.5 min) and keeps the mouse awake while the app is open.
- **Deep sleep:** the value is read but not written, because its encoding is not fully understood; the current setting is kept.
- **Other Attack Shark mice:** the vendor ships one and the same program for 18 mice (R1, X8, X11, X11SE, X1, X3 MAX, V3, V3 PRO, V6, G3, G3 PRO and others), all on the same receiver. R1 Control recognises all 18 by the model code in their status packets and shows battery, charging and connection mode. It sends nothing to a model other than the R1 until that model has been verified. If you own one, please open an issue. Details are in [docs/PROTOKOL.md](docs/PROTOKOL.md).
- **Macros:** not supported yet.
- **Bluetooth:** the mouse accepts no settings over Bluetooth. The app detects Bluetooth mode and asks you to switch to 2.4 GHz or plug in the cable.
- **USB cable:** all settings work over the cable too (`1D57:FA61`).
- Tested only with the R1, its 2.4 GHz receiver (`1D57:FA60`) and the cable.
- **Arabic:** letters are joined correctly and read right to left, but the page layout stays left to right (egui has no full RTL support).
- **Chinese / Japanese / Korean:** the system font is used (built into Windows; on Linux install `fonts-noto-cjk`). Without the font that language is greyed out in the list.

*This project is not affiliated with or endorsed by Attack Shark. All trademarks belong to their owners.*

## License

MIT
