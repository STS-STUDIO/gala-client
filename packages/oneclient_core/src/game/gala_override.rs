// Modified by STS Studio - 2026
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use oneclient_cluster::Cluster;
use oneclient_common::domain::GameLoader;
use oneclient_common::paths;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::AsyncReadExt;

const BACKUP_DIR_NAME: &str = ".gala-backup-mods";
const MANIFEST_FILE_NAME: &str = ".manifest.json";
const STAMP_FILE_NAME: &str = ".gala-client-stamp";
const KOTLIN_JAR: &str = "fabric-language-kotlin-1.14.4+kotlin.2.5.0.jar";
const VERIFIED_CACHE_FILE_NAME: &str = ".verified-cache.json";
const CLIENT_CDN_BASE: &str = if oneclient_common::paths::is_dev_channel() {
    "https://galaclient.com/download/client-dev"
} else {
    "https://galaclient.com/download/client"
};
const CLIENT_MANIFEST_NAME: &str = if oneclient_common::paths::is_dev_channel() {
    "client-manifest-dev.json"
} else {
    "client-manifest.json"
};

#[derive(Debug, Clone, PartialEq, Eq)]
struct GalaTargets {
    gala_client: String,
    oneconfig: String,
    polycompose: String,
    evergreenhud: String,
    kotlin: String,
}

#[derive(Default, Serialize, Deserialize)]
struct OverrideManifest {
    mods_dir: PathBuf,
    injected: Vec<String>,
    backed_up: Vec<String>,
}

fn static_targets(
    gala_client: &str,
    oneconfig: &str,
    polycompose: &str,
    evergreenhud: &str,
) -> GalaTargets {
    GalaTargets {
        gala_client: gala_client.to_string(),
        oneconfig: oneconfig.to_string(),
        polycompose: polycompose.to_string(),
        evergreenhud: evergreenhud.to_string(),
        kotlin: KOTLIN_JAR.to_string(),
    }
}

fn is_safe_jar_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
        && name.ends_with(".jar")
}

