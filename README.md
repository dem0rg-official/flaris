<p align="center">
  <img src="branding/flaris-logo-color.svg" width="120" height="120" alt="Flaris Logo" />
</p>

<h1 align="center">Flaris</h1>

<p align="center">
  Fast, open-source BLE LED strip controller powered by a <strong>Rust</strong> protocol engine and a <strong>Jetpack Compose Material 3 Expressive + Frosted Glass</strong> Android UI.
</p>

<p align="center">
  <a href="https://github.com/dem0rg-official/flaris/releases/latest">
    <img src="https://img.shields.io/badge/Download-Flaris--1.2.0.apk-6E56FF?style=for-the-badge&logo=android&logoColor=white" alt="Download Latest APK" />
  </a>
  <img src="https://img.shields.io/badge/Rust-Core%20%2B%20UniFFI-orange?style=for-the-badge&logo=rust&logoColor=white" alt="Rust Core" />
  <img src="https://img.shields.io/badge/Android-Jetpack%20Compose-3DDC84?style=for-the-badge&logo=jetpackcompose&logoColor=white" alt="Jetpack Compose" />
  <img src="https://img.shields.io/badge/License-MIT-blue?style=for-the-badge" alt="MIT License" />
</p>

---

## Screenshots

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/01-devices.png" width="180" alt="Devices" /><br /><sub><b>BLE Devices</b></sub></td>
    <td align="center"><img src="docs/screenshots/02-color.png" width="180" alt="Color & HEX" /><br /><sub><b>Color, HEX & Brightness</b></sub></td>
    <td align="center"><img src="docs/screenshots/03-paint.png" width="180" alt="Pixel Paint" /><br /><sub><b>6×5 Pixel Paint</b></sub></td>
    <td align="center"><img src="docs/screenshots/04-scenes.png" width="180" alt="Firmware Scenes" /><br /><sub><b>46 Firmware Scenes</b></sub></td>
    <td align="center"><img src="docs/screenshots/05-settings.png" width="180" alt="Settings & Strip Config" /><br /><sub><b>Strip Config & Themes</b></sub></td>
  </tr>
</table>

---

## Features

- **Multi-Protocol BLE Engine** (auto-detected on scan & GATT discovery, with adaptive UI per strip):
  - **Zengge BLE v2 (`LEDnetWF`, `IOTBT`, `IOTWF`, Symphony RGBIC `0xAD`)** — 46 native firmware scenes (`0xE1 0x01`), per-LED pixel paint (`0xE1 0x0D`), real-time physical state sync (`EA 81`), RTC clock sync (`0x10 0x14`), and 6-slot on-chip hardware timers (`0xE0 0x05` / `0xE0 0x06` + legacy `0x21`).
  - **`ELK-BLEDDM`, `ELK-BLEDOB`, `ELK-BLEDOM`, `MELK` (`LotusLantern` / `wl.smartled`)** — 22 authentic ELK / 16 MELK firmware modes (`0x87..0x9C`), glitch-free speed updates (`0x02`), 300 ms BLE packet settle pacing, RTC sync (`0x83`), and on-chip hardware ON/OFF timers (`0x82`).
  - **`Triones` / `HappyLighting`**, **`SP110E` (RGBIC)**, **`BJ_LED`**, and **`Govee BLE` (`H6xxx`)** — dedicated protocol drivers with native firmware scene lists and capability gating.
