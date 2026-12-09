// Modified by STS Studio - 2026
use std::cell::Cell;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use cargo_packager_updater::{Config, Error, Update, UpdaterBuilder, WindowsConfig, check_update};
use oneclient_events::{Choice, EventBus, Prompt};
use oneclient_java::{HostArch, HostOs, HostTarget};
use uuid::Uuid;

use crate::constants::{LEGACY_UPDATER_PUBKEY, RELEASES_URL, UPDATER_ENDPOINT, UPDATER_PUBKEY};
use crate::i18n::{t, tf};

pub const UPDATE_CHOICE_INSTALL: &str = "update.install";

enum UpdateAnswer {
    Install,
}

fn update_prompt(version: &str) -> Prompt<UpdateAnswer> {
    Prompt::new(
        t("oneclient.updater.available.title"),
        tf("oneclient.updater.prompt.body", &[&version]),
    )
    .option(
        Choice::primary(UPDATE_CHOICE_INSTALL, t("oneclient.updater.prompt.install")),
        UpdateAnswer::Install,
    )
    .dismiss(t("oneclient.updater.prompt.not_now"))
}

const PROGRESS_STEP: u64 = 256 * 1024;
const RETRY_DELAYS_SECS: [u64; 4] = [0, 15, 45, 120];
const PERIODIC_INTERVAL: Duration = Duration::from_secs(3600);

static CHECK_LOCK: LazyLock<tokio::sync::Mutex<()>> = LazyLock::new(|| tokio::sync::Mutex::new(()));
static PERIODIC_STARTED: AtomicBool = AtomicBool::new(false);

pub fn spawn_update_check(auto_install: bool, events: EventBus) {
    let periodic_events = events.clone();
    tokio::spawn(async move {
        let Ok(_guard) = CHECK_LOCK.try_lock() else {
            return;
        };
        for (attempt, delay_secs) in RETRY_DELAYS_SECS.into_iter().enumerate() {
            if delay_secs > 0 {
                tokio::time::sleep(Duration::from_secs(delay_secs)).await;
            }
            match run_check(auto_install, &events).await {
                Ok(_) => break,
                Err(err) => {
                    tracing::warn!(attempt = attempt + 1, "update check failed: {err:#}");
                }
            }
        }
    });

    if auto_install
        && PERIODIC_STARTED
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    {
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(PERIODIC_INTERVAL).await;
                let Ok(_guard) = CHECK_LOCK.try_lock() else {
                    continue;
                };
                if let Err(err) = run_check(true, &periodic_events).await {
                    tracing::warn!("periodic update check failed: {err:#}");
                }
            }
        });
    }
}

pub fn spawn_manual_update_check(events: EventBus) {
    tokio::spawn(async move {
        let _guard = CHECK_LOCK.lock().await;
        match run_check(false, &events).await {
            Ok(true) => {}
            Ok(false) => {
                events
                    .notify("Gala Client is up to date")
                    .body(format!("You are running v{}.", env!("CARGO_PKG_VERSION")))
                    .info()
                    .send();
            }
            Err(err) => {
                tracing::warn!("manual update check failed: {err:#}");
                events
                    .notify("Update check failed")
                    .body(err.to_string())
                    .error()
                    .send();
            }
        }
    });
}

/// Debug-only drives the full auto-update UX
pub fn spawn_simulated_update() {
    tokio::spawn(async move {
        if let Err(err) = run_simulated_update().await {
            tracing::warn!("simulated update failed: {err:#}");
        }
    });
}