fn parse_manifest_targets(
    v: &serde_json::Value,
    mc_ver: &str,
) -> Option<GalaTargets> {
    let targets = v.get("targets")?.as_object()?;
    let matched = targets.get(mc_ver).or_else(|| {
        targets
            .iter()
            .filter(|(k, _)| {
                mc_ver == *k
                    || mc_ver
                        .strip_prefix(k.as_str())
                        .is_some_and(|rest| rest.starts_with('.'))
            })
            .max_by_key(|(k, _)| k.len())
            .map(|(_, obj)| obj)
    })?;

    let gala_client = matched.get("gala_client")?.as_str()?.trim();
    let oneconfig = matched.get("oneconfig")?.as_str()?.trim();
    let polycompose = matched.get("polycompose")?.as_str()?.trim();
    let evergreenhud = matched.get("evergreenhud")?.as_str()?.trim();
    let kotlin = matched
        .get("kotlin")
        .and_then(|s| s.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(KOTLIN_JAR);

    if ![gala_client, oneconfig, polycompose, evergreenhud, kotlin]
        .into_iter()
        .all(is_safe_jar_name)
    {
        return None;
    }

    Some(GalaTargets {
        gala_client: gala_client.to_string(),
        oneconfig: oneconfig.to_string(),
        polycompose: polycompose.to_string(),
        evergreenhud: evergreenhud.to_string(),
        kotlin: kotlin.to_string(),
    })
}

fn builtin_targets_for_mc(mc_ver: &str) -> Option<GalaTargets> {
    if mc_ver.starts_with("26.4") {
        Some(static_targets(
            "gala-client-26.4.jar",
            "OneConfig-26.4-fabric-1.11.2.jar",
            "polycompose-26.4-fabric-3.1.5.jar",
            "evergreenhud-3.10.4+26.4.jar",
        ))
    } else if mc_ver.starts_with("26.3") {
        Some(static_targets(
            "gala-client-26.3.jar",
            "OneConfig-26.3-fabric-1.11.2.jar",
            "polycompose-26.3-fabric-3.1.5.jar",
            "evergreenhud-3.10.3+26.3.jar",
        ))
    } else if mc_ver.starts_with("26.2") {
        Some(static_targets(
            "gala-client-26.2.jar",
            "OneConfig-26.2-fabric-1.11.2.jar",
            "polycompose-26.2-fabric-3.1.5.jar",
            "evergreenhud-3.10.3+26.2.jar",
        ))
    } else if mc_ver.starts_with("26.1") {
        Some(static_targets(
            "gala-client-26.1.jar",
            "OneConfig-26.1-fabric-1.11.2.jar",
            "polycompose-26.1-fabric-3.1.5.jar",
            "evergreenhud-3.10.3+26.1.jar",
        ))
    } else if mc_ver.starts_with("1.21.11") {
        Some(static_targets(
            "gala-client-1.21.11.jar",
            "OneConfig-1.21.11-fabric-1.11.2.jar",
            "polycompose-1.21.11-fabric-3.1.5.jar",
            "evergreenhud-3.10.3+1.21.11.jar",
        ))
    } else if mc_ver.starts_with("1.21.10") {
        Some(static_targets(
            "gala-client-1.21.10.jar",
            "OneConfig-1.21.10-fabric-1.11.0.jar",
            "polycompose-1.21.10-fabric-3.1.3.jar",
            "evergreenhud-3.10.3+1.21.10.jar",
        ))
    } else if mc_ver.starts_with("1.21.8") {
        Some(static_targets(
            "gala-client-1.21.8.jar",
            "OneConfig-1.21.8-fabric-1.11.0.jar",
            "polycompose-1.21.8-fabric-3.1.3.jar",
            "evergreenhud-3.10.3+1.21.8.jar",
        ))
    } else if mc_ver.starts_with("1.21.5") {
        Some(static_targets(
            "gala-client-1.21.5.jar",
            "OneConfig-1.21.5-fabric-1.11.0.jar",
            "polycompose-1.21.5-fabric-3.1.3.jar",
            "evergreenhud-3.10.3+1.21.5.jar",
        ))
    } else if mc_ver.starts_with("1.21.4") {
        Some(static_targets(
            "gala-client-1.21.4.jar",
            "OneConfig-1.21.4-fabric-1.11.0.jar",
            "polycompose-1.21.4-fabric-3.1.3.jar",
            "evergreenhud-3.10.3+1.21.4.jar",
        ))
    } else if mc_ver.starts_with("1.21.1") || mc_ver == "1.21" || mc_ver.starts_with("1.21.0") {
        Some(static_targets(
            "gala-client-1.21.1.jar",
            "OneConfig-1.21.1-fabric-1.11.2.jar",
            "polycompose-1.21.1-fabric-3.1.5.jar",
            "evergreenhud-3.10.3+1.21.1.jar",
        ))
    } else if mc_ver.starts_with("1.8.9") {
        Some(static_targets(
            "gala-client-1.8.9.jar",
            "OneConfig-1.8.9-ornithe-1.11.2.jar",
            "polycompose-1.8.9-ornithe-3.1.5.jar",
            "evergreenhud-3.10.3+1.8.9.jar",
        ))
    } else {
        None
    }
}

fn load_cached_manifest_json() -> Option<serde_json::Value> {
    let data = paths::data_dir().ok()?;
    let path = data.join("gala-client").join(CLIENT_MANIFEST_NAME);
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn resolve_targets_for_mc(
    mc_ver: &str,
    manifest_json: Option<&serde_json::Value>,
) -> Option<GalaTargets> {
    if let Some(json) = manifest_json
        && let Some(dynamic) = parse_manifest_targets(json, mc_ver)
    {
        return Some(dynamic);
    }
    builtin_targets_for_mc(mc_ver)
}

fn parse_dotted_version(raw: &str) -> Option<Vec<u64>> {
    let core = raw.split(['+', '-']).next()?.trim_end_matches(".jar");
    if core.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    for seg in core.split('.') {
        parts.push(seg.parse::<u64>().ok()?);
    }
    if parts.is_empty() { None } else { Some(parts) }
}

fn cmp_semver(a: &[u64], b: &[u64]) -> std::cmp::Ordering {
    let len = a.len().max(b.len());
    for i in 0..len {
        let av = *a.get(i).unwrap_or(&0);
        let bv = *b.get(i).unwrap_or(&0);
        match av.cmp(&bv) {
            std::cmp::Ordering::Equal => continue,
            ord => return ord,
        }
    }
    std::cmp::Ordering::Equal
}

fn extract_oneconfig_version(fname: &str) -> Option<Vec<u64>> {
    for marker in ["-fabric-", "-ornithe-"] {
        if let Some(pos) = fname.find(marker) {
            return parse_dotted_version(&fname[pos + marker.len()..]);
        }
    }
    None
}

fn extract_polycompose_version(fname: &str) -> Option<Vec<u64>> {
    let lower = fname.to_ascii_lowercase();
    if lower.starts_with("compose-bundle-") {
        return Some(vec![2, 1, 0]);
    }
    extract_oneconfig_version(fname)
}

fn extract_evergreenhud_version(fname: &str) -> Option<Vec<u64>> {
    let rest = fname.strip_prefix("evergreenhud-")?;
    if !rest.contains('+') {
        return Some(vec![0, 0, 0]);
    }
    parse_dotted_version(rest)
}

fn extract_kotlin_version(fname: &str) -> Option<Vec<u64>> {
    let rest = fname.strip_prefix("fabric-language-kotlin-")?;
    parse_dotted_version(rest)
}

fn jar_meets_or_exceeds(
    found_fname: &str,
    target_fname: &str,
    extractor: fn(&str) -> Option<Vec<u64>>,
) -> bool {
    if found_fname == target_fname {
        return true;
    }
    match (extractor(found_fname), extractor(target_fname)) {
        (Some(f), Some(t)) => cmp_semver(&f, &t) != std::cmp::Ordering::Less,
        _ => false,
    }
}

fn find_bundled_resources_dir(required_jar: &str) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        if let Some(contents_dir) = exe_dir.parent() {
            candidates.push(contents_dir.join("Resources").join("gala-client"));
        }
        candidates.push(exe_dir.join("resources").join("gala-client"));
        candidates.push(exe_dir.join("gala-client"));
    }
    candidates.push(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../gala-modrinth-test/apps/app/resources/gala-client"),
    );
    candidates
        .into_iter()
        .find(|dir| dir.join(required_jar).is_file())
}

