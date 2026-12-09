# Third-Party Licenses

The workspace code is licensed under **GNU General Public License v3.0** (`GPL-3.0-only`), with upstream notices documented in [`LICENSE`](./LICENSE) and [`ATTRIBUTION.md`](./ATTRIBUTION.md). Below is a summary of bundled components and major third-party libraries referenced in [`Cargo.toml`](./Cargo.toml).

| Component / Crate | License | Notes |
|---|---|---|
| OneLauncher / OneClient (Upstream) | GPL-3.0-only | Copyright (C) 2023–present Polyfrost and Contributors |
| `freya`, `freya-core`, `freya-winit`, `freya-skia-safe` | MIT | Desktop GUI framework and Skia bindings |
| `plusrenderer` | GPL-3.0 / Upstream Polyfrost | Player model / cosmetic renderer |
| `tokio`, `tokio-stream`, `tokio-util` | MIT | Async runtime |
| `reqwest`, `reqwest-websocket` | MIT OR Apache-2.0 | HTTP and WebSocket client |
| `sqlx` | MIT OR Apache-2.0 | SQLite async database toolkit |
| `serde`, `serde_json`, `toml` | MIT OR Apache-2.0 | Serialization libraries |
| `image` | MIT OR Apache-2.0 | Image decoding/encoding |
| `async_zip`, `async-compression`, `astral-tokio-tar` | MIT OR Apache-2.0 | Archive extraction/packaging |
| `rustls` (via `reqwest`/`sqlx`/`sentry`) | Apache-2.0 / ISC / MIT | TLS stack |
| `sentry`, `sentry-tracing` | MIT | Crash & diagnostic reporting |
| `tracing`, `tracing-subscriber` | MIT | Structured logging |
| `anyhow`, `thiserror` | MIT OR Apache-2.0 | Error handling |
| `rust-embed` | MIT | Compile-time asset embedding |
| `open`, `arboard`, `rfd`, `notify`, `sysinfo` | MIT / Apache-2.0 | Desktop integration utilities |
| `discord-rich-presence` | MIT | Discord Rich Presence integration |
| `interfrost` | Polyfrost Open Source | Authentication/network utilities |
| Gamemode / `linking-gamemode` | BSD-3-Clause / MIT | Linux performance integration (see [`ATTRIBUTION.md`](./ATTRIBUTION.md)) |
| Embedded JetBrains Mono / Inter / Roboto assets | SIL Open Font License 1.1 / Apache-2.0 | Bundled UI typography |
