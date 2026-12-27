# Horizon Desktop — ArcadiaUZ build

A ready-to-use Windows desktop build of **Horizon**, the Minecraft: Java Edition 26.4.1 client and launcher rewritten in Rust, modified to work **without a Microsoft account**.

> Based on [horizon-rust/horizon](https://github.com/horizon-rust/horizon) (GNU LGPL v3 or later). This is an independent, community-modified snapshot, not an official Horizon release.

## What is different in this build

- **Play without signing in.** The launcher goes straight to **Play** — no Microsoft account and no ownership screen. It plays under the **Player name** from Settings (with the name-derived offline UUID), or under the name the game saved for itself.
- **Install / Download works for anyone.** Minecraft 26.4.1 is downloaded from Mojang's public files (version file, 67 libraries, client jar, 5,400+ assets) without an account, so a fresh launcher gets the game by itself. No separate Minecraft installation is required.
- **Windows x64 desktop launcher** (version 0.2.141) with the changes above. Rebased on the latest upstream: it merges horizon-rust/horizon through launcher 0.2.140 while keeping every offline behaviour.

## Download

➡️ **[Download `horizon-launcher-setup.exe`](https://github.com/ArcadiaUZ/horizon-desktop/releases/download/v0.2.141-desktop/horizon-launcher-setup.exe)** — Windows x64 installer (93,231,104 bytes, SHA-256 `B1D717B4754589E37EB98128FED6844058C1DCD38DFD400721450CA1BA70E447`).

The executable is not stored in the Git tree (GitHub rejects files over 100 MB); it is published as a Release asset on the [Releases](https://github.com/ArcadiaUZ/horizon-desktop/releases) page:

| File | What it is |
|---|---|
| `horizon-launcher-setup.exe` | Installer: copies the launcher to `%LOCALAPPDATA%\Programs\Horizon Launcher`, makes Start menu and Desktop shortcuts and an Uninstall entry, then opens the launcher |
| `horizon-launcher-0.2.141-windows-x64.exe` | Portable launcher (same binary; run it directly) |

Both files are the same release build (static C runtime, no VC++ Redistributable needed) under two names. Windows SmartScreen may warn because the binary is unsigned: choose **More info → Run anyway**.

If a release has no asset yet, check the commit list or build from source below.

## Quick start (Windows)

1. Download `horizon-launcher-setup.exe` from Releases and run it.
2. Open **Settings → Player name**, enter the name you want in game (for example `Arcadia`), then save. Leave it empty and the game keeps the name it made for itself.
3. Click **Install** (or **Download**) the first time: it fetches Minecraft 26.4.1 from Mojang and prepares the game files.
4. Click **Play**.

No Microsoft sign-in is required at any step. Online servers that check accounts, Realms, skins and capes still use Settings → Account.

## Mobile (Android)

The `mobile/` folder holds the Android port: the same Rust client cross-compiled for `aarch64-linux-android` (`libhorizon.so`) inside a Gradle app (`com.lukagejak.horizon`).

➡️ **[Download `horizon-0.2.4-android-arm64.apk`](https://github.com/ArcadiaUZ/horizon-desktop/releases/download/mobile-v0.2.4/horizon-0.2.4-android-arm64.apk)** (Android 10+, arm64-v8a, 123,302,766 bytes, SHA-256 `531B8798BC69FE371A069E3DBB10BAAC019D80E58051C2F89D7B8B927E333CA5`).

- Plays without a Microsoft account and downloads Minecraft 26.4.1 from Mojang, like the desktop build.
- 0.2.4 fixes the crash on Play (`unsupported landing family`) that Minecraft 26.4.1's new `IcicleBlock` landing definition caused.
- Build notes and hashes for every build: [mobile/BUILDS.md](mobile/BUILDS.md).

## Build from source

Requirements: current stable Rust (1.90+), JDK 25, Windows x64.

```sh
# launcher (its own workspace)
cd launcher
cargo build --release

# game and helper binaries (from the repository root)
cargo build --release -p horizon-game -p horizon-ctl --bins
```

More details: [docs/native-client.md](docs/native-client.md#run-from-a-checkout) and [docs/architecture.md](docs/architecture.md).

## Project layout

- `launcher/` — desktop launcher (`horizon-launcher`, GPUI)
- `crates/` — game client, world, protocol, server, prepare tools
- `mods/` — Horizon mods and parity exporters
- `docs/` — architecture and developer docs
- `research-lock.json` — pinned Minecraft 26.4.1 hashes

## Credits and licence

Horizon was created by Ludovic Marie and the Horizon Team at [horizon-rust/horizon](https://github.com/horizon-rust/horizon). This repository is a modified snapshot of their work with changes for offline play. Horizon is released under the [GNU LGPL, version 3 or later](LICENSE); earlier MIT-licensed code stays under the [MIT licence](LICENSES/MIT.txt). Dependencies keep their own licences — see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT. Minecraft is a trademark of Mojang Synergies AB; its code and assets belong to Mojang and Microsoft under the Minecraft EULA. This repository ships no Minecraft files (no game jars, assets, or decompiled sources).