async fn run_simulated_update() -> anyhow::Result<()> {
    const FAKE_VERSION: &str = "9999.9999.9999";
    const FAKE_TOTAL: u64 = 48 * 1024 * 1024;

    let events = crate::launcher::state()?.services.events.clone();

    if events.ask(update_prompt(FAKE_VERSION)).await?.is_none() {
        tracing::info!("user declined simulated update");
        return Ok(());
    }

    let progress_id = Uuid::new_v4();
    let label = tf("oneclient.updater.downloading", &[&FAKE_VERSION]);

    let mut downloaded = 0u64;
    events.progress(progress_id, &label, downloaded, FAKE_TOTAL);
    while downloaded < FAKE_TOTAL {
        downloaded = (downloaded + PROGRESS_STEP * 8).min(FAKE_TOTAL);
        events.progress(progress_id, &label, downloaded, FAKE_TOTAL);
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }

    events.finish_progress(
        progress_id,
        t("oneclient.updater.finished.title"),
        tf("oneclient.updater.finished.body", &[&FAKE_VERSION]),
    );

    Ok(())
}

async fn run_check(auto_install: bool, events: &EventBus) -> anyhow::Result<bool> {
    // `check_update` performs a blocking HTTP request so offload it to a thread pool
    let Some(mut update) = tokio::task::spawn_blocking(check_for_update).await?? else {
        tracing::info!("no update available");
        return Ok(false);
    };
    select_pubkey(&mut update);

    tracing::info!("update available: {}", update.version);

    // cargo-packager-updater can only replace an AppImage in place deb/rpm installs live
    // under a package-managed path that an install would fail on or clobber
    if !can_self_update() {
        tracing::info!("install is not self-updatable (non-AppImage Linux); notifying only");
        notify_manual_update(events, &update.version);
        return Ok(true);
    }

    if !auto_install && events.ask(update_prompt(&update.version)).await?.is_none() {
        tracing::info!("user declined update {}", update.version);
        return Ok(true);
    }

    download_and_install(update, events.clone()).await?;
    Ok(true)
}

fn notify_manual_update(events: &EventBus, version: &str) {
    events
        .notify(t("oneclient.updater.available.title"))
        .body(tf(
            "oneclient.updater.manual.body",
            &[&version, &RELEASES_URL],
        ))
        .link(RELEASES_URL)
        .send();
}

/// Debug-only shows the notify-only toast that non-self-updatable installs get
pub fn simulate_manual_update_toast() {
    match crate::launcher::state() {
        Ok(state) => notify_manual_update(&state.services.events, "9999.9999.9999"),
        Err(err) => tracing::warn!("simulated update toast failed: {err:#}"),
    }
}

fn can_self_update() -> bool {
    if cfg!(debug_assertions) {
        return false;
    }

    if std::env::var_os("ONECLIENT_DISABLE_AUTOUPDATE")
        .is_some_and(|val| val.eq_ignore_ascii_case("1"))
    {
        return false;
    }

    #[cfg(target_os = "linux")]
    {
        std::env::var_os("APPIMAGE").is_some()
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

fn check_for_update() -> anyhow::Result<Option<Update>> {
    let current: cargo_packager_updater::semver::Version = env!("CARGO_PKG_VERSION").parse()?;
    let config = Config {
        endpoints: vec![UPDATER_ENDPOINT.parse()?],
        pubkey: UPDATER_PUBKEY.into(),
        // The NSIS installer recreates the desktop and start menu shortcuts on every passive
        // install unless told not to, which brings back a shortcut the user deleted
        windows: Some(WindowsConfig {
            installer_args: Some(vec!["/NS".into()]),
            ..Default::default()
        }),
    };

    if let Some(target) = native_update_target(HostTarget::CURRENT, HostTarget::native().arch) {
        let native = UpdaterBuilder::new(current.clone(), config.clone())
            .target(target)
            .build()?
            .check();
        match native {
            Err(Error::TargetNotFound(_)) => {
                tracing::info!(
                    target,
                    "release has no native build, keeping this architecture"
                );
            }
            result => return Ok(result?),
        }
    }

    Ok(check_update(current, config)?)
}

/// The 8 byte minisign key id inside a base64 wrapped public key or signature file
fn key_id(wrapped: &str) -> Option<[u8; 8]> {
    use base64::Engine as _;
    let engine = base64::engine::general_purpose::STANDARD;
    let text = String::from_utf8(engine.decode(wrapped.trim()).ok()?).ok()?;
    let payload = engine.decode(text.lines().nth(1)?.trim()).ok()?;
    payload.get(2..10)?.try_into().ok()
}

/// The embedded public key whose id the release signature was stamped with
fn pubkey_for(signature: &str) -> Option<&'static str> {
    let signed_with = key_id(signature)?;
    [UPDATER_PUBKEY, LEGACY_UPDATER_PUBKEY]
        .into_iter()
        .find(|pubkey| key_id(pubkey) == Some(signed_with))
}

/// Verifies with the key the release was signed for, so builds that shipped the mistyped
/// key id and builds with the right one both accept the same feed
fn select_pubkey(update: &mut Update) {
    if let Some(pubkey) = pubkey_for(&update.signature) {
        update.config.pubkey = pubkey.into();
    }
}

fn native_update_target(built_for: HostTarget, native: HostArch) -> Option<&'static str> {
    match (built_for.os, built_for.arch, native) {
        (HostOs::Windows, HostArch::X86_64, HostArch::Aarch64) => Some("windows-aarch64"),
        _ => None,
    }
}

