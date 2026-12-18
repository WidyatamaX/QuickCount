# Defisit Harian

Aplikasi pencatatan keuangan pribadi **offline-first** untuk Android (Rust native, eframe/egui). Tanpa akun, tanpa cloud, tanpa pelacakan. Data tersimpan lokal di perangkat.

## Fitur

- Dashboard saldo, pemasukan, pengeluaran, net cashflow per periode (Hari ini/7H/30H/Semua).
- Grafik interaktif: candlestick OHLC + volume + MA (1D/1W/1M) untuk tema Crypto Terminal; area chart untuk tema Default/Cute Pink.
- Riwayat transaksi: cari, filter tipe, edit/hapus, grup per hari.
- Kalibrasi saldo (delta, nominal terkunci saat edit).
- 3 tema: `default`, `cute-pink`, `crypto-larp`.
- Backup/restore JSON lokal (validasi skema).

## Stack

- Rust (edition 2021)
- eframe 0.31 / egui (glow)
- serde / serde_json
- Android NativeActivity (cargo-ndk + Gradle)

## Build desktop (Windows)

```powershell
cargo build --release
```

Binary: `target/release/defisit-harian.exe` (salin ke `dist/` bila perlu).

## Build Android (lokal)

Prereq: Android SDK + NDK 26.3.11579264, JDK 17, Rust targets `aarch64-linux-android` dan `armv7-linux-androideabi`, `cargo-ndk`.

```powershell
$env:JAVA_HOME="R:\PROJECT\Softwate\QuickCount\.toolchain\jdk"
$env:ANDROID_HOME="R:\PROJECT\Softwate\QuickCount\.toolchain\android-sdk"
$env:ANDROID_NDK_HOME="$env:ANDROID_HOME\ndk\26.3.11579264"
cargo ndk -t arm64-v8a -t armeabi-v7a -o android/app/src/main/jniLibs build --release
cd android; .\gradlew assembleDebug
```

Output: `android/app/build/outputs/apk/debug/app-debug.apk`.

## CI

- `.github/workflows/android-apk.yml` — build APK Rust+NDK, upload artifact, attach ke release `latest-debug` saat push `main`.

## Struktur

```
src/rust/   app, chart_ui, modal, widgets, finance, charts, backup, storage, types, format
android/    proyek Gradle NativeActivity (memuat libdefisit_harian.so)
```
