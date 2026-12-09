use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use oneclient_polyplus::gala_account::{
    self, DevAccessResult, GalaAccountSession,
};

static CLEANUP_FINISHED: AtomicBool = AtomicBool::new(false);
static CLEANUP_IN_FLIGHT: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CleanupDecision {
    SkipDeveloperAuthorized,
    SkipUncertainOrUnauthenticated,
    CleanNonDeveloperDevice,
}

#[derive(Debug, Default, Clone)]
pub(crate) struct DevArtifactTargets {
    pub dirs: Vec<PathBuf>,
    pub files: Vec<PathBuf>,
    pub windows_uninstall_reg_keys: Vec<String>,
}

impl DevArtifactTargets {
    pub(crate) fn any_filesystem_target_exists(&self) -> bool {
        self.dirs.iter().any(|p| p.exists()) || self.files.iter().any(|p| p.exists())
    }
}

pub(crate) fn decide_dev_cleanup(
    main_access: Option<&DevAccessResult>,
    dev_access: Option<&DevAccessResult>,
) -> CleanupDecision {
    let checks: Vec<&DevAccessResult> = [main_access, dev_access].into_iter().flatten().collect();

    // Never touch Dev if either Main or Dev belongs to an authorized developer.
    if checks
        .iter()
        .any(|result| matches!(result, DevAccessResult::Authorized(_)))
    {
        return CleanupDecision::SkipDeveloperAuthorized;
    }

    // Never guess when offline or if the backend returned a transient error.
    if checks
        .iter()
        .any(|result| matches!(result, DevAccessResult::NetworkError(_)))
    {
        return CleanupDecision::SkipUncertainOrUnauthenticated;
    }

    // Only delete when at least one authenticated Gala Account on this device
    // was explicitly verified by the server as NOT a developer.
    if checks
        .iter()
        .any(|result| matches!(result, DevAccessResult::Forbidden { .. }))
    {
        CleanupDecision::CleanNonDeveloperDevice
    } else {
        CleanupDecision::SkipUncertainOrUnauthenticated
    }
}

#[cfg(any(target_os = "macos", test))]
pub(crate) fn collect_macos_targets(home: &Path, org_dir: &Path) -> DevArtifactTargets {
    let dirs = vec![
        PathBuf::from("/Applications/Gala Client (Dev).app"),
        PathBuf::from("/Applications/Gala Client Dev.app"),
        home.join("Applications/Gala Client (Dev).app"),
        home.join("Applications/Gala Client Dev.app"),
        org_dir.join("Dev"),
        home.join("Library/Application Support/org.stsstudio.gala.dev"),
        home.join("Library/Application Support/Gala Client (Dev)"),
        home.join("Library/Caches/org.stsstudio.gala.dev"),
        home.join("Library/WebKit/org.stsstudio.gala.dev"),
        home.join("Library/Saved Application State/org.stsstudio.gala.dev.savedState"),
    ];
    let files = vec![home.join("Library/Preferences/org.stsstudio.gala.dev.plist")];
    DevArtifactTargets {
        dirs,
        files,
        windows_uninstall_reg_keys: Vec::new(),
    }
}

#[cfg(any(windows, test))]
pub(crate) fn collect_windows_targets(
    local_app_data: Option<&Path>,
    roaming_app_data: Option<&Path>,
    desktop: Option<&Path>,
    org_dir: Option<&Path>,
) -> DevArtifactTargets {
    let mut dirs = Vec::new();
    let mut files = Vec::new();

    if let Some(org) = org_dir {
        dirs.push(org.join("Dev"));
    }
    if let Some(local) = local_app_data {
        dirs.push(local.join("Programs/Gala Client (Dev)"));
        dirs.push(local.join("Gala Client (Dev)"));
        dirs.push(local.join("Programs/Gala Client Dev"));
        dirs.push(local.join("Gala Client Dev"));
        dirs.push(local.join("org.stsstudio.gala.dev"));
    }
    if let Some(roaming) = roaming_app_data {
        dirs.push(roaming.join("org.stsstudio.gala.dev"));
        dirs.push(roaming.join("Gala Client (Dev)"));
        let start_menu = roaming.join("Microsoft/Windows/Start Menu/Programs");
        dirs.push(start_menu.join("Gala Client (Dev)"));
        files.push(start_menu.join("Gala Client (Dev).lnk"));
        files.push(
            roaming.join("Microsoft/Internet Explorer/Quick Launch/User Pinned/TaskBar/Gala Client (Dev).lnk"),
        );
    }
    if let Some(desk) = desktop {
        files.push(desk.join("Gala Client (Dev).lnk"));
    }

    DevArtifactTargets {
        dirs,
        files,
        windows_uninstall_reg_keys: vec![
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Gala Client (Dev)"
                .to_string(),
            r"HKCU\Software\Gala Client (Dev)".to_string(),
            r"HKCU\Software\Classes\oneclient-dev".to_string(),
            r"HKCU\Software\Classes\galaclient-dev".to_string(),
        ],
    }
}

