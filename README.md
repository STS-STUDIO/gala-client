<div align="center">

# Gala Client Launcher

**Dual-Edition Minecraft Launcher for Java & Bedrock Edition by [STS Studio](https://stsstudio.org)**

[![Website](https://img.shields.io/badge/Website-galaclient.com-7C3AED?style=flat)](https://galaclient.com)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](./LICENSE)

</div>

Gala Client is an independent open-source Minecraft launcher supporting both **Minecraft: Java Edition** and **Minecraft: Bedrock Edition**, pre-configured performance profiles, custom cosmetics, in-game overlays, and community features.

> **Open-Source Fork Notice:** Gala Client is a modified fork of [Polyfrost's OneLauncher](https://github.com/Polyfrost/OneLauncher), licensed under the GNU General Public License v3.0 ([`LICENSE`](./LICENSE)). See [`NOTICE.md`](./NOTICE.md) and [`THIRD-PARTY-LICENSES.md`](./THIRD-PARTY-LICENSES.md) for upstream attribution, modifications, and dependency licenses.

---

## Downloads

Installers and auto-updating builds are published at [galaclient.com/download](https://galaclient.com/download) and on [GitHub Releases](https://github.com/STS-STUDIO/gala-client/releases/latest):

| Windows (x86_64) | macOS (Apple Silicon & Intel) | Linux (x86_64) |
|---|---|---|
| NSIS Installer (auto-updating) | App Bundle & DMG (auto-updating) | AppImage (auto-updating) |

---

## Building from Source

### Requirements

- **Rust toolchain:** Rust **1.97+** via [rustup.rs](https://rustup.rs/)
- On Linux: standard Skia/graphics system libraries (`pkg-config`, C/C++ toolchain, Wayland/X11 dev headers)
- On Windows cross-compile (optional): `cargo-xwin` for building Windows targets (`x86_64-pc-windows-msvc`)

### Commands

```sh
# Run the launcher in debug mode
cargo run -p oneclient_app

# Build the release binary
cargo build --release -p oneclient_app

# Build the Dev preview channel
cargo build --release -p oneclient_app --features dev-channel

# Run workspace tests
cargo test -p oneclient_core -p oneclient_polyplus
```

### Packaging

Installers are packaged using [`cargo-packager`](https://github.com/crabnebula-dev/cargo-packager):

```sh
cargo install cargo-packager --locked
cargo build --release -p oneclient_app
cargo packager --release -p oneclient_app --formats <nsis|app,dmg|appimage>
```

---

## Licensing & Independence

- Licensed under **GNU General Public License v3.0** (`GPL-3.0-only`). See [`LICENSE`](./LICENSE), [`ATTRIBUTION.md`](./ATTRIBUTION.md), and [`NOTICE.md`](./NOTICE.md).
- Companion mod repository: [STS-STUDIO/gala-client-mod](https://github.com/STS-STUDIO/gala-client-mod).
- Gala Client and STS Studio are independent and are **not affiliated with or endorsed by** Polyfrost or Mojang/Microsoft.