- **Individual Per-Strip Profiles & Clean Sessions:** Every connected strip keeps its own name, hardware config, gamma, recent colors, custom scenes, and schedules, while starting each new connection cleanly without bleeding state across strips.
- **Live Physical State Sync & Coalesced BLE Queue:** Automatically reads actual power/brightness/color state on connect (on query-capable controllers), coalesces rapid slider drags (`speed`, `color`, `brightness`) with automatic GATT busy retry, and prevents effect restarts.
- **On-Chip Hardware Timers & Exact Sleep Timer:** Syncs controller RTC clocks automatically and programs alarms directly into controller flash memory so strips turn off even when Bluetooth is off, with exact wall-clock aligned countdowns.
- **Color, CCT & Exact HEX Input:** Smooth HSV color wheel, white temperature (2700K–6500K), perceptual gamma dimming, quick presets, recent colors, and exact **HEX (`#RRGGBB`)** input both in Color & Brightness and in every custom color dialog.
- **Zero Phone Load Firmware Animations:** 46 built-in hardware scenes (Life, Nature, Festival, Atmosphere) that run natively on the controller MCU even after disconnecting Bluetooth — plus live custom palette recoloring and a custom scene builder.
- **Tactile 6×5 Pixel Paint & Eraser:** Spacious interactive LED tile matrix + top diffuser preview with brush, true LED-off eraser (`V = 0`), custom HEX/HSV swatches, gradient fill, undo, and hardware canvas motion modes.
- **Per-Device Strip Configuration:** Individual IC type (`IC2811F`, `WS2812E`, `SM16703P`, `UC1903B`, `ASL14040`, `RGBW_TM1814`), RGB color wiring calibration (`RGB`/`GRB`/`BGR`/…), and LED count (`LEDs per segment × segments`) saved per controller.
- **Material 3 Expressive + Frosted Glass:** Real hardware backdrop blur (`Haze 2`) with an animated toggle, System / Light / Dark / true **AMOLED** modes, **Material You System Accent**, pure achromatic **Monochrome**, 8 curated accent palettes, and live strip accent sync.
- **Localization:** Automatic **Russian / English** language detection with manual override in Settings.
- **Schedules & Hardware Sleep Timer:** Per-device weekday schedules (sunrise/sunset fade, power on/off) and on-chip sleep timer (`1 / 5 / 15 / 30 min`) with RTC clock sync and full add/toggle/delete management.

---

## Branding & Logo

| Color | Monochrome | Inverse |
| :---: | :---: | :---: |
| <img src="branding/flaris-logo-color.svg" width="84" alt="Color Logo" /> | <img src="branding/flaris-logo-mono.svg" width="84" alt="Monochrome Logo" /> | <img src="branding/flaris-logo-inverse.svg" width="84" alt="Inverse Logo" /> |

---

## Architecture

```text
flaris/
├── branding/               # Flaris geometric SVG logo (color, mono, inverse) & PNG exports
├── docs/screenshots/       # Real device screenshots
├── rust/                   # Cargo workspace (100% of protocol, engine, scheduler & storage)
│   └── crates/
│       ├── flaris-core/      # RGB/HSV/CCT, perceptual gamma LUT, device & settings models
│       ├── flaris-protocols/ # trait LedDevice, ELK-BLEDOM, Zengge BLE v2 (0xE1/0x3B/0x71/0x62)
│       ├── flaris-engine/    # Animation preview renderer, keyframe scenes, Pixel Paint canvas
│       ├── flaris-ble/       # DeviceManager, protocol auto-detector, coalescing command queue
│       ├── flaris-scheduler/ # Weekday rule matcher, sunrise/sunset & sleep timer math
│       ├── flaris-storage/   # Atomic JSON persistence with per-device hardware profiles
│       └── flaris-ffi/       # UniFFI Kotlin bindings facade
└── android/                # Jetpack Compose + Material 3 Expressive + Haze 2 Android app
```

---

## Building from Source

### Prerequisites
- Rust toolchain (`rustc`, `cargo`, `cargo-ndk`) with `aarch64-linux-android` and `armv7-linux-androideabi` targets
- Android SDK (API 35), NDK 27+, JDK 17/21, Gradle 8.11+

### 1. Run Rust Unit Tests
```bash
cd rust
cargo test --workspace
```

### 2. Generate UniFFI Bindings & Build Native Libraries
```bash
cd rust
cargo build -p flaris-ffi --lib
cargo run -p flaris-ffi --bin uniffi-bindgen -- generate \
  --library target/debug/libflaris_ffi.so \
  --language kotlin \
  --out-dir ../android/app/src/main/java

cargo ndk -t arm64-v8a -t armeabi-v7a \
  -o ../android/app/src/main/jniLibs \
  build --release -p flaris-ffi --lib
```

### 3. Build & Install Release APK
```bash
cd android
gradle assembleRelease --no-daemon
adb install -r app/build/outputs/apk/release/Flaris-1.2.0.apk
```

---

## License

MIT — see [LICENSE](LICENSE).