fn find_resources_dir(required_jar: &str) -> Option<PathBuf> {
    if let Ok(data) = paths::data_dir() {
        let dir = data.join("gala-client");
        if dir.join(required_jar).is_file() {
            return Some(dir);
        }
    }
    if let Some(dir) = find_bundled_resources_dir(required_jar) {
        return Some(dir);
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ManifestEntry {
    size: u64,
    sha256: Option<String>,
}

fn parse_manifest_files(v: &serde_json::Value) -> Option<HashMap<String, ManifestEntry>> {
    let files = v.get("files")?;
    let mut map = HashMap::new();
    if let Some(arr) = files.as_array() {
        for entry in arr {
            if let (Some(name), Some(size)) = (
                entry.get("file").and_then(|f| f.as_str()),
                entry.get("size").and_then(|s| s.as_u64()),
            ) {
                let sha256 = entry
                    .get("sha256")
                    .and_then(|h| h.as_str())
                    .map(|h| h.trim().to_ascii_lowercase())
                    .filter(|h| !h.is_empty());
                map.insert(name.to_string(), ManifestEntry { size, sha256 });
            }
        }
    } else if let Some(obj) = files.as_object() {
        for (name, entry) in obj {
            if let Some(size) = entry.get("size").and_then(|s| s.as_u64()) {
                let sha256 = entry
                    .get("sha256")
                    .and_then(|h| h.as_str())
                    .map(|h| h.trim().to_ascii_lowercase())
                    .filter(|h| !h.is_empty());
                map.insert(name.clone(), ManifestEntry { size, sha256 });
            }
        }
    }
    Some(map)
}

async fn compute_file_sha256_hex(path: &Path) -> std::io::Result<String> {
    let mut file = tokio::fs::File::open(path).await?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

#[derive(Default, Serialize, Deserialize, Clone)]
struct VerifiedCacheEntry {
    size: u64,
    mtime_secs: u64,
    mtime_nanos: u32,
    sha256: String,
}

fn meta_mtime_parts(meta: &fs::Metadata) -> Option<(u64, u32)> {
    let d = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some((d.as_secs(), d.subsec_nanos()))
}

async fn file_matches_manifest(
    path: &Path,
    fname: &str,
    expected: Option<&ManifestEntry>,
    cache: &HashMap<String, VerifiedCacheEntry>,
) -> Option<VerifiedCacheEntry> {
    let Ok(meta) = tokio::fs::metadata(path).await else {
        return None;
    };
    if !meta.is_file() || meta.len() == 0 {
        return None;
    }
    let Some(entry) = expected else {
        let (mtime_secs, mtime_nanos) = meta_mtime_parts(&meta).unwrap_or((0, 0));
        return Some(VerifiedCacheEntry {
            size: meta.len(),
            mtime_secs,
            mtime_nanos,
            sha256: String::new(),
        });
    };
    if meta.len() != entry.size {
        return None;
    }
    let mtime = meta_mtime_parts(&meta);
    if let Some(expected_sha) = entry.sha256.as_deref() {
        if let Some((secs, nanos)) = mtime
            && let Some(cached) = cache.get(fname)
            && cached.size == meta.len()
            && cached.mtime_secs == secs
            && cached.mtime_nanos == nanos
            && cached.sha256.eq_ignore_ascii_case(expected_sha)
        {
            return Some(cached.clone());
        }
        let Ok(actual_sha) = compute_file_sha256_hex(path).await else {
            return None;
        };
        if !actual_sha.eq_ignore_ascii_case(expected_sha) {
            return None;
        }
        let (mtime_secs, mtime_nanos) = mtime.unwrap_or((0, 0));
        return Some(VerifiedCacheEntry {
            size: meta.len(),
            mtime_secs,
            mtime_nanos,
            sha256: actual_sha,
        });
    }
    let (mtime_secs, mtime_nanos) = mtime.unwrap_or((0, 0));
    Some(VerifiedCacheEntry {
        size: meta.len(),
        mtime_secs,
        mtime_nanos,
        sha256: String::new(),
    })
}

/// Downloads and verifies Gala in-game runtime jars for the target Minecraft version into
/// `<data_dir>/gala-client`, keeping them synchronized with `client-manifest.json` (size + sha256).
pub async fn ensure_resources_remote(http: &reqwest::Client, cluster: &Cluster) {
    if !matches!(cluster.mc_loader, GameLoader::Fabric | GameLoader::Ornithe) {
        return;
    }

    let Ok(data) = paths::data_dir() else {
        return;
    };
    let dest_dir = data.join("gala-client");
    if tokio::fs::create_dir_all(&dest_dir).await.is_err() {
        return;
    }

    let cache_path = dest_dir.join(VERIFIED_CACHE_FILE_NAME);
    let cache: HashMap<String, VerifiedCacheEntry> = tokio::fs::read(&cache_path)
        .await
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();

    let manifest_url = format!("{CLIENT_CDN_BASE}/{CLIENT_MANIFEST_NAME}");
    let remote_manifest: Option<serde_json::Value> = match http
        .get(&manifest_url)
        .timeout(std::time::Duration::from_secs(6))
        .header("User-Agent", "GalaClient/2.15 (https://galaclient.com)")
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => resp.json::<serde_json::Value>().await.ok(),
        Ok(resp) => {
            tracing::warn!(status = %resp.status(), "client-manifest lookup returned non-2xx");
            None
        }
        Err(err) => {
            tracing::debug!(error = %err, "client-manifest lookup failed (offline?)");
            None
        }
    };

    if let Some(ref json) = remote_manifest
        && let Ok(bytes) = serde_json::to_vec(json)
    {
        let manifest_path = dest_dir.join(CLIENT_MANIFEST_NAME);
        let tmp = dest_dir.join(format!("{CLIENT_MANIFEST_NAME}.tmp"));
        if tokio::fs::write(&tmp, &bytes).await.is_ok() {
            let _ = tokio::fs::rename(&tmp, &manifest_path).await;
        }
    }

    let manifest_json = remote_manifest.or_else(load_cached_manifest_json);
    let Some(targets) = resolve_targets_for_mc(&cluster.mc_version, manifest_json.as_ref()) else {
        return;
    };
    let manifest_files = manifest_json.as_ref().and_then(parse_manifest_files);
    let required = [
        targets.gala_client,
        targets.oneconfig,
        targets.polycompose,
        targets.evergreenhud,
        targets.kotlin,
    ];

    let tasks = required.into_iter().map(|fname| {
        let http = http.clone();
        let dest_dir = dest_dir.clone();
        let expected = manifest_files
            .as_ref()
            .and_then(|m| m.get(&fname))
            .cloned();
        let cache = cache.clone();
        async move {
            let dest = dest_dir.join(&fname);
            if let Some(entry) = file_matches_manifest(&dest, &fname, expected.as_ref(), &cache).await
            {
                return Some((fname, entry));
            }

            let jar_url = format!("{CLIENT_CDN_BASE}/{fname}");
            match http
                .get(&jar_url)
                .timeout(std::time::Duration::from_secs(120))
                .header("User-Agent", "GalaClient/2.15 (https://galaclient.com)")
                .send()
                .await
            {
                Ok(resp) if resp.status().is_success() => {
                    if let Ok(bytes) = resp.bytes().await {
                        let tmp = dest_dir.join(format!("{fname}.tmp"));
                        if tokio::fs::write(&tmp, &bytes).await.is_ok()
                            && tokio::fs::rename(&tmp, &dest).await.is_ok()
                        {
                            tracing::info!(
                                jar = %fname,
                                bytes = bytes.len(),
                                "cached Gala client runtime jar from CDN"
                            );
                            let sha256 = compute_file_sha256_hex(&dest).await.unwrap_or_default();
                            let (mtime_secs, mtime_nanos) = tokio::fs::metadata(&dest)
                                .await
                                .ok()
                                .and_then(|m| meta_mtime_parts(&m))
                                .unwrap_or((0, 0));
                            return Some((
                                fname,
                                VerifiedCacheEntry {
                                    size: bytes.len() as u64,
                                    mtime_secs,
                                    mtime_nanos,
                                    sha256,
                                },
                            ));
                        }
                    }
                }
                Ok(resp) => {
                    tracing::warn!(jar = %fname, status = %resp.status(), "failed to download Gala runtime jar");
                }
                Err(err) => {
                    tracing::warn!(jar = %fname, error = %err, "failed to download Gala runtime jar");
                }
            }
            None
        }
    });

    let results = futures_util::future::join_all(tasks).await;
    let mut updated_cache = cache;
    let mut cache_changed = false;
    for item in results.into_iter().flatten() {
        updated_cache.insert(item.0, item.1);
        cache_changed = true;
    }
    if cache_changed && let Ok(bytes) = serde_json::to_vec(&updated_cache) {
        let _ = tokio::fs::write(&cache_path, bytes).await;
    }
}

#[must_use]
pub fn is_override_active(cluster_dir: &Path) -> bool {
    cluster_dir.join(BACKUP_DIR_NAME).exists()
}

/// Restores upstream symlinks moved aside at launch and removes temporary Gala Client jars
/// so bundle sync state and mods-folder diffing stay completely clean between sessions.
pub fn restore(cluster_dir: &Path) {
    let backup_dir = cluster_dir.join(BACKUP_DIR_NAME);
    if !backup_dir.exists() {
        return;
    }

    let manifest_path = backup_dir.join(MANIFEST_FILE_NAME);
    let Ok(raw) = fs::read(&manifest_path) else {
        let _ = fs::remove_dir_all(&backup_dir);
        return;
    };
    let Ok(manifest) = serde_json::from_slice::<OverrideManifest>(&raw) else {
        let _ = fs::remove_dir_all(&backup_dir);
        return;
    };

    for fname in &manifest.injected {
        let _ = fs::remove_file(manifest.mods_dir.join(fname));
    }

    for fname in &manifest.backed_up {
        let src = backup_dir.join(fname);
        let dst = manifest.mods_dir.join(fname);
        if src.symlink_metadata().is_ok() {
            let _ = fs::remove_file(&dst);
            if let Err(err) = fs::rename(&src, &dst) {
                tracing::warn!(file = %fname, error = %err, "failed to restore backed-up mod");
            }
        }
    }

    let _ = fs::remove_dir_all(&backup_dir);
}

/// Ensures official Gala Client clusters launch with the upgraded Gala in-game client jar
/// and compatible companion libraries without mutating Modrinth/bundle DB state.
pub fn apply(cluster: &Cluster, cluster_dir: &Path, active_mods_dir: &Path, game_dir: &Path) {
    restore(cluster_dir);

    if !matches!(cluster.mc_loader, GameLoader::Fabric | GameLoader::Ornithe) {
        return;
    }
    let cached_manifest = load_cached_manifest_json();
    let Some(targets) = resolve_targets_for_mc(&cluster.mc_version, cached_manifest.as_ref()) else {
        return;
    };
    let Some(res_dir) = find_resources_dir(&targets.gala_client) else {
        tracing::debug!(
            mc_version = %cluster.mc_version,
            jar = %targets.gala_client,
            "no local Gala in-game client resource directory found; keeping bundle jars"
        );
        return;
    };
    if fs::create_dir_all(active_mods_dir).is_err() {
        return;
    }

    let Ok(entries) = fs::read_dir(active_mods_dir) else {
        return;
    };

    let mut has_upstream_polyplus = false;
    let mut has_oneconfig = false;
    let mut has_polycompose = false;
    let mut has_kotlin = false;
    let mut replaced_old_evergreen = false;
    let mut to_backup: Vec<String> = Vec::new();

    for entry in entries.flatten() {
        let fname = entry.file_name().to_string_lossy().to_string();
        if !fname.ends_with(".jar") {
            continue;
        }
        let lower = fname.to_ascii_lowercase();
        if lower.starts_with("polyplus-") || lower.starts_with("gala-client-") {
            has_upstream_polyplus = true;
            to_backup.push(fname);
        } else if fname.starts_with("OneConfig-") || fname.starts_with("GalaConfig-") {
            if jar_meets_or_exceeds(&fname, &targets.oneconfig, extract_oneconfig_version) {
                has_oneconfig = true;
            } else if res_dir.join(&targets.oneconfig).is_file() {
                to_backup.push(fname);
            } else {
                has_oneconfig = true;
            }
        } else if lower.starts_with("polycompose") || fname.starts_with("compose-bundle-") {
            if jar_meets_or_exceeds(&fname, &targets.polycompose, extract_polycompose_version) {
                has_polycompose = true;
            } else if res_dir.join(&targets.polycompose).is_file() {
                to_backup.push(fname);
            } else {
                has_polycompose = true;
            }
        } else if fname.starts_with("evergreenhud-") {
            if !jar_meets_or_exceeds(&fname, &targets.evergreenhud, extract_evergreenhud_version)
                && res_dir.join(&targets.evergreenhud).is_file()
            {
                replaced_old_evergreen = true;
                to_backup.push(fname);
            }
        } else if fname.starts_with("fabric-language-kotlin-") {
            if jar_meets_or_exceeds(&fname, &targets.kotlin, extract_kotlin_version) {
                has_kotlin = true;
            } else if res_dir.join(&targets.kotlin).is_file() {
                to_backup.push(fname);
            } else {
                has_kotlin = true;
            }
        }
    }

    if !cluster.uses_bundles() && !has_upstream_polyplus {
        return;
    }

    let backup_dir = cluster_dir.join(BACKUP_DIR_NAME);
    if fs::create_dir_all(&backup_dir).is_err() {
        return;
    }

    let mut manifest = OverrideManifest {
        mods_dir: active_mods_dir.to_path_buf(),
        injected: Vec::new(),
        backed_up: Vec::new(),
    };

    for fname in &to_backup {
        let src = active_mods_dir.join(fname);
        let dst = backup_dir.join(fname);
        if fs::rename(&src, &dst).is_ok() {
            manifest.backed_up.push(fname.clone());
        }
    }

    let mut copies: Vec<&str> = vec![targets.gala_client.as_str()];
    if !has_oneconfig {
        copies.push(targets.oneconfig.as_str());
    }
    if !has_polycompose {
        copies.push(targets.polycompose.as_str());
    }
    if !has_kotlin {
        copies.push(targets.kotlin.as_str());
    }
    if replaced_old_evergreen {
        copies.push(targets.evergreenhud.as_str());
    }

    for fname in copies {
        let src = res_dir.join(fname);
        if !src.is_file() {
            continue;
        }
        let dst = active_mods_dir.join(fname);
        if fs::copy(&src, &dst).is_ok() {
            manifest.injected.push(fname.to_string());
        }
    }

    if let Ok(json) = serde_json::to_vec(&manifest) {
        let _ = fs::write(backup_dir.join(MANIFEST_FILE_NAME), json);
    }

    refresh_fabric_remap_cache_if_needed(&res_dir.join(&targets.gala_client), cluster_dir, game_dir);
    tracing::info!(
        cluster_id = cluster.id,
        jar = %targets.gala_client,
        injected = ?manifest.injected,
        backed_up = ?manifest.backed_up,
        "applied Gala in-game client runtime override"
    );
}

fn refresh_fabric_remap_cache_if_needed(gala_src: &Path, cluster_dir: &Path, game_dir: &Path) {
    let Ok(meta) = fs::metadata(gala_src) else {
        return;
    };
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    let stamp = format!("{}:{}:{}", gala_src.display(), meta.len(), mtime);
    let stamp_path = cluster_dir.join(STAMP_FILE_NAME);
    if fs::read_to_string(&stamp_path).ok().as_deref() == Some(stamp.as_str()) {
        return;
    }

    let fabric_dir = game_dir.join(".fabric");
    for sub in ["processedMods", "remappedJars"] {
        let p = fabric_dir.join(sub);
        if p.is_dir() {
            let _ = fs::remove_dir_all(p);
        }
    }
    let _ = fs::write(stamp_path, stamp);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_array_and_object_manifests_with_sha256() {
        let arr = json!({
            "files": [
                { "file": "gala-client-26.2.jar", "size": 123, "sha256": "ABCDEF" },
                { "file": "legacy.jar", "size": 456 }
            ]
        });
        let parsed = parse_manifest_files(&arr).expect("array manifest");
        assert_eq!(
            parsed.get("gala-client-26.2.jar"),
            Some(&ManifestEntry {
                size: 123,
                sha256: Some("abcdef".to_string()),
            })
        );
        assert_eq!(
            parsed.get("legacy.jar"),
            Some(&ManifestEntry {
                size: 456,
                sha256: None,
            })
        );

        let obj = json!({
            "files": {
                "gala-client-26.2.jar": { "size": 999, "sha256": "1234" }
            }
        });
        let parsed_obj = parse_manifest_files(&obj).expect("object manifest");
        assert_eq!(
            parsed_obj.get("gala-client-26.2.jar"),
            Some(&ManifestEntry {
                size: 999,
                sha256: Some("1234".to_string()),
            })
        );
    }

    #[tokio::test]
    async fn file_matches_manifest_detects_same_size_hash_mismatch() {
        let dir = std::env::temp_dir().join(format!("gala_override_test_{}", std::process::id()));
        tokio::fs::create_dir_all(&dir).await.unwrap();
        let jar = dir.join("gala-client-test.jar");
        tokio::fs::write(&jar, b"hello!").await.unwrap();
        let actual_sha = compute_file_sha256_hex(&jar).await.unwrap();

        let matching = ManifestEntry {
            size: 6,
            sha256: Some(actual_sha),
        };
        let cache = HashMap::new();
        let entry = file_matches_manifest(&jar, "gala-client-test.jar", Some(&matching), &cache)
            .await
            .expect("matching file should verify");
        assert_eq!(entry.size, 6);

        let same_size_diff_hash = ManifestEntry {
            size: 6,
            sha256: Some("0".repeat(64)),
        };
        assert!(
            file_matches_manifest(&jar, "gala-client-test.jar", Some(&same_size_diff_hash), &cache)
                .await
                .is_none()
        );
        assert!(
            file_matches_manifest(&jar, "gala-client-test.jar", None, &cache)
                .await
                .is_some()
        );

        let mut warm_cache = HashMap::new();
        warm_cache.insert("gala-client-test.jar".to_string(), entry);
        assert!(
            file_matches_manifest(&jar, "gala-client-test.jar", Some(&matching), &warm_cache)
                .await
                .is_some()
        );

        let _ = tokio::fs::remove_dir_all(&dir).await;
    }

    #[test]
    fn version_checks_prevent_downgrades_and_upgrade_older_jars() {
        assert!(jar_meets_or_exceeds(
            "OneConfig-26.3-fabric-1.11.1.jar",
            "OneConfig-26.3-fabric-1.11.1.jar",
            extract_oneconfig_version,
        ));
        assert!(jar_meets_or_exceeds(
            "OneConfig-26.3-fabric-1.11.2.jar",
            "OneConfig-26.3-fabric-1.11.1.jar",
            extract_oneconfig_version,
        ));
        assert!(!jar_meets_or_exceeds(
            "OneConfig-26.3-fabric-1.10.4.jar",
            "OneConfig-26.3-fabric-1.11.1.jar",
            extract_oneconfig_version,
        ));
        assert!(jar_meets_or_exceeds(
            "OneConfig-1.21.4-fabric-1.11.0.jar",
            "OneConfig-1.21.4-fabric-1.11.0.jar",
            extract_oneconfig_version,
        ));
        assert!(jar_meets_or_exceeds(
            "polycompose-26.2-fabric-3.1.4.jar",
            "polycompose-26.2-fabric-3.1.4.jar",
            extract_polycompose_version,
        ));
        assert!(!jar_meets_or_exceeds(
            "compose-bundle-2.1.0+compose.1.13.0-alpha02.jar",
            "polycompose-26.2-fabric-3.1.4.jar",
            extract_polycompose_version,
        ));
        assert!(jar_meets_or_exceeds(
            "evergreenhud-3.10.3+26.3.jar",
            "evergreenhud-3.10.3+26.3.jar",
            extract_evergreenhud_version,
        ));
        assert!(!jar_meets_or_exceeds(
            "evergreenhud-26.3.jar",
            "evergreenhud-3.10.3+26.3.jar",
            extract_evergreenhud_version,
        ));
        assert!(!jar_meets_or_exceeds(
            "fabric-language-kotlin-1.14.2+kotlin.2.4.21.jar",
            KOTLIN_JAR,
            extract_kotlin_version,
        ));
        assert!(jar_meets_or_exceeds(
            "fabric-language-kotlin-1.14.4+kotlin.2.5.0.jar",
            KOTLIN_JAR,
            extract_kotlin_version,
        ));
    }

    #[test]
    fn resolves_26_4_and_dynamic_manifest_targets() {
        let builtin_26_4 = resolve_targets_for_mc("26.4", None).expect("builtin 26.4 target");
        assert_eq!(builtin_26_4.gala_client, "gala-client-26.4.jar");
        assert_eq!(builtin_26_4.oneconfig, "OneConfig-26.4-fabric-1.11.2.jar");
        assert_eq!(builtin_26_4.polycompose, "polycompose-26.4-fabric-3.1.5.jar");
        assert_eq!(builtin_26_4.evergreenhud, "evergreenhud-3.10.4+26.4.jar");

        let manifest = json!({
            "targets": {
                "26.5": {
                    "gala_client": "gala-client-26.5.jar",
                    "oneconfig": "OneConfig-26.5-fabric-1.11.2.jar",
                    "polycompose": "polycompose-26.5-fabric-3.1.5.jar",
                    "evergreenhud": "evergreenhud-3.10.5+26.5.jar"
                },
                "26.6": {
                    "gala_client": "../escape.jar",
                    "oneconfig": "OneConfig-26.6-fabric-1.11.2.jar",
                    "polycompose": "polycompose-26.6-fabric-3.1.5.jar",
                    "evergreenhud": "evergreenhud-3.10.5+26.6.jar"
                }
            }
        });
        let dynamic =
            resolve_targets_for_mc("26.5.1", Some(&manifest)).expect("dynamic 26.5 target");
        assert_eq!(dynamic.gala_client, "gala-client-26.5.jar");
        assert_eq!(dynamic.kotlin, KOTLIN_JAR);
        assert!(resolve_targets_for_mc("26.6", Some(&manifest)).is_none());
    }
}