async fn download_and_install(update: Update, events: EventBus) -> anyhow::Result<()> {
    let progress_id = Uuid::new_v4();
    let version = update.version.clone();
    let label = tf("oneclient.updater.downloading", &[&version]);

    events.progress(progress_id, &label, 0, 0);

    tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
        let downloaded = Cell::new(0u64);
        let last_sent = Cell::new(0u64);

        let version_for_fail = version.clone();
        let events_for_fail = events.clone();
        let bytes = match update.download_extended(
            |chunk, total| {
                let now = downloaded.get() + chunk as u64;
                downloaded.set(now);
                let total = total.unwrap_or(0);

                if now == chunk as u64
                    || (total > 0 && now >= total)
                    || now - last_sent.get() >= PROGRESS_STEP
                {
                    last_sent.set(now);
                    events.progress(progress_id, &label, now, total);
                }
            },
            || {},
        ) {
            Ok(bytes) => bytes,
            Err(err) => {
                events_for_fail.fail_progress(
                    progress_id,
                    t("oneclient.updater.failed.title"),
                    tf("oneclient.updater.manual.body", &[&version_for_fail, &RELEASES_URL]),
                );
                return Err(err.into());
            }
        };

        let total = downloaded.get().max(1);
        events.progress(progress_id, &label, total, total);

        if let Err(err) = install(&update, bytes) {
            events.fail_progress(
                progress_id,
                t("oneclient.updater.failed.title"),
                tf("oneclient.updater.manual.body", &[&version, &RELEASES_URL]),
            );
            return Err(err);
        }

        // Converts the same download card into its finished state rather than adding a second
        events.finish_progress(
            progress_id,
            t("oneclient.updater.finished.title"),
            tf("oneclient.updater.finished.body", &[&version]),
        );
        Ok(())
    })
    .await??;

    tracing::info!("update installed; restart to apply");
    Ok(())
}

#[cfg(windows)]
fn install(update: &Update, bytes: Vec<u8>) -> anyhow::Result<()> {
    use cargo_packager_updater::UpdateFormat;

    if !matches!(update.format, UpdateFormat::Nsis) {
        return Ok(update.install(bytes)?);
    }

    let temp = std::env::temp_dir();
    remove_leftover_installers(&temp);

    let installer = temp.join(format!("{INSTALLER_PREFIX}{}.exe", Uuid::new_v4()));
    let started = std::fs::write(&installer, &bytes)
        .map_err(anyhow::Error::from)
        .and_then(|()| shell_execute(&installer, &command_line(&installer_args(update))));
    if let Err(err) = started {
        let _ = std::fs::remove_file(&installer);
        return Err(err.context("installer failed to start"));
    }

    crate::ipc::send(crate::ipc::IpcCommand::Quit);
    Ok(())
}