#[cfg(any(all(unix, not(target_os = "macos")), test))]
pub(crate) fn collect_linux_targets(
    data_dir: Option<&Path>,
    data_local_dir: Option<&Path>,
    org_dir: Option<&Path>,
) -> DevArtifactTargets {
    let mut dirs = Vec::new();
    let mut files = Vec::new();

    if let Some(org) = org_dir {
        dirs.push(org.join("Dev"));
    }
    if let Some(local) = data_local_dir {
        dirs.push(local.join("org.stsstudio.gala.dev"));
        dirs.push(local.join("Gala Client (Dev)"));
    }
    if let Some(data) = data_dir {
        let apps = data.join("applications");
        files.push(apps.join("oneclient-dev-url-handler.desktop"));
        files.push(apps.join("Gala Client (Dev).desktop"));
    }

    DevArtifactTargets {
        dirs,
        files,
        windows_uninstall_reg_keys: Vec::new(),
    }
}

fn current_platform_targets() -> Option<DevArtifactTargets> {
    let org_dir = oneclient_common::paths::data_dir()
        .ok()
        .and_then(|d| d.parent().map(Path::to_path_buf));

    #[cfg(target_os = "macos")]
    {
        let home = directories::BaseDirs::new()
            .map(|b| b.home_dir().to_path_buf())
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))?;
        let org = org_dir?;
        return Some(collect_macos_targets(&home, &org));
    }

    #[cfg(windows)]
    {
        let base = directories::BaseDirs::new();
        let local_app = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| base.as_ref().map(|b| b.data_local_dir().to_path_buf()));
        let roaming_app = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(|| base.as_ref().map(|b| b.data_dir().to_path_buf()));
        let desktop = directories::UserDirs::new().and_then(|u| u.desktop_dir().map(Path::to_path_buf));
        return Some(collect_windows_targets(
            local_app.as_deref(),
            roaming_app.as_deref(),
            desktop.as_deref(),
            org_dir.as_deref(),
        ));
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let base = directories::BaseDirs::new();
        let data_dir = base.as_ref().map(|b| b.data_dir().to_path_buf());
        let data_local_dir = base.as_ref().map(|b| b.data_local_dir().to_path_buf());
        return Some(collect_linux_targets(
            data_dir.as_deref(),
            data_local_dir.as_deref(),
            org_dir.as_deref(),
        ));
    }
}

#[cfg(windows)]
fn has_windows_dev_registry(targets: &DevArtifactTargets) -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    targets.windows_uninstall_reg_keys.iter().any(|key| {
        std::process::Command::new("reg")
            .args(["query", key])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .is_ok_and(|out| out.status.success())
    })
}

fn has_any_dev_artifacts(targets: &DevArtifactTargets) -> bool {
    if targets.any_filesystem_target_exists() {
        return true;
    }
    #[cfg(windows)]
    if has_windows_dev_registry(targets) {
        return true;
    }
    false
}

