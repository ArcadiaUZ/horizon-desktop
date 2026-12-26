# Builds

Ready-made binaries live in [Releases](https://github.com/ArcadiaUZ/horizon-desktop/releases) — they are too large for the Git tree (GitHub rejects blobs over 100 MB).

| Build | Version | File | Size (bytes) | SHA-256 |
|---|---|---|---|---|
| Windows x64 installer | 0.2.0 | [`horizon-launcher-setup.exe`](https://github.com/ArcadiaUZ/horizon-desktop/releases/download/v0.2.0-desktop/horizon-launcher-setup.exe) | 92,509,184 | `FC4CAF3BFDC4857368F030C65F412EAE257BA98E234D3F914701D0E742FD39A0` |
| Windows x64 portable launcher | 0.2.0 | [`horizon-launcher-0.2.0-windows-x64.exe`](https://github.com/ArcadiaUZ/horizon-desktop/releases/download/v0.2.0-desktop/horizon-launcher-0.2.0-windows-x64.exe) | 92,509,184 | `FC4CAF3BFDC4857368F030C65F412EAE257BA98E234D3F914701D0E742FD39A0` |
| Android arm64 (arm64-v8a, Android 10+) | 0.2.4 | [`horizon-0.2.4-android-arm64.apk`](https://github.com/ArcadiaUZ/horizon-desktop/releases/download/mobile-v0.2.4/horizon-0.2.4-android-arm64.apk) | 123,302,766 | `531B8798BC69FE371A069E3DBB10BAAC019D80E58051C2F89D7B8B927E333CA5` |

The Windows installer and the portable launcher are the same release build (static C runtime, no VC++ Redistributable needed) under two names: `horizon-launcher-setup.exe` opens the per-user installer, the other name opens the launcher directly.

## What the builds change

- **Play without a Microsoft account** — the name comes from Settings → Player name (or the game's own saved name); an offline UUID is used.
- **Download Minecraft 26.4.1 from Mojang without an account** — Install/Download fetches the game files for anyone, signed in or not.
- **Android 0.2.4** additionally fixes the Play crash `unsupported landing family`: Minecraft 26.4.1's `landing-definitions.json` adds the `IcicleBlock` fall family, which the mobile landing parser (`crates/horizon-client/src/landing.rs`) now maps to the pointed-dripstone fall behaviour.

## Android notes

- Install from the APK with "Install unknown apps" allowed for your browser/file manager, or `adb install -r horizon-0.2.4-android-arm64.apk`.
- arm64-v8a only, minSdk 29 (Android 10+). The game files (Minecraft 26.4.1 assets, libraries, sounds) are fetched on first run.

## Building from source

**Windows launcher** (from the repository root):

```sh
cd launcher
RUSTFLAGS="-C target-feature=+crt-static" cargo build --release --locked
# target/release/horizon-launcher.exe
```

**Android APK** (from `mobile/`, with the Android SDK, NDK and JDK 17+):

```sh
cargo build -p horizon-client --example horizon --target aarch64-linux-android \
    --profile android --no-default-features --features audio,android
llvm-strip --strip-debug -o android/build/stage/jniLibs/arm64-v8a/libhorizon.so \
    target/aarch64-linux-android/android/examples/libhorizon.so
cd android && gradle :app:assembleRelease
# android/app/build/outputs/apk/release/app-release.apk
```