#[cfg(windows)]
const INSTALLER_PREFIX: &str = "gala-update-";

#[cfg(windows)]
fn remove_leftover_installers(dir: &std::path::Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(INSTALLER_PREFIX) && name.ends_with(".exe") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

#[cfg(windows)]
fn installer_args(update: &Update) -> Vec<String> {
    let win_config = update.config.windows.clone().unwrap_or_default();
    win_config
        .install_mode
        .unwrap_or_default()
        .nsis_args()
        .iter()
        .map(|arg| (*arg).to_string())
        .chain(win_config.installer_args.unwrap_or_default())
        .collect()
}

#[cfg(windows)]
fn command_line(args: &[String]) -> String {
    let quote = |arg: &String| {
        if !arg.is_empty() && !arg.contains([' ', '\t', '"']) {
            return arg.clone();
        }
        let mut quoted = String::from('"');
        let mut slashes = 0;
        for c in arg.chars() {
            if c == '\\' {
                slashes += 1;
                continue;
            }
            let escapes = if c == '"' { slashes * 2 + 1 } else { slashes };
            quoted.extend(std::iter::repeat_n('\\', escapes));
            quoted.push(c);
            slashes = 0;
        }
        quoted.extend(std::iter::repeat_n('\\', slashes * 2));
        quoted.push('"');
        quoted
    };
    args.iter().map(quote).collect::<Vec<_>>().join(" ")
}

#[cfg(windows)]
fn shell_execute(file: &std::path::Path, parameters: &str) -> anyhow::Result<()> {
    use windows::Win32::UI::Shell::{
        SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW,
    };
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{HSTRING, PCWSTR, w};

    let file = HSTRING::from(file);
    let parameters = HSTRING::from(parameters);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: w!("open"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(parameters.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info) }?;
    Ok(())
}

#[cfg(not(windows))]
fn install(update: &Update, bytes: Vec<u8>) -> anyhow::Result<()> {
    Ok(update.install(bytes)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signature_stamped_with(id: [u8; 8]) -> String {
        use base64::Engine as _;
        let engine = base64::engine::general_purpose::STANDARD;
        let mut payload = b"ED".to_vec();
        payload.extend_from_slice(&id);
        payload.extend_from_slice(&[7; 64]);
        engine.encode(format!("untrusted comment: test\n{}\n", engine.encode(payload)))
    }

    #[test]
    fn the_two_embedded_keys_differ_only_in_their_key_id() {
        let current = key_id(UPDATER_PUBKEY).expect("current key id");
        let legacy = key_id(LEGACY_UPDATER_PUBKEY).expect("legacy key id");
        assert_ne!(current, legacy);
        assert_eq!(current, [0x1f, 0x22, 0xed, 0xdd, 0x5f, 0x4b, 0x37, 0xc6]);
    }

    #[test]
    fn a_release_signature_selects_the_key_it_was_stamped_for() {
        for pubkey in [UPDATER_PUBKEY, LEGACY_UPDATER_PUBKEY] {
            let signature = signature_stamped_with(key_id(pubkey).unwrap());
            assert_eq!(pubkey_for(&signature), Some(pubkey));
        }
        assert_eq!(pubkey_for(&signature_stamped_with([9; 8])), None);
        assert_eq!(pubkey_for("not base64"), None);
    }

    #[test]
    fn only_an_emulated_windows_x64_build_moves_to_arm64() {
        let target = |os, arch, native| native_update_target(HostTarget { arch, os }, native);
        let (x64, arm64) = (HostArch::X86_64, HostArch::Aarch64);

        assert_eq!(target(HostOs::Windows, x64, arm64), Some("windows-aarch64"));
        assert_eq!(target(HostOs::Windows, x64, x64), None);
        assert_eq!(target(HostOs::Windows, arm64, arm64), None);
        assert_eq!(target(HostOs::MacOs, x64, arm64), None);
    }
}