fn terminate_dev_process() {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("pkill")
            .args(["-TERM", "-f", r"Gala Client \(Dev\)\.app/Contents/MacOS/"])
            .output();
        std::thread::sleep(std::time::Duration::from_millis(300));
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("taskkill")
            .args(["/F", "/IM", "Gala Client (Dev).exe", "/T"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        std::thread::sleep(std::time::Duration::from_millis(350));
    }
}

pub(crate) fn remove_targets(targets: &DevArtifactTargets) -> usize {
    let mut removed = 0usize;

    for file in &targets.files {
        if file.exists() || file.symlink_metadata().is_ok() {
            match std::fs::remove_file(file) {
                Ok(()) => {
                    removed += 1;
                    tracing::info!(path = %file.display(), "removed unauthorized Gala Client (Dev) file");
                }
                Err(err) => {
                    tracing::warn!(path = %file.display(), %err, "failed to remove Gala Client (Dev) file");
                }
            }
        }
    }

    for dir in &targets.dirs {
        if dir.exists() || dir.symlink_metadata().is_ok() {
            match std::fs::remove_dir_all(dir) {
                Ok(()) => {
                    removed += 1;
                    tracing::info!(path = %dir.display(), "removed unauthorized Gala Client (Dev) directory");
                }
                Err(err) => {
                    tracing::warn!(path = %dir.display(), %err, "failed to remove Gala Client (Dev) directory");
                }
            }
        }
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        for key in &targets.windows_uninstall_reg_keys {
            if let Ok(out) = std::process::Command::new("reg")
                .args(["delete", key, "/f"])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                && out.status.success()
            {
                removed += 1;
                tracing::info!(registry_key = %key, "removed Gala Client (Dev) registry key");
            }
        }
    }

    removed
}

async fn evaluate_session(session: Option<&GalaAccountSession>) -> Option<DevAccessResult> {
    match session {
        Some(s) => Some(gala_account::check_dev_access_for_session(s).await),
        None => None,
    }
}

pub fn spawn_cleanup_check() {
    if cfg!(any(debug_assertions, feature = "dev-channel"))
        || oneclient_common::paths::is_dev_channel()
    {
        return;
    }

    if CLEANUP_FINISHED.load(Ordering::Relaxed) {
        return;
    }

    tokio::spawn(async {
        cleanup_if_confirmed_player().await;
    });
}

pub async fn cleanup_if_confirmed_player() {
    // Hard safety guard: only release non-dev Main builds ever touch Dev artifacts.
    if cfg!(any(debug_assertions, feature = "dev-channel"))
        || oneclient_common::paths::is_dev_channel()
    {
        return;
    }

    if CLEANUP_FINISHED.load(Ordering::Relaxed) {
        return;
    }

    if CLEANUP_IN_FLIGHT.swap(true, Ordering::SeqCst) {
        return;
    }

    struct InFlightGuard;
    impl Drop for InFlightGuard {
        fn drop(&mut self) {
            CLEANUP_IN_FLIGHT.store(false, Ordering::SeqCst);
        }
    }
    let _guard = InFlightGuard;

    let Some(targets) = current_platform_targets() else {
        return;
    };

    if !has_any_dev_artifacts(&targets) {
        return;
    }

    let dev_session = gala_account::load_dev_channel();
    let main_session = gala_account::load();

    // Check Dev's own session first so a developer running an alt in Main is still protected.
    let dev_access = evaluate_session(dev_session.as_ref()).await;
    if matches!(
        dev_access,
        Some(DevAccessResult::Authorized(_) | DevAccessResult::NetworkError(_))
    ) {
        if matches!(dev_access, Some(DevAccessResult::Authorized(_))) {
            CLEANUP_FINISHED.store(true, Ordering::Relaxed);
        }
        return;
    }

    let main_access = evaluate_session(main_session.as_ref()).await;
    match decide_dev_cleanup(main_access.as_ref(), dev_access.as_ref()) {
        CleanupDecision::SkipDeveloperAuthorized => {
            CLEANUP_FINISHED.store(true, Ordering::Relaxed);
        }
        CleanupDecision::SkipUncertainOrUnauthenticated => {}
        CleanupDecision::CleanNonDeveloperDevice => {
            tracing::info!("confirmed non-developer player device; removing Gala Client (Dev) artifacts");
            tokio::task::spawn_blocking(move || {
                terminate_dev_process();
                let removed = remove_targets(&targets);
                tracing::info!(removed, "completed Gala Client (Dev) cleanup");
            })
            .await
            .ok();
            CLEANUP_FINISHED.store(true, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_session(username: &str) -> GalaAccountSession {
        GalaAccountSession {
            token: "tok".to_string(),
            gala_username: username.to_string(),
            email: "user@example.com".to_string(),
            nexgems: 0,
            avatar_url: None,
            last_login_at: None,
            devices: Vec::new(),
        }
    }

    fn forbidden(username: &str) -> DevAccessResult {
        DevAccessResult::Forbidden {
            username: Some(username.to_string()),
            message: "forbidden".to_string(),
        }
    }

    #[test]
    fn developer_in_either_channel_never_triggers_cleanup() {
        let auth = DevAccessResult::Authorized(sample_session("YughX"));
        assert_eq!(
            decide_dev_cleanup(Some(&auth), None),
            CleanupDecision::SkipDeveloperAuthorized
        );
        assert_eq!(
            decide_dev_cleanup(Some(&forbidden("PlayerAlt")), Some(&auth)),
            CleanupDecision::SkipDeveloperAuthorized
        );
        assert_eq!(
            decide_dev_cleanup(None, Some(&auth)),
            CleanupDecision::SkipDeveloperAuthorized
        );
    }

    #[test]
    fn offline_or_unauthenticated_sessions_never_trigger_cleanup() {
        let net_err = DevAccessResult::NetworkError("timeout".to_string());
        assert_eq!(
            decide_dev_cleanup(None, None),
            CleanupDecision::SkipUncertainOrUnauthenticated
        );
        assert_eq!(
            decide_dev_cleanup(
                Some(&DevAccessResult::Unauthenticated),
                Some(&DevAccessResult::Unauthenticated),
            ),
            CleanupDecision::SkipUncertainOrUnauthenticated
        );
        assert_eq!(
            decide_dev_cleanup(Some(&net_err), None),
            CleanupDecision::SkipUncertainOrUnauthenticated
        );
        assert_eq!(
            decide_dev_cleanup(Some(&forbidden("Player")), Some(&net_err)),
            CleanupDecision::SkipUncertainOrUnauthenticated
        );
    }

    #[test]
    fn verified_non_developer_player_triggers_cleanup() {
        let player_forbidden = forbidden("Hunain");
        assert_eq!(
            decide_dev_cleanup(Some(&player_forbidden), None),
            CleanupDecision::CleanNonDeveloperDevice
        );
        assert_eq!(
            decide_dev_cleanup(
                Some(&player_forbidden),
                Some(&DevAccessResult::Unauthenticated),
            ),
            CleanupDecision::CleanNonDeveloperDevice
        );
        assert_eq!(
            decide_dev_cleanup(Some(&player_forbidden), Some(&player_forbidden)),
            CleanupDecision::CleanNonDeveloperDevice
        );
        assert_eq!(
            decide_dev_cleanup(None, Some(&player_forbidden)),
            CleanupDecision::CleanNonDeveloperDevice
        );
    }

    #[test]
    fn macos_and_windows_targets_never_touch_main_paths() {
        let mac = collect_macos_targets(
            Path::new("/Users/tester"),
            Path::new("/Users/tester/Library/Application Support/GalaClient"),
        );
        assert!(
            mac.dirs
                .iter()
                .all(|d| !d.ends_with("Gala Client.app") && !d.ends_with("Main"))
        );
        assert!(
            mac.dirs
                .iter()
                .any(|d| d == Path::new("/Users/tester/Library/Application Support/GalaClient/Dev"))
        );

        let win = collect_windows_targets(
            Some(Path::new(r"C:\Users\tester\AppData\Local")),
            Some(Path::new(r"C:\Users\tester\AppData\Roaming")),
            Some(Path::new(r"C:\Users\tester\Desktop")),
            Some(Path::new(r"C:\Users\tester\AppData\Roaming\GalaClient")),
        );
        assert!(win.dirs.iter().all(|d| {
            let s = d.to_string_lossy();
            s.contains("Dev") || s.contains("gala.dev")
        }));
        assert!(win.files.iter().all(|f| f.to_string_lossy().contains("(Dev)")));
        assert!(
            win.windows_uninstall_reg_keys
                .iter()
                .all(|k| k.contains("(Dev)") || k.ends_with("-dev"))
        );
    }

    #[test]
    fn remove_targets_deletes_only_listed_dev_artifacts_and_preserves_main() {
        struct Guard(PathBuf);
        impl Drop for Guard {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let unique = format!(
            "gala_dev_cleanup_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let root = std::env::temp_dir().join(unique);
        std::fs::create_dir_all(&root).unwrap();
        let _guard = Guard(root.clone());

        let org = root.join("GalaClient");
        let main_dir = org.join("Main");
        let dev_dir = org.join("Dev");
        let app_dev = root.join("Applications/Gala Client (Dev).app");
        let app_main = root.join("Applications/Gala Client.app");
        let plist_dev = root.join("Library/Preferences/org.stsstudio.gala.dev.plist");

        std::fs::create_dir_all(main_dir.join("clusters")).unwrap();
        std::fs::write(main_dir.join("gala_account.json"), "{}").unwrap();
        std::fs::create_dir_all(dev_dir.join("clusters")).unwrap();
        std::fs::write(dev_dir.join("settings.json"), "{}").unwrap();
        std::fs::create_dir_all(app_dev.join("Contents/MacOS")).unwrap();
        std::fs::create_dir_all(app_main.join("Contents/MacOS")).unwrap();
        std::fs::create_dir_all(plist_dev.parent().unwrap()).unwrap();
        std::fs::write(&plist_dev, "plist").unwrap();

        let targets = DevArtifactTargets {
            dirs: vec![dev_dir.clone(), app_dev.clone()],
            files: vec![plist_dev.clone()],
            windows_uninstall_reg_keys: Vec::new(),
        };

        assert!(targets.any_filesystem_target_exists());
        let removed = remove_targets(&targets);
        assert_eq!(removed, 3);
        assert!(!dev_dir.exists());
        assert!(!app_dev.exists());
        assert!(!plist_dev.exists());
        assert!(main_dir.join("gala_account.json").is_file());
        assert!(app_main.exists());
    }
}
