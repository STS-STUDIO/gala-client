pub const WINDOW_APP_ID: &str = if cfg!(feature = "dev-channel") {
    "gala_client_dev"
} else {
    "gala_client"
};
pub const WINDOW_TITLE: &str = if cfg!(feature = "dev-channel") {
    "Gala Client (Dev)"
} else {
    "Gala Client"
};

/// Public half of `~/.tauri/gala-updater.key` (minisign key id `C6374B5FDDED221F`).
pub const UPDATER_PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEM2Mzc0QjVGRERFRDIyMUYKUldRZkl1M2RYMHMzeG5PcFZ6RWRFNEhraHhualdzSTg0aFU1S3FtUk9ORXV3am1NdXVRUG04UkMK";
/// Every build up to 0.70.18 shipped this copy of the key with one mistyped character
/// (`RWQF…` instead of `RWQf…`): same public key bytes but the wrong key id, so those
/// builds rejected every update with "signature was created with a different key".
/// The feed can still carry signatures stamped with this id so they can update, and this
/// build accepts either one (see `updater::select_pubkey`).
pub const LEGACY_UPDATER_PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEM2Mzc0QjVGRERFRDIyMUYKUldRRkl1M2RYMHMzeG5PcFZ6RWRFNEhraHhualdzSTg0aFU1S3FtUk9ORXV3am1NdXVRUG04UkMK";
pub const UPDATER_ENDPOINT: &str = if cfg!(feature = "dev-channel") {
    if cfg!(target_os = "windows") {
        "https://galaclient.com/latest-dev-windows.json"
    } else if cfg!(target_os = "macos") {
        "https://galaclient.com/latest-dev-macos.json"
    } else {
        "https://galaclient.com/latest-dev.json"
    }
} else if cfg!(target_os = "windows") {
    "https://galaclient.com/latest-windows.json"
} else if cfg!(target_os = "macos") {
    "https://galaclient.com/latest-macos.json"
} else {
    "https://galaclient.com/latest.json"
};
pub const RELEASES_URL: &str = "https://galaclient.com/download";
