// Modified by STS Studio - 2026
use std::collections::{HashMap, HashSet};
#[cfg(not(target_os = "windows"))]
use std::io::{Read, Seek, SeekFrom};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::{LazyLock, Mutex};

use async_zip::tokio::read::fs::ZipFileReader;
use oneclient_common::domain::ProviderId;
use oneclient_content::packages::markdown::normalize_markdown;
use oneclient_content::packages::provider::cf_html_to_markdown;
use oneclient_content::packages::types::GalleryImage;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;

const GDK_VERSIONDB_URL: &str =
    "https://cdn.jsdelivr.net/gh/MinecraftBedrockArchiver/GdkLinks@latest/urls.min.json";
#[cfg(target_os = "windows")]
const VERSIONDB_URL: &str =
    "https://raw.githubusercontent.com/ddf8196/mc-w10-versiondb-auto-update/master/versions.json.min";
#[cfg(target_os = "windows")]
const SECURED_ENDPOINT: &str =
    "https://fe3.delivery.mp.microsoft.com/ClientWebService/client.asmx/secured";
#[cfg(target_os = "windows")]
const FE3_MESSAGE_ID: &str = "urn:uuid:2cc99c2e-3b3e-4fb1-9e31-0cd30e6f43a0";
#[cfg(target_os = "windows")]
const DEVICE_ATTRS_AMD64: &str = "BranchReadinessLevel=CB;CurrentBranch=rs_prerelease;OEMModel=Virtual Machine;FlightRing=WIS;AttrDataVer=21;SystemManufacturer=Microsoft Corporation;InstallLanguage=en-US;OSUILocale=en-US;InstallationType=Client;FlightingBranchName=external;OSSkuId=48;App=WU;AppVer=10.0.16184.1001;OSArchitecture=AMD64;UpdateManagementGroup=2;IsFlightingEnabled=1;IsDeviceRetailDemo=0;TelemetryLevel=3;OSVersion=10.0.16184.1001;DeviceFamily=Windows.Desktop;";
#[cfg(target_os = "windows")]
const MSA_DEVICE_TOKEN: &str = "<Device>dAA9AEUAdwBBAHcAQQBzAE4AMwBCAEEAQQBVADEAYgB5AHMAZQBtAGIAZQBEAFYAQwArADMAZgBtADcAbwBXAHkASAA3AGIAbgBnAEcAWQBtAEEAQQBMAGoAbQBqAFYAVQB2AFEAYwA0AEsAVwBFAC8AYwBDAEwANQBYAGUANABnAHYAWABkAGkAegBHAGwAZABjADEAZAAvAFcAeQAvAHgASgBQAG4AVwBRAGUAYwBtAHYAbwBjAGkAZwA5AGoAZABwAE4AawBIAG0AYQBzAHAAVABKAEwARAArAFAAYwBBAFgAbQAvAFQAcAA3AEgAagBzAEYANAA0AEgAdABsAC8AMQBtAHUAcgAwAFMAdQBtAG8AMABZAGEAdgBqAFIAVwArADQAcABoAC8AcwA4ADEANgBFAFkANQBNAFIAbQBnAFIAQwA2ADMAQwBSAEoAQQBVAHYAZgBzADQAaQB2AHgAYwB5AEwAbAA2AHoAOABlAHgAMABrAFgAOQBPAHcAYQB0ADEAdQBwAFMAOAAxAEgANgA4AEEASABzAEoAegBnAFQAQQBMAG8AbgBBADIAWQBBAEEAQQBpAGcANQBJADMAUQAvAFYASABLAHcANABBAEIAcQA5AFMAcQBhADEAQgA4AGsAVQAxAGEAbwBLAEEAdQA0AHYAbABWAG4AdwBWADMAUQB6AHMATgBtAEQAaQBqAGgANQBkAEcAcgBpADgAQQBlAEUARQBWAEcAbQBXAGgASQBCAE0AUAAyAEQAVwA0ADMAZABWAGkARABUAHoAVQB0AHQARQBMAEgAaABSAGYAcgBhAGIAWgBsAHQAQQBUAEUATABmAHMARQBGAFUAYQBRAFMASgB4ADUAeQBRADgAagBaAEUAZQAyAHgANABCADMAMQB2AEIAMgBqAC8AUgBLAGEAWQAvAHEAeQB0AHoANwBUAHYAdAB3AHQAagBzADYAUQBYAEIAZQA4AHMAZwBJAG8AOQBiADUAQQBCADcAOAAxAHMANgAvAGQAUwBFAHgATgBEAEQAYQBRAHoAQQBYAFAAWABCAFkAdQBYAFEARQBzAE8AegA4AHQAcgBpAGUATQBiAEIAZQBUAFkAOQBiAG8AQgBOAE8AaQBVADcATgBSAEYAOQAzAG8AVgArAFYAQQBiAGgAcAAwAHAAUgBQAFMAZQBmAEcARwBPAHEAdwBTAGcANwA3AHMAaAA5AEoASABNAHAARABNAFMAbgBrAHEAcgAyAGYARgBpAEMAUABrAHcAVgBvAHgANgBuAG4AeABGAEQAbwBXAC8AYQAxAHQAYQBaAHcAegB5AGwATABMADEAMgB3AHUAYgBtADUAdQBtAHAAcQB5AFcAYwBLAFIAagB5AGgAMgBKAFQARgBKAFcANQBnAFgARQBJADUAcAA4ADAARwB1ADIAbgB4AEwAUgBOAHcAaQB3AHIANwBXAE0AUgBBAFYASwBGAFcATQBlAFIAegBsADkAVQBxAGcALwBwAFgALwB2AGUATAB3AFMAawAyAFMAUwBIAGYAYQBLADYAagBhAG8AWQB1AG4AUgBHAHIAOABtAGIARQBvAEgAbABGADYASgBDAGEAYQBUAEIAWABCAGMAdgB1AGUAQwBKAG8AOQA4AGgAUgBBAHIARwB3ADQAKwBQAEgAZQBUAGIATgBTAEUAWABYAHoAdgBaADYAdQBXADUARQBBAGYAZABaAG0AUwA4ADgAVgBKAGMAWgBhAEYASwA3AHgAeABnADAAdwBvAG4ANwBoADAAeABDADYAWgBCADAAYwBZAGoATAByAC8ARwBlAE8AegA5AEcANABRAFUASAA5AEUAawB5ADAAZAB5AEYALwByAGUAVQAxAEkAeQBpAGEAcABwAGgATwBQADgAUwAyAHQANABCAHIAUABaAFgAVAB2AEMAMABQADcAegBPACsAZgBHAGsAeABWAG0AKwBVAGYAWgBiAFEANQA1AHMAdwBFAD0AJgBwAD0A</Device>";
#[cfg(not(target_os = "windows"))]
const GALA_WINE_ENGINE_URL: &str =
    "https://galaclient.com/download/Gala-Wine-Engine.tar.gz";
#[cfg(not(target_os = "windows"))]
const GALA_WINE_ENGINE_FALLBACK_URL: &str =
    "https://galaclient.com/download/Gala-Wine-Engine.tar.gz";
const GALA_BEDROCK_TOOLS_URL: &str = if oneclient_common::paths::is_dev_channel() {
    "https://galaclient.com/download/Gala-Bedrock-Tools-Dev.zip"
} else {
    "https://galaclient.com/download/Gala-Bedrock-Tools.zip"
};
const GALA_BEDROCK_TOOLS_SHA_URL: &str = if oneclient_common::paths::is_dev_channel() {
    "https://galaclient.com/download/Gala-Bedrock-Tools-Dev.zip.sha256"
} else {
    "https://galaclient.com/download/Gala-Bedrock-Tools.zip.sha256"
};

fn default_folder_mode() -> String {
    "Shared".to_string()
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BedrockInstance {
    pub id: String,
    pub name: String,
    pub version: String,
    pub subtitle: String,
    pub art_asset: String,
    #[serde(default)]
    pub server_address: Option<String>,
    #[serde(default)]
    pub installed: bool,
    #[serde(default)]
    pub last_played: Option<String>,
    #[serde(default)]
    pub playtime_secs: u64,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub cover_path: Option<String>,
    #[serde(default = "default_folder_mode")]
    pub folder_mode: String,
    #[serde(default)]
    pub resolution_w: Option<u32>,
    #[serde(default)]
    pub resolution_h: Option<u32>,
    #[serde(default)]
    pub fullscreen: Option<bool>,
    #[serde(default)]
    pub fps_cap: Option<u32>,
    #[serde(default)]
    pub graphics_backend: Option<String>,
    #[serde(default = "default_true")]
    pub auto_update_tools: bool,
    #[serde(default)]
    pub launch_env: Option<String>,
    #[serde(default)]
    pub launch_args: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BedrockGameOptions {
    pub fullscreen: bool,
    pub vsync: bool,
    pub max_framerate: u32,
    pub render_distance_chunks: u32,
    pub fov: u32,
    pub msaa: u32,
    pub smooth_lighting: bool,
    pub multithreaded_renderer: bool,
    pub fancy_skies: bool,
}

impl Default for BedrockGameOptions {
    fn default() -> Self {
        Self {
            fullscreen: false,
            vsync: true,
            max_framerate: 120,
            render_distance_chunks: 16,
            fov: 70,
            msaa: 4,
            smooth_lighting: true,
            multithreaded_renderer: true,
            fancy_skies: true,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct BedrockInstanceSettingsUpdate {
    pub server_address: Option<Option<String>>,
    pub resolution_w: Option<Option<u32>>,
    pub resolution_h: Option<Option<u32>>,
    pub fullscreen: Option<Option<bool>>,
    pub fps_cap: Option<Option<u32>>,
    pub graphics_backend: Option<Option<String>>,
    pub auto_update_tools: Option<bool>,
    pub launch_env: Option<Option<String>>,
    pub launch_args: Option<Option<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BedrockStatus {
    pub busy: bool,
    pub running: bool,
    pub stage: String,
    pub percent: u8,
    pub message: String,
    pub active_version: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BedrockVersionEntry {
    pub version: String,
    pub update_id: String,
    pub channel: String,
    pub installed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BedrockPackItem {
    pub name: String,
    pub pack_type: String,
    pub folder: String,
    pub size_bytes: u64,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BedrockWorldItem {
    pub name: String,
    pub folder: String,
    pub size_bytes: u64,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
pub struct WineRuntimeInfo {
    pub detected: bool,
    pub managed: bool,
    pub name: String,
    pub binary_path: String,
    pub prefix_path: String,
}

static BEDROCK_CHILD: LazyLock<Mutex<Option<Child>>> = LazyLock::new(|| Mutex::new(None));
static BEDROCK_STATUS: LazyLock<Mutex<BedrockStatus>> =
    LazyLock::new(|| Mutex::new(BedrockStatus::default()));
#[cfg(not(target_os = "windows"))]
static WINE_PREFIX_INIT_LOCK: LazyLock<tokio::sync::Mutex<()>> =
    LazyLock::new(|| tokio::sync::Mutex::new(()));

pub fn current_status() -> BedrockStatus {
    let mut st = BEDROCK_STATUS.lock().unwrap().clone();
    st.running = is_bedrock_running();
    st
}

pub fn dismiss_error() {
    BEDROCK_STATUS.lock().unwrap().error = None;
}

fn set_status(busy: bool, stage: &str, percent: u8, message: &str, version: Option<&str>, error: Option<String>) {
    let mut guard = BEDROCK_STATUS.lock().unwrap();
    guard.busy = busy;
    guard.running = is_bedrock_running();
    guard.stage = stage.to_string();
    guard.percent = percent;
    guard.message = message.to_string();
    if let Some(v) = version {
        guard.active_version = Some(v.to_string());
    }
    guard.error = error;
}

fn data_dir() -> Option<PathBuf> {
    if let Some(base) = directories::BaseDirs::new() {
        return Some(base.data_local_dir().to_path_buf());
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
}

pub fn bedrock_root() -> Result<PathBuf, String> {
    let base = data_dir().ok_or_else(|| "Could not locate application data directory".to_string())?;
    if oneclient_common::paths::is_dev_channel() {
        let dev_root = base.join("GalaClient/Dev/bedrock-wine");
        std::fs::create_dir_all(&dev_root).map_err(|e| e.to_string())?;
        return Ok(dev_root);
    }
    for candidate in [
        base.join("GalaClient/bedrock-wine"),
        base.join("GalaLauncher/bedrock-wine"),
        base.join("NexusLauncher/bedrock-wine"),
    ] {
        if candidate.join("versions").is_dir() || candidate.join("tools").is_dir() {
            return Ok(candidate);
        }
    }
    let gala_root = base.join("GalaClient/bedrock-wine");
    std::fs::create_dir_all(&gala_root).map_err(|e| e.to_string())?;
    Ok(gala_root)
}

fn all_bedrock_roots() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for p in oneclient_common::paths::bedrock_wine_roots() {
        if p.exists() && !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

fn versions_root() -> Result<PathBuf, String> {
    let dir = bedrock_root()?.join("versions");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

#[cfg(not(target_os = "windows"))]
fn wine_runtime_dir() -> Result<PathBuf, String> {
    let dir = bedrock_root()?.join("runtime");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

#[cfg(not(target_os = "windows"))]
fn wine_prefix_dir() -> Result<PathBuf, String> {
    for root in all_bedrock_roots() {
        let p = root.join("prefix");
        if p.join("drive_c").is_dir() {
            return Ok(p);
        }
    }
    let dir = bedrock_root()?.join("prefix");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

pub fn art_asset_for_version(version: &str, name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    if lower.contains("breeze") {
        return "bedrock/bedrock_breezemc.jpg".to_string();
    }
    const ASSETS: [&str; 6] = [
        "bedrock/bedrock_tricky_trials.jpg",
        "bedrock/bedrock_garden_awakens.jpg",
        "bedrock/bedrock_hero.jpg",
        "bedrock/bedrock_purple.jpg",
        "backgrounds/CavesAndCliffs.jpg",
        "backgrounds/BedrockHero.jpg",
    ];
    if version.starts_with("1.26.65") || version.starts_with("1.26.62") {
        ASSETS[0].to_string()
    } else if version.starts_with("1.26.63") {
        ASSETS[1].to_string()
    } else if version.starts_with("1.26.60") {
        ASSETS[2].to_string()
    } else if version.starts_with("1.26.52") {
        ASSETS[3].to_string()
    } else if version.starts_with("1.26.42") {
        ASSETS[4].to_string()
    } else {
        let hash = version
            .bytes()
            .fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));
        ASSETS[hash % ASSETS.len()].to_string()
    }
}

pub fn default_description_for_version(version: &str) -> String {
    if version.starts_with("1.26.65") {
        "Tricky Trials & Copper Age Bedrock build running with Gala.Bedrock.Client.dll HUD, themes, cosmetics, and DXMT acceleration.".to_string()
    } else if version.starts_with("1.26.63") {
        "The Garden Awakens Bedrock release featuring Pale Garden biome, Creaking mobs, and built-in Gala Client enhancements.".to_string()
    } else if version.starts_with("1.26.60") {
        "Bedrock Edition optimized for Gala Client PvP, multiplayer servers, animated cosmetics, and Marketplace add-ons.".to_string()
    } else {
        format!("Minecraft Bedrock {version} managed by Gala Client with integrated com.mojang packs, animated cosmetics, and Replay tools.")
    }
}

fn subtitle_for_version(version: &str, server: Option<&str>) -> String {
    if server.is_some() {
        "Gala Client · Featured Bedrock Server".to_string()
    } else if version.starts_with("1.26.65") {
        "Gala Client · Tricky Trials".to_string()
    } else if version.starts_with("1.26.63") {
        "Gala Client · The Garden Awakens".to_string()
    } else {
        "Gala Client · Bedrock Edition".to_string()
    }
}

fn parse_ver_key(v: &str) -> Vec<u64> {
    v.split('.').map(|s| s.parse::<u64>().unwrap_or(0)).collect()
}

fn is_valid_exe_file(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|m| m.is_file() && m.len() > 1024 * 1024)
        .unwrap_or(false)
}

fn flarial_version_aliases(version: &str) -> Vec<String> {
    let mut aliases = vec![version.to_string()];
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() == 4 && matches!(parts[3], "0" | "1") {
        aliases.push(format!("{}.{}.{}", parts[0], parts[1], parts[2]));
    }
    aliases
}

fn find_extracted_exe_in_dir(version_dir: &Path) -> Option<PathBuf> {
    for rel in [
        "Minecraft.Windows.exe",
        "extracted/Minecraft.Windows.exe",
        "content/Minecraft.Windows.exe",
    ] {
        let p = version_dir.join(rel);
        if is_valid_exe_file(&p) {
            return Some(p);
        }
    }
    if let Ok(entries) = std::fs::read_dir(version_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                for sub in [
                    "Minecraft.Windows.exe",
                    "content/Minecraft.Windows.exe",
                    "extracted/Minecraft.Windows.exe",
                ] {
                    let nested = p.join(sub);
                    if is_valid_exe_file(&nested) {
                        return Some(nested);
                    }
                }
            }
        }
    }
    None
}

fn find_extracted_exe(version: &str) -> Option<PathBuf> {
    for root in all_bedrock_roots() {
        let vd = root.join("versions").join(version);
        if let Some(p) = find_extracted_exe_in_dir(&vd) {
            return Some(p);
        }
    }
    if !oneclient_common::paths::is_dev_channel()
        && let Ok(home) = std::env::var("HOME")
    {
        let flarial_base = PathBuf::from(home).join("Library/Application Support/Flarial/macOS/games/release");
        for alias in flarial_version_aliases(version) {
            if let Some(p) = find_extracted_exe_in_dir(&flarial_base.join(&alias)) {
                return Some(p);
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        let gdk = PathBuf::from(r"C:\XboxGames\Minecraft for Windows\Content\Minecraft.Windows.exe");
        if is_valid_exe_file(&gdk) {
            return Some(gdk);
        }
    }
    None
}

fn has_cached_bundle(version: &str) -> bool {
    if find_extracted_exe(version).is_some() {
        return true;
    }
    #[cfg(target_os = "windows")]
    {
        for root in all_bedrock_roots() {
            let dir = root.join("versions").join(version);
            if let Ok(rd) = std::fs::read_dir(&dir) {
                for e in rd.flatten() {
                    let p = e.path();
                    if matches!(
                        p.extension().and_then(|s| s.to_str()),
                        Some("msixvc" | "appxbundle" | "appx")
                    ) && std::fs::metadata(&p)
                        .map(|m| m.is_file() && m.len() > 50 * 1024 * 1024)
                        .unwrap_or(false)
                    {
                        return true;
                    }
                }
            }
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

pub fn installed_versions_list() -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for root in all_bedrock_roots() {
        let vroot = root.join("versions");
        if let Ok(rd) = std::fs::read_dir(&vroot) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir()
                    && let Some(name) = p.file_name().and_then(|n| n.to_str())
                    && has_cached_bundle(name)
                    && seen.insert(name.to_string())
                {
                    out.push(name.to_string());
                }
            }
        }
    }
    if !oneclient_common::paths::is_dev_channel()
        && let Ok(home) = std::env::var("HOME")
    {
        let flarial = PathBuf::from(home).join("Library/Application Support/Flarial/macOS/games/release");
        if let Ok(rd) = std::fs::read_dir(&flarial) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir()
                    && find_extracted_exe_in_dir(&p).is_some()
                    && let Some(name) = p.file_name().and_then(|n| n.to_str())
                    && seen.insert(name.to_string())
                {
                    out.push(name.to_string());
                }
            }
        }
    }
    out.sort_by(|a, b| parse_ver_key(b).cmp(&parse_ver_key(a)));
    out
}

pub fn load_instances() -> Vec<BedrockInstance> {
    let installed = installed_versions_list();
    let mut list: Vec<BedrockInstance> = if let Ok(root) = bedrock_root() {
        let path = root.join("instances.json");
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<BedrockInstance>>(&s).ok())
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    // Never keep stale promoted BreezeMC instance
    let had_breeze = list.iter().any(|i| i.id == "bedrock-breezemc");
    if had_breeze {
        list.retain(|i| i.id != "bedrock-breezemc");
        save_instances(&list);
    }

    let defaults = [
        ("bedrock-1.26.65.1", "1.26.65.1 Bedrock", "1.26.65.1", None),
        ("bedrock-1.26.63.1", "1.26.63.1 Bedrock", "1.26.63.1", None),
        ("bedrock-1.26.60.5", "1.26.60.5 Bedrock", "1.26.60.5", None),
    ];

    for (id, name, ver, srv) in defaults {
        if !list.iter().any(|i| i.id == id) {
            list.push(BedrockInstance {
                id: id.to_string(),
                name: name.to_string(),
                version: ver.to_string(),
                subtitle: subtitle_for_version(ver, srv),
                art_asset: art_asset_for_version(ver, name),
                server_address: srv.map(ToString::to_string),
                installed: has_cached_bundle(ver),
                last_played: None,
                playtime_secs: 0,
                description: Some(default_description_for_version(ver)),
                tags: Vec::new(),
                cover_path: None,
                folder_mode: default_folder_mode(),
                resolution_w: None,
                resolution_h: None,
                fullscreen: None,
                fps_cap: None,
                graphics_backend: None,
                auto_update_tools: true,
                launch_env: None,
                launch_args: None,
            });
        }
    }

    // Add any extra installed versions from disk that aren't already listed
    for ver in &installed {
        if !list.iter().any(|i| i.version == *ver) {
            let name = format!("{ver} Bedrock");
            list.push(BedrockInstance {
                id: format!("bedrock-{ver}"),
                name: name.clone(),
                version: ver.clone(),
                subtitle: subtitle_for_version(ver, None),
                art_asset: art_asset_for_version(ver, &name),
                server_address: None,
                installed: true,
                last_played: None,
                playtime_secs: 0,
                description: Some(default_description_for_version(ver)),
                tags: Vec::new(),
                cover_path: None,
                folder_mode: default_folder_mode(),
                resolution_w: None,
                resolution_h: None,
                fullscreen: None,
                fps_cap: None,
                graphics_backend: None,
                auto_update_tools: true,
                launch_env: None,
                launch_args: None,
            });
        }
    }

    for item in &mut list {
        item.installed = has_cached_bundle(&item.version);
        if item.art_asset.is_empty() {
            item.art_asset = art_asset_for_version(&item.version, &item.name);
        }
        if item.subtitle.is_empty() {
            item.subtitle = subtitle_for_version(&item.version, item.server_address.as_deref());
        }
        if item.folder_mode.is_empty() {
            item.folder_mode = default_folder_mode();
        }
    }

    list
}

pub fn save_instances(list: &[BedrockInstance]) {
    if let Ok(root) = bedrock_root() {
        let path = root.join("instances.json");
        if let Ok(json) = serde_json::to_string_pretty(list) {
            let _ = std::fs::write(path, json);
        }
    }
}

fn persist_bedrock_cover(id: &str, source: &Path) -> Option<String> {
    if !source.is_file() {
        return None;
    }
    let root = bedrock_root().ok()?;
    let covers_dir = root.join("covers");
    let _ = std::fs::create_dir_all(&covers_dir);
    let ext = source
        .extension()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("png");
    let dest = covers_dir.join(format!("{id}.{ext}"));
    if dest != source && std::fs::copy(source, &dest).is_err() {
        return Some(source.to_string_lossy().to_string());
    }
    Some(dest.to_string_lossy().to_string())
}

pub fn create_instance(name: String, version: String) -> Vec<BedrockInstance> {
    create_instance_detailed(name, version, None, Vec::new(), None, default_folder_mode())
}

pub fn create_instance_detailed(
    name: String,
    version: String,
    description: Option<String>,
    tags: Vec<String>,
    cover_source: Option<PathBuf>,
    folder_mode: String,
) -> Vec<BedrockInstance> {
    let mut list = load_instances();
    let trimmed_ver = version.trim().to_string();
    let trimmed_name = if name.trim().is_empty() {
        format!("{trimmed_ver} Bedrock")
    } else {
        name.trim().to_string()
    };
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let id = format!("bedrock-{trimmed_ver}-{ts}");
    let cover_path = cover_source
        .as_deref()
        .and_then(|src| persist_bedrock_cover(&id, src));
    let clean_desc = description
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty())
        .or_else(|| Some(default_description_for_version(&trimmed_ver)));
    let clean_folder = if folder_mode.trim().eq_ignore_ascii_case("Dedicated") {
        "Dedicated".to_string()
    } else {
        "Shared".to_string()
    };
    list.push(BedrockInstance {
        id,
        name: trimmed_name.clone(),
        version: trimmed_ver.clone(),
        subtitle: subtitle_for_version(&trimmed_ver, None),
        art_asset: art_asset_for_version(&trimmed_ver, &trimmed_name),
        server_address: None,
        installed: has_cached_bundle(&trimmed_ver),
        last_played: None,
        playtime_secs: 0,
        description: clean_desc,
        tags,
        cover_path,
        folder_mode: clean_folder,
        resolution_w: None,
        resolution_h: None,
        fullscreen: None,
        fps_cap: None,
        graphics_backend: None,
        auto_update_tools: true,
        launch_env: None,
        launch_args: None,
    });
    save_instances(&list);
    list
}

pub fn update_instance(
    id: &str,
    name: Option<String>,
    version: Option<String>,
    server: Option<Option<String>>,
) -> Vec<BedrockInstance> {
    update_instance_detailed(id, name, version, server, None, None, None, None)
}

#[allow(clippy::too_many_arguments)]
pub fn update_instance_detailed(
    id: &str,
    name: Option<String>,
    version: Option<String>,
    server: Option<Option<String>>,
    description: Option<Option<String>>,
    tags: Option<Vec<String>>,
    cover_source: Option<Option<PathBuf>>,
    folder_mode: Option<String>,
) -> Vec<BedrockInstance> {
    let mut list = load_instances();
    for inst in &mut list {
        if inst.id == id {
            if let Some(n) = name.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
                inst.name = n.to_string();
            }
            if let Some(v) = version.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
                inst.version = v.to_string();
                inst.installed = has_cached_bundle(v);
                inst.art_asset = art_asset_for_version(v, &inst.name);
            }
            if let Some(srv) = server.as_ref() {
                inst.server_address = srv.clone().filter(|s| !s.trim().is_empty());
            }
            if let Some(desc) = description.as_ref() {
                inst.description = desc
                    .as_ref()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
            }
            if let Some(t) = tags.as_ref() {
                inst.tags = t.clone();
            }
            if let Some(cover_opt) = cover_source.as_ref() {
                match cover_opt {
                    Some(path) => {
                        inst.cover_path = persist_bedrock_cover(&inst.id, path);
                    }
                    None => {
                        if let Some(old) = inst.cover_path.take() {
                            let _ = std::fs::remove_file(old);
                        }
                    }
                }
            }
            if let Some(mode) = folder_mode.as_ref() {
                inst.folder_mode = if mode.trim().eq_ignore_ascii_case("Dedicated") {
                    "Dedicated".to_string()
                } else {
                    "Shared".to_string()
                };
            }
            inst.subtitle = subtitle_for_version(&inst.version, inst.server_address.as_deref());
        }
    }
    save_instances(&list);
    list
}

pub fn update_instance_settings(
    id: &str,
    update: BedrockInstanceSettingsUpdate,
) -> Vec<BedrockInstance> {
    let mut list = load_instances();
    for inst in &mut list {
        if inst.id == id {
            if let Some(srv) = update.server_address.as_ref() {
                inst.server_address = srv
                    .as_ref()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
            }
            if let Some(w) = update.resolution_w {
                inst.resolution_w = w.filter(|&v| v > 0);
            }
            if let Some(h) = update.resolution_h {
                inst.resolution_h = h.filter(|&v| v > 0);
            }
            if let Some(fs) = update.fullscreen {
                inst.fullscreen = fs;
            }
            if let Some(cap) = update.fps_cap {
                inst.fps_cap = cap;
            }
            if let Some(ref backend) = update.graphics_backend {
                inst.graphics_backend = backend
                    .as_ref()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
            }
            if let Some(auto) = update.auto_update_tools {
                inst.auto_update_tools = auto;
            }
            if let Some(ref env) = update.launch_env {
                inst.launch_env = env
                    .as_ref()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
            }
            if let Some(ref args) = update.launch_args {
                inst.launch_args = args
                    .as_ref()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
            }
            inst.subtitle = subtitle_for_version(&inst.version, inst.server_address.as_deref());
        }
    }
    save_instances(&list);
    list
}

pub fn touch_instance_played(version: &str) {
    let mut list = load_instances();
    let now = chrono::Utc::now().format("%Y-%m-%d %H:%M").to_string();
    for inst in &mut list {
        if inst.version == version {
            inst.last_played = Some(now.clone());
        }
    }
    save_instances(&list);
}

pub fn delete_instance(id: &str) -> Vec<BedrockInstance> {
    let mut list = load_instances();
    list.retain(|i| i.id != id);
    save_instances(&list);
    list
}

pub fn is_bedrock_running() -> bool {
    if let Ok(mut guard) = BEDROCK_CHILD.lock()
        && let Some(ref mut child) = *guard
        && matches!(child.try_wait(), Ok(Some(_)))
    {
        *guard = None;
    }
    #[cfg(unix)]
    {
        if let Ok(out) = Command::new("ps").args(["-eo", "stat=,args="]).output()
            && out.status.success()
        {
            let txt = String::from_utf8_lossy(&out.stdout);
            return txt.lines().any(|line| {
                let trimmed = line.trim_start();
                let mut parts = trimmed.split_whitespace();
                let stat = parts.next().unwrap_or("");
                if stat.starts_with('Z') {
                    return false;
                }
                let args = trimmed[stat.len()..].trim();
                args.contains("Minecraft.Windows.exe")
                    && !args.contains("launch-wrapper.sh")
                    && !args.contains("xodus-cli")
                    && !args.contains("grep")
                    && !args.contains("injector.exe")
                    && !args.contains("winedbg")
            });
        }
    }
    #[cfg(windows)]
    {
        use sysinfo::{ProcessesToUpdate, System};
        let mut sys = System::new();
        sys.refresh_processes(ProcessesToUpdate::All, true);
        return sys.processes().values().any(|p| {
            p.name()
                .to_string_lossy()
                .eq_ignore_ascii_case("Minecraft.Windows.exe")
        });
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(not(target_os = "windows"))]
fn is_winedbg_running() -> bool {
    if let Ok(out) = Command::new("ps").args(["-eo", "stat=,args="]).output()
        && out.status.success()
    {
        let txt = String::from_utf8_lossy(&out.stdout);
        return txt.lines().any(|line| {
            let trimmed = line.trim_start();
            let mut parts = trimmed.split_whitespace();
            let stat = parts.next().unwrap_or("");
            if stat.starts_with('Z') {
                return false;
            }
            let args = trimmed[stat.len()..].trim();
            args.contains("winedbg")
        });
    }
    false
}

#[cfg(not(target_os = "windows"))]
fn detect_wine_crash_in_log(log_path: &Path) -> Option<String> {
    let txt = std::fs::read_to_string(log_path).ok()?;
    let mut found_exc = None;
    for line in txt.lines() {
        let low = line.to_ascii_lowercase();
        if low.contains("unhandled exception") {
            found_exc = Some(line.trim().to_string());
        } else if low.contains("80040154") && found_exc.is_some() {
            return Some(format!("{} ({})", found_exc.unwrap(), line.trim()));
        }
    }
    if found_exc.is_none() && txt.contains("Backtrace:") {
        return Some("Wine reported an unhandled crash (Backtrace detected in bedrock.log).".to_string());
    }
    found_exc
}

pub fn stop_bedrock() -> Result<(), String> {
    if let Ok(mut guard) = BEDROCK_CHILD.lock() {
        if let Some(ref mut child) = *guard {
            let _ = child.kill();
            let _ = child.try_wait();
            *guard = None;
        }
    }
    #[cfg(unix)]
    {
        let _ = Command::new("pkill")
            .args(["-f", "Minecraft.Windows.exe"])
            .output();
        let wine = detect_wine_runtime();
        if !wine.binary_path.is_empty()
            && let Some(bin_dir) = PathBuf::from(&wine.binary_path).parent()
        {
            let wineserver = bin_dir.join("wineserver");
            if wineserver.is_file() {
                let _ = Command::new(wineserver)
                    .arg("-k")
                    .env("WINEPREFIX", &wine.prefix_path)
                    .output();
            }
        }
    }
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/F", "/IM", "Minecraft.Windows.exe"])
            .output();
    }
    set_status(false, "idle", 0, "Bedrock Client stopped.", None, None);
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn wine_has_metal_dxmt(bin: &Path) -> bool {
    bin.parent()
        .and_then(|p| p.parent())
        .is_some_and(|base| base.join("lib/wine/x86_64-unix/winemetal.so").is_file())
}

#[cfg(any(test, not(target_os = "windows")))]
fn wine_prefix_initialized(prefix: &Path) -> bool {
    prefix.join("drive_c/windows/system32").is_dir() && prefix.join("system.reg").is_file()
}

pub fn detect_wine_runtime() -> WineRuntimeInfo {
    #[cfg(target_os = "windows")]
    {
        WineRuntimeInfo {
            detected: true,
            managed: true,
            name: "Windows Native (DirectX)".to_string(),
            binary_path: String::new(),
            prefix_path: String::new(),
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let prefix = wine_prefix_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();

        for root in all_bedrock_roots() {
            let rt = root.join("runtime");
            for rel in [
                "Wine/bin/wine64",
                "Wine/bin/wine",
                "bin/wine64",
                "bin/wine",
                "wine/bin/wine64",
            ] {
                let c = rt.join(rel);
                if c.is_file() {
                    return WineRuntimeInfo {
                        detected: true,
                        managed: true,
                        name: "Gala Built-in Wine Engine (Metal DXMT)".to_string(),
                        binary_path: c.to_string_lossy().to_string(),
                        prefix_path: prefix,
                    };
                }
            }
            for rel in ["Wine/bin/wine64", "engine/bin/wine64"] {
                let c = root.join(rel);
                if c.is_file() {
                    return WineRuntimeInfo {
                        detected: true,
                        managed: true,
                        name: "Gala Wine Engine".to_string(),
                        binary_path: c.to_string_lossy().to_string(),
                        prefix_path: prefix,
                    };
                }
            }
        }

        if let Ok(home) = std::env::var("HOME") {
            let home = PathBuf::from(home);
            for c in [
                home.join("Library/Application Support/Flarial/macOS/engine/Libraries/Wine/bin/wine64"),
                home.join("Library/Application Support/Flarial/macOS/engine/Libraries/Wine/bin/wine"),
                PathBuf::from("/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine64"),
                PathBuf::from("/Applications/Whisky.app/Contents/Resources/WhiskyWine/bin/wine64"),
            ] {
                if c.is_file() {
                    return WineRuntimeInfo {
                        detected: true,
                        managed: false,
                        name: "Wine Engine".to_string(),
                        binary_path: c.to_string_lossy().to_string(),
                        prefix_path: prefix,
                    };
                }
            }
            for c in [
                PathBuf::from("/opt/homebrew/bin/wine64"),
                PathBuf::from("/Applications/Wine Staging.app/Contents/Resources/wine/bin/wine64"),
                PathBuf::from("/usr/local/bin/wine64"),
            ] {
                if c.is_file() && wine_has_metal_dxmt(&c) {
                    return WineRuntimeInfo {
                        detected: true,
                        managed: false,
                        name: "Wine Engine (Metal)".to_string(),
                        binary_path: c.to_string_lossy().to_string(),
                        prefix_path: prefix,
                    };
                }
            }
        }

        WineRuntimeInfo {
            detected: false,
            managed: false,
            name: "Auto-installs on Launch".to_string(),
            binary_path: String::new(),
            prefix_path: prefix,
        }
    }
}

fn ensure_bundled_bedrock_tools(root: &Path) {
    let tools = root.join("tools");
    let _ = std::fs::create_dir_all(&tools);

    let wrapper_path = tools.join("launch-wrapper.sh");
    let wrapper_bytes = include_str!("../../bedrock-tools/launch-wrapper.sh");
    if std::fs::read_to_string(&wrapper_path).ok().as_deref() != Some(wrapper_bytes)
        && std::fs::write(&wrapper_path, wrapper_bytes).is_ok()
    {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&wrapper_path, std::fs::Permissions::from_mode(0o755));
        }
    }

    // Closed Bedrock runtime binaries are not part of the public source tree.
    let bundled: [(&str, &[u8]); 0] = [];
    for (name, bytes) in bundled {
        let dst = tools.join(name);
        if std::fs::read(&dst).ok().as_deref() != Some(bytes) {
            let _ = std::fs::write(&dst, bytes);
        }
    }
}

async fn extract_zip_clean(archive_path: &Path, dest_dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    let reader = ZipFileReader::new(archive_path)
        .await
        .map_err(|e| format!("Invalid zip {}: {e}", archive_path.display()))?;

    let mut inner_x64_idx: Option<usize> = None;
    for (idx, entry) in reader.file().entries().iter().enumerate() {
        if let Ok(name) = entry.filename().as_str() {
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".appx")
                && (lower.contains("x64") || lower.contains("amd64"))
                && !lower.contains("scale-")
                && !lower.contains("language-")
            {
                inner_x64_idx = Some(idx);
                break;
            }
        }
    }

    if let Some(idx) = inner_x64_idx {
        let inner_path = dest_dir.join("_inner_x64.appx");
        {
            let mut r = reader
                .reader_with_entry(idx)
                .await
                .map_err(|e| e.to_string())?;
            let mut f = tokio::fs::File::create(&inner_path)
                .await
                .map_err(|e| e.to_string())?;
            let mut buf = Vec::new();
            r.read_to_end_checked(&mut buf)
                .await
                .map_err(|e| e.to_string())?;
            f.write_all(&buf).await.map_err(|e| e.to_string())?;
        }
        Box::pin(extract_zip_clean(&inner_path, dest_dir)).await?;
        let _ = std::fs::remove_file(&inner_path);
        return Ok(());
    }

    for idx in 0..reader.file().entries().len() {
        let entry = &reader.file().entries()[idx];
        let Ok(name) = entry.filename().as_str() else {
            continue;
        };
        let sanitized = name.replace('\\', "/");
        if sanitized.contains("..") {
            continue;
        }
        let out_path = dest_dir.join(&sanitized);
        if sanitized.ends_with('/') {
            let _ = std::fs::create_dir_all(&out_path);
            continue;
        }
        if let Some(parent) = out_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(mut r) = reader.reader_with_entry(idx).await {
            let mut buf = Vec::new();
            if r.read_to_end_checked(&mut buf).await.is_ok() {
                let _ = std::fs::write(&out_path, &buf);
            }
        }
    }
    Ok(())
}

async fn ensure_remote_bedrock_tools(root: &Path) {
    ensure_bundled_bedrock_tools(root);
    let tools = root.join("tools");
    let client_dll = tools.join("Gala.Bedrock.Client.dll");
    let injector = tools.join("injector.exe");
    let stamp_path = tools.join(".bedrock-tools.sha256");

    let Ok(http) = reqwest::Client::builder()
        .user_agent("GalaClient/One (https://galaclient.com)")
        .timeout(std::time::Duration::from_secs(60))
        .build()
    else {
        return;
    };

    let remote_sha = match http
        .get(GALA_BEDROCK_TOOLS_SHA_URL)
        .timeout(std::time::Duration::from_secs(8))
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => r.text().await.ok().map(|s| s.trim().to_string()),
        _ => None,
    };

    let local_sha = std::fs::read_to_string(&stamp_path)
        .ok()
        .map(|s| s.trim().to_string());
    let has_core = client_dll.is_file() && injector.is_file();
    let needs_download = !has_core
        || remote_sha
            .as_deref()
            .is_some_and(|r| !r.is_empty() && local_sha.as_deref() != Some(r));

    if !needs_download {
        return;
    }

    if let Ok(resp) = http.get(GALA_BEDROCK_TOOLS_URL).send().await
        && resp.status().is_success()
        && let Ok(bytes) = resp.bytes().await
    {
        let zip_path = tools.join("Gala-Bedrock-Tools.zip");
        if std::fs::write(&zip_path, &bytes).is_ok() {
            if extract_zip_clean(&zip_path, &tools).await.is_ok() {
                let vault = tools.join("gala_vault.dll");
                let compat_vault = tools.join("flarial_vault.dll");
                if vault.is_file() && !compat_vault.is_file() {
                    let _ = std::fs::copy(&vault, &compat_vault);
                }
                if let Some(ref sha) = remote_sha {
                    let _ = std::fs::write(&stamp_path, sha);
                }
            }
            let _ = std::fs::remove_file(&zip_path);
        }
    }
    ensure_bundled_bedrock_tools(root);
}

pub fn patch_gala_bedrock_client_dll(dll_path: &Path) {
    let Ok(mut data) = std::fs::read(dll_path) else {
        return;
    };
    let mut modified = false;

    let purple_splash = b"\xc2\xa7dGala on Top!";
    for target in [b"Gala on Top!   ", b"Flarial on Top!", b"Flarial on top!"] {
        if let Some(pos) = data.windows(target.len()).position(|w| w == target) {
            data[pos..pos + purple_splash.len()].copy_from_slice(purple_splash);
            modified = true;
        }
    }

    if data.len() > 0x1b1e5b && &data[0x1b1e57..0x1b1e5b] == b"\xff\x4a\x5d\xff" {
        data[0x1b1e57..0x1b1e5b].copy_from_slice(b"\xa8\x55\xf7\xff");
        modified = true;
    }
    if data.len() > 0x1b1e63 && &data[0x1b1e5f..0x1b1e63] == b"\xff\x23\x3a\xff" {
        data[0x1b1e5f..0x1b1e63].copy_from_slice(b"\x8b\x5c\xf6\xff");
        modified = true;
    }

    // Replace Flarial's hardcoded ClickGUI red theme defaults in .rdata so fresh/reset configs
    // and hardcoded buttons/accents use Gala Purple instead of red.
    for (old_hex, new_hex) in [
        (&b"\x008b767a\x00"[..], &b"\x00C4B5FD\x00"[..]),
        (&b"\x007d1820\x00"[..], &b"\x003B1D5E\x00"[..]),
        (&b"\x00ff233a\x00"[..], &b"\x009333EA\x00"[..]),
        (&b"\x009a6b72\x00"[..], &b"\x00A78BFA\x00"[..]),
        (&b"\x00704b52\x00"[..], &b"\x006D28D9\x00"[..]),
        (&b"\x003f2a2d\x00"[..], &b"\x00281D42\x00"[..]),
        (&b"\x00201a1b\x00"[..], &b"\x00161124\x00"[..]),
        (&b"\x00120e0f\x00"[..], &b"\x000F0B19\x00"[..]),
        (&b"\x001c1616\x00"[..], &b"\x00140E22\x00"[..]),
        (&b"\x008b1b25\x00"[..], &b"\x005B21B6\x00"[..]),
        (&b"\x00ff2438\x00"[..], &b"\x00A855F7\x00"[..]),
        (&b"\x00943c3c\x00"[..], &b"\x007C3AED\x00"[..]),
        (&b"\x00302728\x00"[..], &b"\x00221938\x00"[..]),
        (&b"\x002f2022\x00"[..], &b"\x001E1633\x00"[..]),
        (&b"\x00705d60\x00"[..], &b"\x005B4880\x00"[..]),
        (&b"\x001A1313\x00"[..], &b"\x00140E21\x00"[..]),
        (&b"\x00FE4443\x00"[..], &b"\x00A855F7\x00"[..]),
        (&b"\x00D0A0A8\x00"[..], &b"\x00D8B4FE\x00"[..]),
    ] {
        debug_assert_eq!(old_hex.len(), new_hex.len());
        let mut search_from = 0usize;
        while let Some(rel) = data[search_from..].windows(old_hex.len()).position(|w| w == old_hex) {
            let pos = search_from + rel;
            data[pos..pos + new_hex.len()].copy_from_slice(new_hex);
            modified = true;
            search_from = pos + new_hex.len();
        }
    }

    // Patch hardcoded D2D float4 accent reds inside PE .rdata (never touch .text instructions).
    if let Some((rdata_start, rdata_end)) = pe_section_raw_range(&data, b".rdata") {
        let end = rdata_end.min(data.len());
        if rdata_start < end {
            let gala_purple_f4: [u8; 16] = [
                0x69, 0x69, 0x28, 0x3f, // 0.65882355 (#A8)
                0xab, 0xaa, 0xaa, 0x3e, // 0.33333334 (#55)
                0x78, 0xf7, 0x77, 0x3f, // 0.96862745 (#F7)
                0x00, 0x00, 0x80, 0x3f, // 1.0
            ];
            let red_f4_variants: [[u8; 16]; 2] = [
                [
                    0x00, 0x00, 0x80, 0x3f, 0xb8, 0x1e, 0x85, 0x3e, 0xb8, 0x1e, 0x85, 0x3e, 0x00,
                    0x00, 0x80, 0x3f,
                ],
                [
                    0x00, 0xff, 0x7e, 0x3f, 0x89, 0x88, 0x88, 0x3e, 0x87, 0x86, 0x86, 0x3e, 0x00,
                    0x00, 0x80, 0x3f,
                ],
            ];
            for needle in &red_f4_variants {
                let mut from = rdata_start;
                while let Some(rel) = data[from..end].windows(16).position(|w| w == needle) {
                    let pos = from + rel;
                    data[pos..pos + 16].copy_from_slice(&gala_purple_f4);
                    modified = true;
                    from = pos + 16;
                }
            }
        }
    }

    for (old_b, new_b) in [
        (&b"No Flarial Chat Icon"[..], &b"No Gala Chat Icon   "[..]),
        (&b" Gala User   s Online"[..], &b" Gala Users Online   "[..]),
        (
            &b"https://api.flarial.xyz/api/v2/client/partner-session\0"[..],
            &b"https://galaclient.com/api/v2/client/partner-session\0\0"[..],
        ),
        (
            &b"https://api.flarial.xyz/api/v2/account\0"[..],
            &b"https://galaclient.com/api/v2/account\0\0"[..],
        ),
        (&b"https://api.flarial.xyz\0"[..], &b"https://galaclient.com\0\0"[..]),
        (&b"wss://api.flarial.xyz\0"[..], &b"wss://galaclient.com\0\0"[..]),
        (
            &b"https://account.flarial.xyz\0"[..],
            &b"https://galaclient.com\0\0\0\0\0\0"[..],
        ),
        (&b"api.flarial.xyz\0"[..], &b"galaclient.com\0\0"[..]),
    ] {
        debug_assert_eq!(old_b.len(), new_b.len());
        while let Some(pos) = data.windows(old_b.len()).position(|w| w == old_b) {
            data[pos..pos + new_b.len()].copy_from_slice(new_b);
            modified = true;
        }
    }

    if modified {
        let _ = std::fs::write(dll_path, &data);
    }
}

fn pe_section_raw_range(data: &[u8], section_name: &[u8]) -> Option<(usize, usize)> {
    if data.len() < 0x40 || &data[0..2] != b"MZ" {
        return None;
    }
    let pe_off = u32::from_le_bytes(data[0x3c..0x40].try_into().ok()?) as usize;
    if pe_off + 24 > data.len() || &data[pe_off..pe_off + 4] != b"PE\0\0" {
        return None;
    }
    let num_sec = u16::from_le_bytes(data[pe_off + 6..pe_off + 8].try_into().ok()?) as usize;
    let opt_size = u16::from_le_bytes(data[pe_off + 20..pe_off + 22].try_into().ok()?) as usize;
    let sec_start = pe_off + 24 + opt_size;
    for i in 0..num_sec {
        let off = sec_start + i * 40;
        if off + 40 > data.len() {
            break;
        }
        let raw_name = &data[off..off + 8];
        let trimmed = raw_name.split(|b| *b == 0).next().unwrap_or(&[]);
        if trimmed == section_name {
            let raw_size = u32::from_le_bytes(data[off + 16..off + 20].try_into().ok()?) as usize;
            let raw_ptr = u32::from_le_bytes(data[off + 20..off + 24].try_into().ok()?) as usize;
            return Some((raw_ptr, raw_ptr.saturating_add(raw_size)));
        }
    }
    None
}

fn apply_gala_bedrock_client_theme_and_logo_dir(client_dir: &Path) {
    if !client_dir.is_dir() {
        return;
    }
    let gala_logo = include_bytes!("../../bedrock-tools/gala-logo-128.png");
    let gala_glyph = include_bytes!("../../bedrock-tools/gala-glyph-4096.png");

    let assets_dir = client_dir.join("assets");
    if assets_dir.is_dir() {
        let glyph_target = assets_dir.join("flarial-glyph_FF.png");
        if std::fs::read(&glyph_target).ok().as_deref() != Some(gala_glyph) {
            let _ = std::fs::write(&glyph_target, gala_glyph);
        }
        for logo_name in [
            "red-logo.png",
            "white-logo.png",
            "dev-logo.png",
            "supporter-logo.png",
            "gamer-logo.png",
            "partner-logo.png",
            "media-logo.png",
            "booster-logo.png",
        ] {
            let target = assets_dir.join(logo_name);
            if std::fs::read(&target).ok().as_deref() != Some(gala_logo) {
                let _ = std::fs::write(&target, gala_logo);
            }
        }
    }

    let marker = client_dir.join(".gala-purple-glass-v3");
    let keybind_marker = client_dir.join(".gala-keybind-rshift-v2");
    let cfg_dir = client_dir.join("Config");
    let cfg_path = cfg_dir.join("default.json");
    let purple_palette: [(&str, &str); 23] = [
        ("flariallogoCol", "A855F7"),
        ("primary1Col", "9333EA"),
        ("primary3Col", "C4B5FD"),
        ("primary4Col", "6D28D9"),
        ("secondary1Col", "281D42"),
        ("secondary2Col", "161124"),
        ("secondary3Col", "0F0B19"),
        ("secondary4Col", "140E22"),
        ("secondary5Col", "5B21B6"),
        ("secondary6Col", "A855F7"),
        ("secondary7Col", "7C3AED"),
        ("secondary8Col", "221938"),
        ("modCardDisabledCol", "3B1D5E"),
        ("modNameTextCol", "C4B5FD"),
        ("modcard1Col", "161124"),
        ("modcard2Col", "1E1633"),
        ("modcard3Col", "281D42"),
        ("modcard4Col", "5B4880"),
        ("modiconCol", "140E21"),
        ("enabledRadioButtonCol", "D8B4FE"),
        ("colors_accent_Col", "A855F7"),
        ("colors_button_enabled_Col", "9333EA"),
        ("colors_button_disabled_Col", "3B1D5E"),
    ];
    let old_red_defaults = [
        "ff233a", "ff2438", "fe4443", "7d1820", "8b1b25", "943c3c", "d0a0a8",
        "201a1b", "120e0f", "1c1616", "302728", "2f2022", "705d60", "1a1313",
        "8b767a", "9a6b72", "704b52", "3f2a2d",
    ];

    if !cfg_path.is_file() {
        let _ = std::fs::create_dir_all(&cfg_dir);
        let mut cg = serde_json::Map::new();
        cg.insert("enabled".to_string(), serde_json::json!(true));
        cg.insert("keybind".to_string(), serde_json::json!("RightShift"));
        cg.insert("editmenubind".to_string(), serde_json::json!("L"));
        cg.insert("blurintensity".to_string(), serde_json::json!(12.0));
        cg.insert("_overrideMode".to_string(), serde_json::json!(false));
        for (k, hex) in purple_palette {
            cg.insert(k.to_string(), serde_json::json!(hex));
        }
        let starter = serde_json::json!({ "ClickGUI": cg });
        if let Ok(pretty) = serde_json::to_string_pretty(&starter) {
            let _ = std::fs::write(&cfg_path, pretty);
            let _ = std::fs::write(&marker, "3");
            let _ = std::fs::write(&keybind_marker, "RightShift");
        }
    } else if let Ok(raw) = std::fs::read_to_string(&cfg_path)
        && let Ok(mut root) = serde_json::from_str::<serde_json::Value>(&raw)
    {
        let mut changed = false;
        let has_red_default = root
            .get("ClickGUI")
            .and_then(|v| v.as_object())
            .is_some_and(|cg| {
                ["primary1Col", "secondary6Col", "flariallogoCol"]
                    .iter()
                    .any(|k| {
                        let s = cg
                            .get(*k)
                            .and_then(|v| v.as_str().or_else(|| v.get("hex").and_then(|h| h.as_str())))
                            .unwrap_or("")
                            .trim_start_matches('#');
                        old_red_defaults.iter().any(|r| s.eq_ignore_ascii_case(r))
                    })
            });
        let needs_theme = !marker.is_file() || has_red_default;
        let needs_bind = !keybind_marker.is_file();

        if (needs_theme || needs_bind)
            && let Some(cg) = root.get_mut("ClickGUI").and_then(|v| v.as_object_mut())
        {
            if needs_theme {
                for (k, hex) in purple_palette {
                    match cg.get_mut(k) {
                        Some(serde_json::Value::Object(obj)) => {
                            obj.insert("hex".to_string(), serde_json::json!(hex));
                        }
                        _ => {
                            cg.insert(k.to_string(), serde_json::json!(hex));
                        }
                    }
                }
                cg.insert("blurintensity".to_string(), serde_json::json!(12.0));
                cg.insert("_overrideMode".to_string(), serde_json::json!(false));
                changed = true;
            }
            if needs_bind {
                let cur_bind = cg
                    .get("keybind")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if cur_bind.is_empty()
                    || cur_bind.eq_ignore_ascii_case("K")
                    || cur_bind.eq_ignore_ascii_case("SHIFT")
                {
                    cg.insert("keybind".to_string(), serde_json::json!("RightShift"));
                    changed = true;
                }
            }
        }
        if changed && let Ok(updated) = serde_json::to_string_pretty(&root) {
            let _ = std::fs::write(&cfg_path, updated);
        }
        let _ = std::fs::write(&marker, "3");
        let _ = std::fs::write(&keybind_marker, "RightShift");
    }

    // Write signed-in Gala Account session metadata alongside Bedrock Client so it auto-detects Gala Account,
    // or clear stale session file if signed out so another account never leaks.
    let _ = std::fs::write(
        client_dir.join("gala-channel.txt"),
        if oneclient_common::paths::is_dev_channel() {
            "bedrock-dev"
        } else {
            "bedrock"
        },
    );
    if let Some(session) = oneclient_polyplus::gala_account::load()
        && let Ok(raw) = serde_json::to_string_pretty(&session)
    {
        let _ = std::fs::write(client_dir.join("gala-session.json"), raw);
    } else {
        let _ = std::fs::remove_file(client_dir.join("gala-session.json"));
    }
}

fn build_gala_bedrock_overlay_payload(client_payload: Option<&str>) -> String {
    if let Some(p) = client_payload {
        return p.to_string();
    }
    serde_json::json!({
        "channel": if oneclient_common::paths::is_dev_channel() { "bedrock-dev" } else { "bedrock" },
    })
    .to_string()
}

fn build_gala_bedrock_launcher_payload() -> Option<String> {
    let session = oneclient_polyplus::gala_account::load()?;
    let tok = session.token.trim();
    if tok.is_empty() || tok.chars().any(char::is_whitespace) {
        return None;
    }
    let account_id = oneclient_polyplus::gala_account::synthetic_uuid(&session.gala_username);
    Some(
        serde_json::json!({
            "access_token": tok,
            "gala_username": session.gala_username,
            "account_id": account_id.to_string(),
            "avatar_url": session.avatar_url,
            "nexgems": session.nexgems,
            "channel": if oneclient_common::paths::is_dev_channel() { "bedrock-dev" } else { "bedrock" },
        })
        .to_string(),
    )
}

fn telemetry_client_id() -> String {
    if let Ok(data_root) = oneclient_common::paths::data_dir() {
        let id_path = data_root.join("gala_telemetry_id");
        if let Ok(existing) = std::fs::read_to_string(&id_path) {
            let trimmed = existing.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
        let generated = uuid::Uuid::new_v4().to_string();
        let _ = std::fs::write(&id_path, &generated);
        return generated;
    }
    "unknown-client".to_string()
}

pub async fn report_launcher_telemetry(
    edition: &str,
    event: &str,
    version: &str,
    playing: Option<&str>,
) {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .ok();
    let Some(client) = client else {
        return;
    };

    let session_json = oneclient_common::paths::data_dir()
        .ok()
        .and_then(|d| std::fs::read_to_string(d.join("gala_account.json")).ok())
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());

    let gala_username = session_json
        .as_ref()
        .and_then(|v| v.get("gala_username").and_then(|u| u.as_str()))
        .map(ToOwned::to_owned);
    let gala_token = session_json
        .as_ref()
        .and_then(|v| v.get("token").and_then(|t| t.as_str()))
        .map(ToOwned::to_owned);
    let client_id = telemetry_client_id();

    let _ = client
        .post("https://galaclient.com/api/telemetry/event")
        .json(&serde_json::json!({
            "clientId": client_id,
            "edition": edition,
            "event": event,
            "version": version,
            "galaUsername": gala_username,
            "os": std::env::consts::OS,
        }))
        .send()
        .await;

    if let Some(tok) = gala_token
        && (playing.is_some() || event == "exit")
    {
        let _ = client
            .post("https://galaclient.com/api/gala-account/presence")
            .bearer_auth(tok)
            .json(&serde_json::json!({
                "online": true,
                "playing": playing,
                "server": serde_json::Value::Null,
            }))
            .send()
            .await;
    }
}

async fn report_gala_bedrock_event(event: &str, version: &str, playing: Option<&str>) {
    report_launcher_telemetry("bedrock", event, version, playing).await;
}

#[cfg(not(target_os = "windows"))]
fn apply_gala_bedrock_client_theme_and_logo(prefix: &Path) {
    if let Ok(users) = std::fs::read_dir(prefix.join("drive_c/users")) {
        for entry in users.flatten() {
            let uname = entry.file_name();
            let uname_s = uname.to_string_lossy();
            if uname_s.eq_ignore_ascii_case("Public")
                || uname_s.eq_ignore_ascii_case("Default")
                || uname_s.eq_ignore_ascii_case("All Users")
            {
                continue;
            }
            for rel in [
                "AppData/Local/Gala/Client",
                "AppData/Local/Flarial/Client",
                "AppData/Roaming/Gala/Client",
                "AppData/Roaming/Flarial/Client",
            ] {
                let dir = entry.path().join(rel);
                if rel == "AppData/Local/Flarial/Client" && entry.path().join("AppData").is_dir() {
                    let _ = std::fs::create_dir_all(&dir);
                }
                apply_gala_bedrock_client_theme_and_logo_dir(&dir);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
#[cfg(not(target_os = "windows"))]
fn ensure_pe_stack_reserve_16mb(exe_path: &Path) {
    if let Ok(mut f) = std::fs::OpenOptions::new().read(true).write(true).open(exe_path) {
        let mut header = [0u8; 2];
        if f.read_exact(&mut header).is_err() || &header != b"MZ" {
            return;
        }
        if f.seek(SeekFrom::Start(0x3C)).is_err() {
            return;
        }
        let mut lfanew_bytes = [0u8; 4];
        if f.read_exact(&mut lfanew_bytes).is_err() {
            return;
        }
        let lfanew = u32::from_le_bytes(lfanew_bytes) as u64;
        if f.seek(SeekFrom::Start(lfanew + 24)).is_err() {
            return;
        }
        let mut magic_bytes = [0u8; 2];
        if f.read_exact(&mut magic_bytes).is_err() {
            return;
        }
        if u16::from_le_bytes(magic_bytes) == 0x20B {
            let stack_off = lfanew + 24 + 72;
            if f.seek(SeekFrom::Start(stack_off)).is_err() {
                return;
            }
            let mut stack_bytes = [0u8; 8];
            if f.read_exact(&mut stack_bytes).is_err() {
                return;
            }
            if u64::from_le_bytes(stack_bytes) < 16 * 1024 * 1024
                && f.seek(SeekFrom::Start(stack_off)).is_ok()
            {
                let _ = f.write_all(&(16u64 * 1024 * 1024).to_le_bytes());
            }
        }
    }
}

#[cfg(any(test, not(target_os = "windows")))]
fn winrt_registry_is_complete(system_reg: &str) -> bool {
    let low = system_reg.to_ascii_lowercase();
    [
        "activatableclassid\\\\microsoft.windows.storage.pickers.fileopenpicker",
        "activatableclassid\\\\microsoft.windows.storage.pickers.filesavepicker",
        "activatableclassid\\\\windows.applicationmodel.datatransfer.datatransfermanager",
        "activatableclassid\\\\windows.ui.text.core.coretextservicesmanager",
        "activatableclassid\\\\windows.ui.viewmanagement.core.coreinputview",
        "activatableclassid\\\\windows.security.credentials.passwordvault",
        "activatableclassid\\\\windows.applicationmodel.core.coreapplication",
        "activatableclassid\\\\windows.ui.core.corewindow",
        "activatableclassid\\\\windows.storage.streams.inmemoryrandomaccessstream",
        "activatableclassid\\\\windows.data.json.jsonarray",
        "b773d0f8-01f8-41e7-9f23-6871da0aacff",
        "mcwinrt.dll",
        "gala_vault.dll",
        "gameinputredist.dll",
    ]
    .iter()
    .all(|needle| low.contains(needle))
}

#[cfg(not(target_os = "windows"))]
fn ensure_wine_winrt_registry(prefix: &Path, wine_bin: &str, force: bool) -> Result<(), String> {
    let sys_reg = prefix.join("system.reg");
    if !force
        && let Ok(contents) = std::fs::read_to_string(&sys_reg)
        && winrt_registry_is_complete(&contents)
    {
        return Ok(());
    }

    const WINRT_GAMEINPUT_REG: &str = r#"Windows Registry Editor Version 5.00

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Microsoft.Windows.Storage.Pickers.FileOpenPicker]
"ActivationType"=dword:00000000
"DllPath"="mcwinrt.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Microsoft.Windows.Storage.Pickers.FileSavePicker]
"ActivationType"=dword:00000000
"DllPath"="mcwinrt.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Storage.Pickers.FileSavePicker]
"ActivationType"=dword:00000000
"DllPath"="mcwinrt.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.ApplicationModel.DataTransfer.DataTransferManager]
"ActivationType"=dword:00000000
"DllPath"="mcwinrt.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Foundation.Metadata.ApiInformation]
"ActivationType"=dword:00000000
"DllPath"="mcwinrt.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Globalization.Language]
"ActivationType"=dword:00000000
"DllPath"="mcwinrt.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Storage.StorageFile]
"ActivationType"=dword:00000000
"DllPath"="mcwinrt.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.UI.Text.Core.CoreTextEditContext]
"ActivationType"=dword:00000000
"DllPath"="mcwinrt.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.UI.Text.Core.CoreTextServicesManager]
"ActivationType"=dword:00000000
"DllPath"="mcwinrt.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.UI.ViewManagement.Core.CoreInputView]
"ActivationType"=dword:00000000
"DllPath"="mcwinrt.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Security.Credentials.PasswordCredential]
"ActivationType"=dword:00000000
"DllPath"="gala_vault.dll"
"Threading"=dword:00000000
"TrustLevel"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Security.Credentials.PasswordVault]
"ActivationType"=dword:00000000
"DllPath"="gala_vault.dll"
"Threading"=dword:00000000
"TrustLevel"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.ApplicationModel.Core.CoreApplication]
"ActivationType"=dword:00000000
"DllPath"="twinapi.appcore.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Data.Json.JsonArray]
"ActivationType"=dword:00000000
"DllPath"="windows.web.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Devices.Enumeration.DeviceInformation]
"ActivationType"=dword:00000000
"DllPath"="windows.devices.enumeration.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Storage.Streams.InMemoryRandomAccessStream]
"ActivationType"=dword:00000000
"DllPath"="windows.storage.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.UI.Core.CoreWindow]
"ActivationType"=dword:00000000
"DllPath"="windows.ui.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.UI.Input.RadialController]
"ActivationType"=dword:00000000
"DllPath"="windows.ui.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.UI.Input.RadialControllerConfiguration]
"ActivationType"=dword:00000000
"DllPath"="windows.ui.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.UI.Input.RadialControllerMenuItem]
"ActivationType"=dword:00000000
"DllPath"="windows.ui.dll"
"Threading"=dword:00000000

[HKEY_LOCAL_MACHINE\Software\Classes\AppID\{501FB925-9428-47FF-A5C6-E267C26FFEEE}]
@="GameInput Redist Service"
"LocalService"="GameInputRedistService"

[HKEY_LOCAL_MACHINE\Software\Classes\CLSID\{6F64F9F3-42D4-4D3B-90D5-1FAFECB8D53B}\InProcServer32]
@="C:\\windows\\system32\\GameInputRedist.dll"
"ThreadingModel"="Free"

[HKEY_LOCAL_MACHINE\Software\Classes\CLSID\{B773D0F8-01F8-41E7-9F23-6871DA0AACFF}]
@="GameInputService"
"AppID"="{501FB925-9428-47FF-A5C6-E267C26FFEEE}"

[HKEY_LOCAL_MACHINE\Software\Microsoft\GameInput]
"RedistDir"="C:\\windows\\system32"
"#;

    let tmp_reg = prefix.join("gala_winrt_init.reg");
    std::fs::write(&tmp_reg, WINRT_GAMEINPUT_REG.replace('\n', "\r\n"))
        .map_err(|e| format!("Failed writing temporary Wine WinRT registry file: {e}"))?;

    let win_reg_path = format!("Z:{}", tmp_reg.to_string_lossy().replace('/', "\\"));
    let mut cmd = Command::new(wine_bin);
    cmd.args(["reg", "import", &win_reg_path])
        .env("WINEPREFIX", prefix)
        .env("WINEARCH", "win64")
        .env("WINEDEBUG", "-all")
        .env("WINEDLLOVERRIDES", "winemenubuilder.exe=d;mscoree=d;mshtml=d");
    if let Some(bin_dir) = Path::new(wine_bin).parent() {
        let old_path = std::env::var("PATH").unwrap_or_default();
        cmd.env("PATH", format!("{}:{}", bin_dir.to_string_lossy(), old_path));
    }
    let st = cmd
        .status()
        .map_err(|e| format!("Failed importing Wine WinRT registry: {e}"))?;
    if let Some(bin_dir) = Path::new(wine_bin).parent() {
        let ws = bin_dir.join("wineserver");
        if ws.is_file() {
            let _ = Command::new(ws)
                .arg("-w")
                .env("WINEPREFIX", prefix)
                .status();
        }
    }
    let _ = std::fs::remove_file(&tmp_reg);
    if !st.success() {
        return Err(format!("Wine reg import failed with status {st}."));
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn ensure_wine_system32_shims(prefix: &Path, wine_bin: &str) {
    let sys32 = prefix.join("drive_c/windows/system32");
    if !sys32.is_dir() {
        return;
    }
    if let Ok(root) = bedrock_root() {
        ensure_bundled_bedrock_tools(&root);
        let tools = root.join("tools");
        for s in [
            "mcwinrt.dll",
            "xgameruntime.dll",
            "GameInputRedist.dll",
            "gala_vault.dll",
            "flarial_vault.dll",
            "d3d12.dll",
        ] {
            let src = tools.join(s);
            if src.is_file() {
                let _ = std::fs::copy(&src, sys32.join(s));
            }
        }
        let _ = std::fs::remove_file(sys32.join("api-ms-win-core-psm-appnotify-l1-1-0.dll"));
        if let Some(wine_x64) = PathBuf::from(wine_bin)
            .parent()
            .and_then(|p| p.parent())
            .map(|b| b.join("lib/wine/x86_64-windows"))
        {
            for sysdll in [
                "twinapi.appcore.dll",
                "windows.ui.core.textinput.dll",
                "windows.ui.dll",
                "windows.storage.dll",
                "windows.web.dll",
            ] {
                let src = wine_x64.join(sysdll);
                if src.is_file() {
                    let _ = std::fs::copy(&src, sys32.join(sysdll));
                }
            }
        }
        let dxmt_dlls = ["d3d11.dll", "dxgi.dll", "winemetal.dll", "d3d10core.dll"];
        let tools_dxmt = tools.join("dxmt");
        let engine_dxmt = PathBuf::from(wine_bin)
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
            .map(|libs| libs.join("DXMT/x64"));
        for d in dxmt_dlls {
            let src = if tools_dxmt.join(d).is_file() {
                Some(tools_dxmt.join(d))
            } else if let Some(ref ed) = engine_dxmt
                && ed.join(d).is_file()
            {
                Some(ed.join(d))
            } else {
                None
            };
            if let Some(src_path) = src {
                let _ = std::fs::copy(&src_path, sys32.join(d));
            }
        }
    }
    apply_gala_bedrock_client_theme_and_logo(prefix);
}

#[cfg(any(test, not(target_os = "windows")))]
fn is_valid_xodus_keyring(path: &Path) -> bool {
    let Ok(txt) = std::fs::read_to_string(path) else {
        return false;
    };
    let trimmed = txt.trim_start();
    if trimmed.is_empty()
        || trimmed.starts_with('<')
        || trimmed.to_ascii_lowercase().contains("<html")
    {
        return false;
    }
    trimmed.contains("Xodus") || (trimmed.starts_with('{') && trimmed.contains("secret"))
}

fn parse_total_from_content_range(header: Option<&reqwest::header::HeaderValue>) -> Option<u64> {
    let s = header?.to_str().ok()?;
    let slash = s.rsplit('/').next()?.trim();
    if slash == "*" {
        return None;
    }
    slash.parse::<u64>().ok()
}

async fn download_file_resumable<F>(
    client: &reqwest::Client,
    url: &str,
    dest_path: &Path,
    mut on_progress: F,
) -> Result<(), String>
where
    F: FnMut(u64, u64),
{
    let part_path = dest_path.with_extension(
        dest_path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| format!("{e}.part"))
            .unwrap_or_else(|| "part".to_string()),
    );
    let existing_len = std::fs::metadata(&part_path)
        .map(|m| if m.is_file() { m.len() } else { 0 })
        .unwrap_or(0);

    let mut req = client.get(url);
    if existing_len > 0 {
        req = req.header(reqwest::header::RANGE, format!("bytes={existing_len}-"));
    }
    let mut resp = req.send().await.map_err(|e| e.to_string())?;
    if resp.status() == reqwest::StatusCode::RANGE_NOT_SATISFIABLE && existing_len > 0 {
        let _ = std::fs::remove_file(&part_path);
        resp = client.get(url).send().await.map_err(|e| e.to_string())?;
    }
    let status = resp.status();
    if !status.is_success() {
        return Err(format!("HTTP status error ({status}) for {url}"));
    }

    let resuming = status == reqwest::StatusCode::PARTIAL_CONTENT && existing_len > 0;
    let total = if resuming {
        parse_total_from_content_range(resp.headers().get(reqwest::header::CONTENT_RANGE))
            .unwrap_or_else(|| existing_len + resp.content_length().unwrap_or(0))
    } else {
        resp.content_length().unwrap_or(0)
    };

    let mut out_file = if resuming {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&part_path)
            .map_err(|e| e.to_string())?
    } else {
        std::fs::File::create(&part_path).map_err(|e| e.to_string())?
    };

    let mut downloaded: u64 = if resuming { existing_len } else { 0 };
    while let Some(chunk) = resp.chunk().await.map_err(|e| e.to_string())? {
        out_file.write_all(&chunk).map_err(|e| e.to_string())?;
        downloaded += chunk.len() as u64;
        on_progress(downloaded, total);
    }
    out_file.flush().map_err(|e| e.to_string())?;
    drop(out_file);

    let actual_len = std::fs::metadata(&part_path)
        .map(|m| m.len())
        .unwrap_or(downloaded);
    if total > 0 && actual_len < total {
        return Err(format!(
            "Incomplete download ({actual_len} / {total} bytes); retry to resume."
        ));
    }
    if actual_len == 0 {
        let _ = std::fs::remove_file(&part_path);
        return Err("Downloaded file was empty.".to_string());
    }
    std::fs::rename(&part_path, dest_path).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(not(target_os = "windows"))]
async fn ensure_macos_wine_runtime(version: &str) -> Result<WineRuntimeInfo, String> {
    let mut resolved = detect_wine_runtime();

    if !resolved.detected {
        set_status(
            true,
            "wine_download",
            10,
            "Downloading Gala Wine Engine for macOS (~309 MB, one-time)...",
            Some(version),
            None,
        );

        let client = reqwest::Client::builder()
            .user_agent("GalaClient/One (https://galaclient.com)")
            .connect_timeout(std::time::Duration::from_secs(30))
            .read_timeout(std::time::Duration::from_secs(60))
            .build()
            .map_err(|e| e.to_string())?;

        let runtime_dir = wine_runtime_dir()?;
        let archive_path = runtime_dir.join("Gala-Wine-Engine.tar.gz");
        let local_cache = PathBuf::from("/tmp/Gala-Wine-Engine.tar.gz");
        if local_cache.is_file() {
            std::fs::copy(&local_cache, &archive_path).map_err(|e| e.to_string())?;
        } else {
            let mut last_err = String::new();
            let mut downloaded = false;
            for url in [GALA_WINE_ENGINE_URL, GALA_WINE_ENGINE_FALLBACK_URL] {
                match download_file_resumable(&client, url, &archive_path, |got, total| {
                    if total > 0 {
                        let pct = 10 + ((got as f64 / total as f64) * 50.0) as u8;
                        set_status(
                            true,
                            "wine_download",
                            pct.min(60),
                            &format!(
                                "Downloading Gala Wine Engine: {:.1} / {:.1} MB ({pct}%)",
                                got as f64 / 1_048_576.0,
                                total as f64 / 1_048_576.0
                            ),
                            Some(version),
                            None,
                        );
                    }
                })
                .await
                {
                    Ok(()) => {
                        downloaded = true;
                        break;
                    }
                    Err(e) => last_err = e,
                }
            }
            if !downloaded {
                return Err(format!("Failed to download Gala Wine Engine: {last_err}"));
            }
        }

        set_status(
            true,
            "wine_extract",
            65,
            "Extracting Gala Wine Engine (Apple Metal / DXMT)...",
            Some(version),
            None,
        );
        let st = Command::new("tar")
            .arg("-xf")
            .arg(&archive_path)
            .arg("-C")
            .arg(&runtime_dir)
            .status()
            .map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&archive_path);
        if !st.success() {
            return Err("Failed to extract Gala Wine Engine archive.".to_string());
        }
        let _ = Command::new("xattr")
            .args(["-dr", "com.apple.quarantine"])
            .arg(&runtime_dir)
            .status();
        let _ = Command::new("chmod")
            .args(["-R", "+x"])
            .arg(&runtime_dir)
            .status();

        resolved = detect_wine_runtime();
        if !resolved.detected {
            return Err("Wine Engine extracted, but wine binary was not found.".to_string());
        }
    }

    let _init_guard = WINE_PREFIX_INIT_LOCK.lock().await;
    let prefix = wine_prefix_dir()?;
    let _ = std::fs::create_dir_all(&prefix);
    if !wine_prefix_initialized(&prefix) {
        set_status(
            true,
            "wine_init",
            78,
            "Initializing Wine prefix for Minecraft Bedrock...",
            Some(version),
            None,
        );
        let mut init_cmd = Command::new(&resolved.binary_path);
        init_cmd
            .args(["wineboot", "--init"])
            .env("WINEPREFIX", &prefix)
            .env("WINEARCH", "win64")
            .env("WINEDEBUG", "-all")
            .env("WINEDLLOVERRIDES", "winemenubuilder.exe=d;mscoree=d;mshtml=d");
        if let Some(bin_dir) = Path::new(&resolved.binary_path).parent() {
            let old_path = std::env::var("PATH").unwrap_or_default();
            init_cmd.env("PATH", format!("{}:{}", bin_dir.to_string_lossy(), old_path));
        }
        let st = init_cmd.status().map_err(|e| format!("Failed to run wineboot: {e}"))?;
        if let Some(bin_dir) = Path::new(&resolved.binary_path).parent() {
            let ws = bin_dir.join("wineserver");
            if ws.is_file() {
                let _ = Command::new(ws)
                    .arg("-w")
                    .env("WINEPREFIX", &prefix)
                    .status();
            }
        }
        for _ in 0..60 {
            if wine_prefix_initialized(&prefix) {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        }
        if !st.success() && !wine_prefix_initialized(&prefix) {
            return Err(format!("Wine prefix initialization failed (exit {st})."));
        }
        if !wine_prefix_initialized(&prefix) {
            return Err(
                "Wine prefix initialized, but system32 directory is missing after waiting for wineserver. Try Repair Wine Prefix in Bedrock Settings."
                    .to_string(),
            );
        }
    }
    ensure_wine_system32_shims(&prefix, &resolved.binary_path);
    ensure_wine_winrt_registry(&prefix, &resolved.binary_path, false)?;
    Ok(resolved)
}

#[cfg(not(target_os = "windows"))]
async fn ensure_xodus_cli() -> Result<(PathBuf, PathBuf), String> {
    if !oneclient_common::paths::is_dev_channel()
        && let Ok(home) = std::env::var("HOME")
    {
        let flarial_xodus = PathBuf::from(&home).join("Library/Application Support/Flarial/macOS/xodus/xodus-cli");
        let flarial_home = PathBuf::from(&home).join("Library/Application Support/Flarial/macOS/xodus-home");
        if flarial_xodus.is_file() && is_valid_xodus_keyring(&flarial_home.join(".xodus-keyring.ron")) {
            return Ok((flarial_xodus, flarial_home));
        }
    }
    let root = bedrock_root()?;
    let xodus_dir = root.join("tools").join("xodus");
    let xodus_home = xodus_dir.join("xodus-home");
    let _ = std::fs::create_dir_all(&xodus_home);
    let xodus_bin = xodus_dir.join("xodus-cli");
    let keyring_file = xodus_home.join(".xodus-keyring.ron");

    let client = reqwest::Client::builder()
        .user_agent("GalaClient/One (https://galaclient.com)")
        .connect_timeout(std::time::Duration::from_secs(30))
        .read_timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())?;

    if !xodus_bin.is_file() {
        let resp = client
            .get("https://galaclient.com/download/xodus-cli.tar.gz")
            .send()
            .await
            .map_err(|e| format!("Failed to fetch xodus-cli: {e}"))?
            .error_for_status()
            .map_err(|e| format!("xodus-cli download returned error: {e}"))?;
        let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
        let tar_path = xodus_dir.join("xodus-cli.tar.gz.tmp");
        std::fs::write(&tar_path, &bytes).map_err(|e| e.to_string())?;
        let st = Command::new("tar")
            .arg("-xzf")
            .arg(&tar_path)
            .arg("-C")
            .arg(&xodus_dir)
            .status()
            .map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&tar_path);
        if !st.success() {
            return Err("Failed to extract xodus-cli archive.".to_string());
        }
        let _ = Command::new("xattr")
            .args(["-dr", "com.apple.quarantine"])
            .arg(&xodus_dir)
            .status();
    }
    if !is_valid_xodus_keyring(&keyring_file) {
        let _ = std::fs::remove_file(&keyring_file);
        let resp = client
            .get("https://galaclient.com/download/xodus-keyring.ron")
            .send()
            .await
            .map_err(|e| format!("Failed to fetch xodus keyring: {e}"))?
            .error_for_status()
            .map_err(|e| format!("xodus keyring download returned error: {e}"))?;
        let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
        let tmp_keyring = xodus_home.join(".xodus-keyring.ron.tmp");
        std::fs::write(&tmp_keyring, &bytes).map_err(|e| e.to_string())?;
        if !is_valid_xodus_keyring(&tmp_keyring) {
            let _ = std::fs::remove_file(&tmp_keyring);
            return Err("Downloaded xodus-keyring.ron is invalid or corrupt.".to_string());
        }
        std::fs::rename(&tmp_keyring, &keyring_file).map_err(|e| e.to_string())?;
    }
    #[cfg(unix)]
    if xodus_bin.is_file() {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&xodus_bin, std::fs::Permissions::from_mode(0o755));
    }
    if xodus_bin.is_file() && is_valid_xodus_keyring(&keyring_file) {
        Ok((xodus_bin, xodus_home))
    } else {
        Err("Failed to prepare xodus decryption tool or keyring".to_string())
    }
}

#[cfg(target_os = "windows")]
fn extract_between(hay: &str, start: &str, end: &str) -> Option<String> {
    let s = hay.find(start)? + start.len();
    let e = hay[s..].find(end)? + s;
    Some(hay[s..e].to_string())
}

#[cfg(target_os = "windows")]
async fn resolve_fe3_download_url(client: &reqwest::Client, update_id: &str) -> Result<String, String> {
    let body = format!(
        r#"<s:Envelope xmlns:a="http://www.w3.org/2005/08/addressing" xmlns:s="http://www.w3.org/2003/05/soap-envelope"><s:Header><a:Action s:mustUnderstand="1">http://www.microsoft.com/SoftwareDistribution/Server/ClientWebService/GetExtendedUpdateInfo2</a:Action><a:MessageID>{msg}</a:MessageID><a:To s:mustUnderstand="1">{ep}</a:To><o:Security s:mustUnderstand="1" xmlns:o="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd"><Timestamp xmlns="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd"><Created>2019-01-01T00:00:00.000Z</Created><Expires>2100-01-01T00:00:00.000Z</Expires></Timestamp><wuws:WindowsUpdateTicketsToken wsu:id="ClientMSA" xmlns:wsu="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd" xmlns:wuws="http://schemas.microsoft.com/msus/2014/10/WindowsUpdateAuthorization"><TicketType Name="MSA" Version="1.0" Policy="MBI_SSL">{msa}</TicketType></wuws:WindowsUpdateTicketsToken></o:Security></s:Header><s:Body><GetExtendedUpdateInfo2 xmlns="http://www.microsoft.com/SoftwareDistribution/Server/ClientWebService"><updateIDs><UpdateIdentity><UpdateID>{uid}</UpdateID><RevisionNumber>1</RevisionNumber></UpdateIdentity></updateIDs><infoTypes><XmlUpdateFragmentType>FileUrl</XmlUpdateFragmentType><XmlUpdateFragmentType>FileDecryption</XmlUpdateFragmentType></infoTypes><deviceAttributes>{dev}</deviceAttributes></GetExtendedUpdateInfo2></s:Body></s:Envelope>"#,
        msg = FE3_MESSAGE_ID,
        ep = SECURED_ENDPOINT,
        msa = MSA_DEVICE_TOKEN,
        uid = update_id,
        dev = DEVICE_ATTRS_AMD64,
    );
    let resp = client
        .post(SECURED_ENDPOINT)
        .header("Content-Type", "application/soap+xml; charset=utf-8")
        .body(body)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    let dec = resp.replace("&amp;", "&");
    let mut best: Option<String> = None;
    for chunk in dec.split("<FileLocation>").skip(1) {
        if let Some(url) = extract_between(chunk, "<Url>", "</Url>")
            && url.starts_with("http://tlu.dl.delivery.mp.microsoft.com")
            && best.as_ref().is_none_or(|b| url.len() > b.len())
        {
            best = Some(url);
        }
    }
    best.ok_or_else(|| "Microsoft delivery returned no URL for this Bedrock version.".to_string())
}

fn resolve_gdk_from_json(raw: &str, version: &str) -> Vec<String> {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    let mut urls = Vec::new();
    for section in ["release", "preview"] {
        if let Some(arr) = val[section][version].as_array() {
            for item in arr {
                if let Some(u) = item.as_str()
                    && !urls.iter().any(|existing| existing == u)
                {
                    urls.push(u.to_string());
                }
            }
        }
    }
    urls
}

fn parse_gdk_versions_json(raw: &str, installed: &[String]) -> Vec<BedrockVersionEntry> {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (section, channel) in [("release", "GDK Release"), ("preview", "GDK Preview")] {
        let Some(obj) = val[section].as_object() else {
            continue;
        };
        let mut entries: Vec<(String, String)> = obj
            .iter()
            .filter_map(|(ver, urls)| {
                let u = urls.as_array()?.first()?.as_str()?.to_string();
                Some((ver.clone(), u))
            })
            .collect();
        entries.sort_by(|a, b| parse_ver_key(&b.0).cmp(&parse_ver_key(&a.0)));
        for (ver, dl_url) in entries {
            if seen.insert(ver.clone()) {
                out.push(BedrockVersionEntry {
                    installed: installed.iter().any(|i| i == &ver),
                    version: ver,
                    update_id: dl_url,
                    channel: channel.to_string(),
                });
            }
        }
    }
    out
}

pub async fn list_available_versions() -> Result<Vec<BedrockVersionEntry>, String> {
    let installed = installed_versions_list();
    let client = reqwest::Client::builder()
        .user_agent("GalaClient/One (https://galaclient.com)")
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;

    let mut seen = HashSet::new();
    let mut out = Vec::new();

    if let Ok(resp) = client.get(GDK_VERSIONDB_URL).send().await
        && resp.status().is_success()
        && let Ok(raw) = resp.text().await
    {
        for entry in parse_gdk_versions_json(&raw, &installed) {
            if seen.insert(entry.version.clone()) {
                out.push(entry);
            }
        }
    }

    #[cfg(target_os = "windows")]
    if let Ok(resp) = client.get(VERSIONDB_URL).send().await
        && resp.status().is_success()
        && let Ok(raw) = resp.text().await
        && let Ok(rows) = serde_json::from_str::<Vec<(String, String, i64)>>(&raw)
    {
        for (ver, uid, flag) in rows.into_iter().rev() {
            if flag == 0 && seen.insert(ver.clone()) {
                out.push(BedrockVersionEntry {
                    installed: installed.iter().any(|i| i == &ver),
                    version: ver,
                    update_id: uid,
                    channel: "Release".to_string(),
                });
            }
        }
    }

    for ver in installed {
        if seen.insert(ver.clone()) {
            out.push(BedrockVersionEntry {
                version: ver,
                update_id: String::new(),
                channel: "Installed".to_string(),
                installed: true,
            });
        }
    }
    Ok(out)
}

#[cfg(not(target_os = "windows"))]
async fn run_xodus_streaming(
    xodus_bin: &Path,
    xodus_home: &Path,
    url: &str,
    extract_dir: &Path,
) -> Result<(), String> {
    let tmp_msixvc = extract_dir.join(".xodus-streaming-tmp.msixvc");
    if tmp_msixvc.exists() {
        let _ = std::fs::remove_file(&tmp_msixvc);
    }
    let status = tokio::process::Command::new(xodus_bin)
        .env("HOME", xodus_home)
        .arg("streaming")
        .arg(url)
        .arg(extract_dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .status()
        .await
        .map_err(|e| format!("Failed to invoke xodus-cli streaming: {e}"))?;
    if !status.success() {
        let _ = std::fs::remove_file(&tmp_msixvc);
        return Err(format!("xodus-cli streaming failed with status {status}"));
    }
    if find_extracted_exe_in_dir(extract_dir).is_none() {
        return Err("xodus-cli streaming completed without Minecraft.Windows.exe".to_string());
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
async fn run_xodus_extract(
    xodus_bin: &Path,
    xodus_home: &Path,
    bundle_path: &Path,
    extract_dir: &Path,
) -> Result<(), String> {
    let status = tokio::process::Command::new(xodus_bin)
        .env("HOME", xodus_home)
        .arg("extract")
        .arg(bundle_path)
        .arg(extract_dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true)
        .status()
        .await
        .map_err(|e| format!("Failed to invoke xodus-cli extract: {e}"))?;
    if !status.success() {
        return Err(format!("xodus-cli extract failed with status {status}"));
    }
    if find_extracted_exe_in_dir(extract_dir).is_none() {
        return Err("xodus-cli extract completed without Minecraft.Windows.exe".to_string());
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
async fn remote_content_length(client: &reqwest::Client, urls: &[String]) -> Option<u64> {
    for url in urls {
        if let Ok(resp) = client
            .head(url)
            .timeout(std::time::Duration::from_secs(15))
            .send()
            .await
            && resp.status().is_success()
            && let Some(len) = resp.content_length()
            && len > 0
        {
            return Some(len);
        }
    }
    None
}

pub async fn download_bedrock_version(version: &str, update_id: Option<&str>) -> Result<(), String> {
    set_status(
        true,
        "resolving",
        10,
        &format!("Resolving Bedrock {version}..."),
        Some(version),
        None,
    );
    #[cfg(not(target_os = "windows"))]
    let _ = ensure_macos_wine_runtime(version).await?;

    if let Some(_existing_exe) = find_extracted_exe(version) {
        #[cfg(not(target_os = "windows"))]
        ensure_pe_stack_reserve_16mb(&_existing_exe);
        set_status(
            false,
            "ready",
            100,
            &format!("Bedrock {version} ready with Gala Client."),
            Some(version),
            None,
        );
        return Ok(());
    }

    let client = reqwest::Client::builder()
        .user_agent("GalaClient/One (https://galaclient.com)")
        .connect_timeout(std::time::Duration::from_secs(30))
        .read_timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())?;

    let mut urls: Vec<String> = Vec::new();
    if let Some(u) = update_id.filter(|u| u.starts_with("http")) {
        urls.push(u.to_string());
    }
    if let Ok(resp) = client
        .get(GDK_VERSIONDB_URL)
        .timeout(std::time::Duration::from_secs(15))
        .send()
        .await
        && resp.status().is_success()
        && let Ok(raw) = resp.text().await
    {
        for u in resolve_gdk_from_json(&raw, version) {
            if !urls.iter().any(|existing| existing == &u) {
                urls.push(u);
            }
        }
    }

    let is_msixvc = if !urls.is_empty() {
        urls[0].to_ascii_lowercase().contains(".msixvc")
    } else {
        #[cfg(not(target_os = "windows"))]
        {
            let msg = format!(
                "Bedrock {version} is a legacy UWP build (pre-1.21.120) that only runs natively on Windows. Under macOS/Linux Wine, please select any GDK version (1.21.120.4 or newer, such as 1.26.65.1)."
            );
            set_status(false, "error", 0, &msg, Some(version), Some(msg.clone()));
            return Err(msg);
        }
        #[cfg(target_os = "windows")]
        {
            let raw = client
                .get(VERSIONDB_URL)
                .timeout(std::time::Duration::from_secs(15))
                .send()
                .await
                .map_err(|e| e.to_string())?
                .text()
                .await
                .map_err(|e| e.to_string())?;
            let rows: Vec<(String, String, i64)> =
                serde_json::from_str(&raw).map_err(|e| e.to_string())?;
            let uid = rows
                .into_iter()
                .find(|(v, _, _)| v == version)
                .map(|(_, id, _)| id)
                .ok_or_else(|| format!("Bedrock {version} not found in version database."))?;
            urls.push(resolve_fe3_download_url(&client, &uid).await?);
            false
        }
    };

    #[cfg(not(target_os = "windows"))]
    if !is_msixvc {
        let msg = format!(
            "Bedrock {version} is a UWP .Appx build and requires Windows. Under macOS/Linux Wine, please select a GDK version (1.21.120.4+)."
        );
        set_status(false, "error", 0, &msg, Some(version), Some(msg.clone()));
        return Err(msg);
    }

    let ver_dir = versions_root()?.join(version);
    std::fs::create_dir_all(&ver_dir).map_err(|e| e.to_string())?;
    let bundle_path = if is_msixvc {
        ver_dir.join(format!("Minecraft-{version}-x64.msixvc"))
    } else {
        ver_dir.join(format!("Minecraft-{version}-x64.appxbundle"))
    };

    #[cfg(not(target_os = "windows"))]
    {
        let (xodus_bin, xodus_home) = ensure_xodus_cli().await?;
        let extract_dir = ver_dir.join("extracted");
        std::fs::create_dir_all(&extract_dir).map_err(|e| e.to_string())?;

        // Check whether a full, non-truncated local .msixvc is already cached before streaming.
        let mut extracted_ready = false;
        if bundle_path.is_file() {
            let local_len = std::fs::metadata(&bundle_path).map(|m| m.len()).unwrap_or(0);
            let expected_len = remote_content_length(&client, &urls).await;
            if expected_len.is_some_and(|exp| local_len == exp) {
                set_status(
                    true,
                    "extracting",
                    80,
                    &format!("Unpacking cached Bedrock {version} for Gala Wine Engine..."),
                    Some(version),
                    None,
                );
                if run_xodus_extract(&xodus_bin, &xodus_home, &bundle_path, &extract_dir)
                    .await
                    .is_ok()
                {
                    extracted_ready = true;
                }
            } else if local_len > 0 {
                // Move truncated partial .msixvc to .part so HTTP Range fallback can resume if needed.
                let part_path = ver_dir.join(format!("Minecraft-{version}-x64.msixvc.part"));
                if !part_path.exists() {
                    let _ = std::fs::rename(&bundle_path, &part_path);
                } else {
                    let _ = std::fs::remove_file(&bundle_path);
                }
            }
        }

        if !extracted_ready {
            if find_extracted_exe_in_dir(&extract_dir).is_none() {
                let stale_tmp = extract_dir.join(".xodus-streaming-tmp.msixvc");
                let _ = std::fs::remove_file(&stale_tmp);
            }
            set_status(
                true,
                "downloading",
                25,
                &format!("Streaming Bedrock {version} for Gala Wine Engine (~400 MB)..."),
                Some(version),
                None,
            );
            let mut last_err = String::new();
            for url in &urls {
                match run_xodus_streaming(&xodus_bin, &xodus_home, url, &extract_dir).await {
                    Ok(()) => {
                        extracted_ready = true;
                        let part_path = ver_dir.join(format!("Minecraft-{version}-x64.msixvc.part"));
                        let _ = std::fs::remove_file(&part_path);
                        break;
                    }
                    Err(e) => {
                        last_err = e;
                    }
                }
            }

            if !extracted_ready {
                let mut downloaded_full = false;
                for url in &urls {
                    match download_file_resumable(&client, url, &bundle_path, |got, total| {
                        if total > 0 {
                            let pct = 15 + ((got as f64 / total as f64) * 65.0) as u8;
                            set_status(
                                true,
                                "downloading",
                                pct.min(80),
                                &format!(
                                    "Downloading Bedrock {version}: {:.1} / {:.1} MB ({pct}%)",
                                    got as f64 / 1_048_576.0,
                                    total as f64 / 1_048_576.0
                                ),
                                Some(version),
                                None,
                            );
                        }
                    })
                    .await
                    {
                        Ok(()) => {
                            downloaded_full = true;
                            break;
                        }
                        Err(e) => last_err = e,
                    }
                }
                if !downloaded_full {
                    let msg = format!("Failed to download Bedrock {version}: {last_err}");
                    set_status(false, "error", 0, &msg, Some(version), Some(msg.clone()));
                    return Err(msg);
                }

                set_status(
                    true,
                    "extracting",
                    85,
                    &format!("Unpacking Bedrock {version} for Gala Wine Engine..."),
                    Some(version),
                    None,
                );
                if let Err(e) =
                    run_xodus_extract(&xodus_bin, &xodus_home, &bundle_path, &extract_dir).await
                {
                    let msg = format!("Failed to unpack Bedrock {version}: {e}");
                    set_status(false, "error", 0, &msg, Some(version), Some(msg.clone()));
                    return Err(msg);
                }
            }
        }

        let target_exe = find_extracted_exe(version).ok_or_else(|| {
            let msg = format!(
                "Minecraft.Windows.exe missing after preparing Bedrock {version}."
            );
            set_status(false, "error", 0, &msg, Some(version), Some(msg.clone()));
            msg
        })?;
        ensure_pe_stack_reserve_16mb(&target_exe);
    }

    #[cfg(target_os = "windows")]
    {
        if !bundle_path.is_file() {
            let mut last_err = String::new();
            let mut ok = false;
            for url in &urls {
                match download_file_resumable(&client, url, &bundle_path, |got, total| {
                    if total > 0 {
                        let pct = 10 + ((got as f64 / total as f64) * 70.0) as u8;
                        set_status(
                            true,
                            "downloading",
                            pct.min(80),
                            &format!(
                                "Downloading Bedrock {version}: {:.1} / {:.1} MB ({pct}%)",
                                got as f64 / 1_048_576.0,
                                total as f64 / 1_048_576.0
                            ),
                            Some(version),
                            None,
                        );
                    }
                })
                .await
                {
                    Ok(()) => {
                        ok = true;
                        break;
                    }
                    Err(e) => last_err = e,
                }
            }
            if !ok {
                let msg = format!("Failed to download Bedrock {version}: {last_err}");
                set_status(false, "error", 0, &msg, Some(version), Some(msg.clone()));
                return Err(msg);
            }
        }
    }

    set_status(
        false,
        "ready",
        100,
        &format!("Bedrock {version} ready with Gala Client."),
        Some(version),
        None,
    );
    Ok(())
}

/// Always launches Minecraft Bedrock Edition **exclusively with Gala Client injection** (no vanilla-only mode).
pub async fn launch_bedrock_gala_client(version: &str) -> Result<String, String> {
    let root = bedrock_root()?;
    let instance_cfg = load_instances().into_iter().find(|i| i.version == version);
    if let Some(ref cfg) = instance_cfg
        && (cfg.fullscreen.is_some() || cfg.fps_cap.is_some())
    {
        let mut opts = read_bedrock_game_options();
        if let Some(fs) = cfg.fullscreen {
            opts.fullscreen = fs;
        }
        if let Some(cap) = cfg.fps_cap {
            opts.max_framerate = cap;
        }
        let _ = write_bedrock_game_options(&opts);
    }

    set_status(
        true,
        "preparing",
        15,
        &format!("Preparing Gala Bedrock Client ({version})..."),
        Some(version),
        None,
    );

    let client_dll = root.join("tools").join("Gala.Bedrock.Client.dll");
    let injector = root.join("tools").join("injector.exe");
    if instance_cfg.as_ref().is_none_or(|c| c.auto_update_tools)
        || !client_dll.is_file()
        || !injector.is_file()
    {
        ensure_remote_bedrock_tools(&root).await;
    } else {
        ensure_bundled_bedrock_tools(&root);
    }
    if !client_dll.is_file() || !injector.is_file() {
        let err = "Gala Bedrock Client tools could not be prepared (missing Gala.Bedrock.Client.dll or injector.exe).".to_string();
        set_status(false, "error", 0, &err, Some(version), Some(err.clone()));
        return Err(err);
    }
    patch_gala_bedrock_client_dll(&client_dll);

    #[cfg(target_os = "windows")]
    {
        apply_windows_gala_bedrock_theme_and_logos();
        let mut cmd = if let Some(exe) = find_extracted_exe(version) {
            let mut c = Command::new(&exe);
            if let Some(parent) = exe.parent() {
                c.current_dir(parent);
            }
            if let Some(ref args_str) = instance_cfg.as_ref().and_then(|i| i.launch_args.clone()) {
                for arg in args_str.split_whitespace() {
                    c.arg(arg);
                }
            }
            if let Some(ref env_str) = instance_cfg.as_ref().and_then(|i| i.launch_env.clone()) {
                for (k, v) in parse_env_pairs(env_str) {
                    c.env(k, v);
                }
            }
            c
        } else {
            let mut c = Command::new("explorer.exe");
            c.arg("shell:AppsFolder\\Microsoft.MinecraftUWP_8wekyb3d8bbwe!App");
            c
        };

        let child = match cmd.spawn() {
            Ok(c) => c,
            Err(_) => Command::new("cmd.exe")
                .args(["/c", "start", "", "minecraft:"])
                .spawn()
                .map_err(|e| format!("Failed to launch Windows Bedrock: {e}"))?,
        };
        *BEDROCK_CHILD.lock().unwrap() = Some(child);

        set_status(
            true,
            "starting",
            45,
            &format!("Waiting for Windows Bedrock {version} to start..."),
            Some(version),
            None,
        );

        let mut started = false;
        for _ in 0..60 {
            if is_bedrock_running() {
                started = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        }
        if !started {
            let err = format!(
                "Minecraft Bedrock ({version}) did not start on Windows. Make sure Minecraft for Windows is installed via Xbox App or Microsoft Store."
            );
            set_status(false, "error", 0, &err, Some(version), Some(err.clone()));
            return Err(err);
        }

        set_status(
            true,
            "injecting",
            85,
            &format!("Injecting Gala Client into Windows Bedrock {version}..."),
            Some(version),
            None,
        );
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;

        let overlay_dll = root.join("tools").join("Gala.Bedrock.Overlay.dll");
        let payload_opt = build_gala_bedrock_launcher_payload();
        let logs_dir = root.join("logs");
        let _ = std::fs::create_dir_all(&logs_dir);
        let injector_log_path = logs_dir.join("injector.log");

        let mut client_injected = false;
        let mut last_inject_detail = String::new();
        for attempt in 1..=5 {
            if !is_bedrock_running() {
                last_inject_detail = "Minecraft.Windows.exe exited before Gala Client finished injecting.".to_string();
                break;
            }
            let mut cmd1 = tokio::process::Command::new(&injector);
            cmd1.arg("Minecraft.Windows.exe").arg(&client_dll);
            if let Some(ref payload) = payload_opt {
                cmd1.env("FLARIAL_LAUNCHER_PAYLOAD", payload);
            }
            match tokio::time::timeout(std::time::Duration::from_secs(12), cmd1.output()).await {
                Ok(Ok(out)) => {
                    let stdout = String::from_utf8_lossy(&out.stdout);
                    let stderr = String::from_utf8_lossy(&out.stderr);
                    last_inject_detail = format!("attempt {attempt}: exit {} {} {}", out.status, stdout.trim(), stderr.trim());
                    let _ = std::fs::write(
                        &injector_log_path,
                        format!("attempt={attempt} status={}\nstdout:\n{stdout}\nstderr:\n{stderr}\n", out.status),
                    );
                    if out.status.success() {
                        client_injected = true;
                        break;
                    }
                }
                Ok(Err(e)) => {
                    last_inject_detail = format!("attempt {attempt} spawn error: {e}");
                    let _ = std::fs::write(&injector_log_path, format!("attempt={attempt} spawn_err={e}\n"));
                }
                Err(_) => {
                    last_inject_detail = format!("attempt {attempt} timed out");
                    let _ = std::fs::write(&injector_log_path, format!("attempt={attempt} timeout\n"));
                }
            }
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        }

        if !client_injected || !is_bedrock_running() {
            // Strictly enforce Gala Client-only Bedrock launch on Windows: never allow uninjected vanilla play.
            let _ = stop_bedrock();
            let err = format!(
                "Gala Bedrock Client failed to inject into Minecraft Windows ({last_inject_detail}). Vanilla Bedrock launch was blocked — add GalaClient tools to Windows Defender exclusions and try again."
            );
            set_status(false, "error", 0, &err, Some(version), Some(err.clone()));
            return Err(err);
        }

        if overlay_dll.is_file() && is_bedrock_running() {
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            let mut cmd2 = tokio::process::Command::new(&injector);
            cmd2.arg("Minecraft.Windows.exe").arg(&overlay_dll);
            let overlay_payload = build_gala_bedrock_overlay_payload(payload_opt.as_deref());
            cmd2.env("FLARIAL_LAUNCHER_PAYLOAD", &overlay_payload);
            let _ = tokio::time::timeout(std::time::Duration::from_secs(10), cmd2.output()).await;
        }

        let ver_owned = version.to_string();
        let playing_label = format!("Bedrock {ver_owned} (Gala Client)");
        let _ = std::fs::write(root.join("active.txt"), version);
        touch_instance_played(version);
        set_status(
            false,
            "running",
            100,
            &format!("Running Gala Bedrock {version}"),
            Some(version),
            None,
        );
        tokio::spawn(async move {
            report_gala_bedrock_event("launch", &ver_owned, Some(&playing_label)).await;
            let mut hb_ticks: u32 = 0;
            while is_bedrock_running() {
                tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
                hb_ticks += 1;
                if hb_ticks >= 50 {
                    hb_ticks = 0;
                    report_gala_bedrock_event("heartbeat", &ver_owned, Some(&playing_label)).await;
                }
            }
            report_gala_bedrock_event("exit", &ver_owned, None).await;
            set_status(false, "idle", 0, "Bedrock Client closed.", None, None);
        });
        return Ok(format!("Launched Gala Bedrock Client ({version})."));
    }

    #[cfg(not(target_os = "windows"))]
    {
        let wine = ensure_macos_wine_runtime(version).await?;
        let mut exe_opt = find_extracted_exe(version);
        if exe_opt.is_none() {
            download_bedrock_version(version, None).await?;
            exe_opt = find_extracted_exe(version);
        }
        let exe_path = exe_opt.ok_or_else(|| {
            let err = format!("Minecraft.Windows.exe for Bedrock {version} could not be prepared.");
            set_status(false, "error", 0, &err, Some(version), Some(err.clone()));
            err
        })?;

        let prefix = PathBuf::from(&wine.prefix_path);
        ensure_wine_system32_shims(&prefix, &wine.binary_path);
        ensure_wine_winrt_registry(&prefix, &wine.binary_path, false)?;
        apply_gala_bedrock_client_theme_and_logo(&prefix);
        ensure_pe_stack_reserve_16mb(&exe_path);

        let dxmt_fps_cap = instance_cfg
            .as_ref()
            .and_then(|c| c.fps_cap)
            .unwrap_or(120);
        let dxmt_config = format!("d3d11.preferredMaxFrameRate={dxmt_fps_cap};d3d11.ignoreMapFlagNoWait=1");

        let logs_dir = root.join("logs");
        let _ = std::fs::create_dir_all(&logs_dir);
        let log_file_path = logs_dir.join("bedrock.log");

        let stub_source = root.join("tools").join("d3d12.dll");
        let tools_dir = root.join("tools");
        let game_dir = exe_path.parent().unwrap_or(&root);
        if stub_source.is_file() {
            let target_stub = game_dir.join("d3d12.dll");
            if !target_stub.is_file() {
                let _ = std::fs::copy(&stub_source, &target_stub);
            }
        }

        let has_xodus_msixvc = game_dir.join(".xodus-streaming.msixvc").is_file()
            || game_dir
                .read_dir()
                .map(|mut r| {
                    r.any(|e| {
                        e.map(|e| e.path().extension().and_then(|x| x.to_str()) == Some("msixvc"))
                            .unwrap_or(false)
                    })
                })
                .unwrap_or(false);

        let msa_token_path = oneclient_common::paths::data_dir()
            .ok()
            .map(|d| d.join("bedrock/msa_token.json"))
            .filter(|p| p.is_file());

        let mut cmd = if has_xodus_msixvc && let Ok((xodus_bin, xodus_home)) = ensure_xodus_cli().await {
            let wrapper_path = tools_dir.join("launch-wrapper.sh");
            let real_home = std::env::var("HOME").unwrap_or_default();
            let mut c = Command::new(xodus_bin);
            c.arg("run")
                .arg(".")
                .arg(&wrapper_path)
                .env("HOME", &xodus_home)
                .env("GALA_REAL_HOME", &real_home)
                .env("GALA_BEDROCK_ROOT", &root)
                .env(
                    "GALA_CHANNEL",
                    if oneclient_common::paths::is_dev_channel() {
                        "bedrock-dev"
                    } else {
                        "bedrock"
                    },
                )
                .env("FLARIAL_REAL_HOME", &real_home)
                .env("GALA_WINE", &wine.binary_path)
                .env("FLARIAL_WINE", &wine.binary_path)
                .env("GALA_WINEPREFIX", &prefix)
                .env("FLARIAL_WINEPREFIX", &prefix)
                .env("GALA_D3D12_STUB", stub_source.to_string_lossy().to_string())
                .env("FLARIAL_D3D12_STUB", stub_source.to_string_lossy().to_string())
                .env("GALA_EXE_NAME", "Minecraft.Windows.exe")
                .env("FLARIAL_EXE_NAME", "Minecraft.Windows.exe")
                .env("GALA_STAGE_FALLBACK", "/tmp")
                .env("FLARIAL_STAGE_FALLBACK", "/tmp")
                .env("GALA_LAUNCH_LOG", log_file_path.to_string_lossy().to_string())
                .env("FLARIAL_LAUNCH_LOG", log_file_path.to_string_lossy().to_string())
                .env("DXMT_CONFIG", &dxmt_config);
            if let Some(ref tok) = msa_token_path {
                c.env("GALA_MSA_TOKEN_FILE", tok);
            }
            c
        } else {
            for dll in [
                "mcwinrt.dll",
                "xgameruntime.dll",
                "GameInputRedist.dll",
                "gala_vault.dll",
                "flarial_vault.dll",
            ] {
                let src = tools_dir.join(dll);
                let dst = game_dir.join(dll);
                if src.is_file() && !dst.is_file() {
                    let _ = std::fs::copy(&src, &dst);
                }
            }
            let dxmt_dir = tools_dir.join("dxmt");
            if dxmt_dir.is_dir() {
                for dll in ["d3d11.dll", "dxgi.dll", "winemetal.dll", "d3d10core.dll"] {
                    let src = dxmt_dir.join(dll);
                    let dst = game_dir.join(dll);
                    if src.is_file() && !dst.is_file() {
                        let _ = std::fs::copy(&src, &dst);
                    }
                }
            }
            let mut c = Command::new(&wine.binary_path);
            c.arg(&exe_path);
            if let Some(ref args_str) = instance_cfg.as_ref().and_then(|i| i.launch_args.clone()) {
                for arg in args_str.split_whitespace() {
                    c.arg(arg);
                }
            }
            c
        };

        let graphics_cache = root.join("graphics-cache");
        let _ = std::fs::create_dir_all(&graphics_cache);

        cmd.current_dir(game_dir)
            .env("WINEPREFIX", &prefix)
            .env("WINEARCH", "win64")
            .env("WINEDEBUG", "-all")
            .env("WINEDLLOVERRIDES", "d3d10core=n,b;d3d11=n,b;d3d12=n;dxgi=n,b;winemetal=b;mcwinrt=n,b;gala_vault=n;xgameruntime=n;GameInputRedist=n;nvapi64=n;nvngx=n;winemenubuilder.exe=d")
            .env("WINE_ENABLE_POSIX_SIGNALS", "1")
            .env("WINEMSYNC", "1")
            .env("WINEESYNC", "1")
            .env("WINEFSYNC", "0")
            .env("MTL_DEBUG_LAYER", "0")
            .env("DXMT_ENABLE_CAPTURE", "0")
            .env("DXMT_CONFIG", &dxmt_config)
            .env("DXMT_SHADER_CACHE_PATH", &graphics_cache)
            .env("MVK_CONFIG_USE_METAL_ARGUMENT_BUFFERS", "1")
            .env("XGR_MODS", "0")
            .env("FLARIAL_WINE_NO_GAMEPAD", "1")
            .env("MICROSOFT_WINDOWSAPPRUNTIME_BOOTSTRAP_INITIALIZE_SHOWUI", "0")
            .env("MICROSOFT_WINDOWSAPPRUNTIME_BOOTSTRAP_INITIALIZE_FAILFAST", "0")
            .env("MICROSOFT_WINDOWSAPPRUNTIME_DEPLOYMENT_INITIALIZE_ONERRORSHOWUI", "0");

        if let Some(ref env_str) = instance_cfg.as_ref().and_then(|i| i.launch_env.clone()) {
            for (k, v) in parse_env_pairs(env_str) {
                cmd.env(k, v);
            }
        }

        if let Some(bin_dir) = PathBuf::from(&wine.binary_path).parent() {
            let old_path = std::env::var("PATH").unwrap_or_default();
            cmd.env("PATH", format!("{}:{}", bin_dir.to_string_lossy(), old_path));
        }

        if let Ok(out_f) = std::fs::File::create(&log_file_path)
            && let Ok(err_f) = out_f.try_clone()
        {
            cmd.stdout(out_f).stderr(err_f);
        }

        let child = cmd
            .spawn()
            .map_err(|e| format!("Failed to launch Bedrock through Wine: {e}"))?;
        *BEDROCK_CHILD.lock().unwrap() = Some(child);

        set_status(
            true,
            "starting",
            35,
            &format!("Starting Minecraft Bedrock {version}..."),
            Some(version),
            None,
        );

        let wine_bin = wine.binary_path.clone();
        let prefix_clone = prefix.clone();
        let overlay_dll = root.join("tools").join("Gala.Bedrock.Overlay.dll");
        let ver_owned = version.to_string();
        let playing_label = format!("Bedrock {ver_owned} (Gala Client)");
        let injector_log_path = root.join("logs").join("injector.log");
        let mut started = false;
        for _ in 0..50 {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            if is_bedrock_running() {
                started = true;
                break;
            }
            if let Ok(mut guard) = BEDROCK_CHILD.lock()
                && let Some(ref mut child) = *guard
                && let Ok(Some(exit_status)) = child.try_wait()
            {
                *guard = None;
                let ver_report = ver_owned.clone();
                let tail = std::fs::read_to_string(&log_file_path)
                    .ok()
                    .map(|s| s.lines().rev().take(120).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n"))
                    .unwrap_or_else(|| format!("Bedrock exited early ({exit_status})"));
                let code = exit_status.code().unwrap_or(1);
                tokio::spawn(async move {
                    oneclient_polyplus::gala_account::report_crash(
                        "",
                        "",
                        &format!("Bedrock {ver_report}"),
                        code,
                        &tail,
                    )
                    .await;
                });
                let msg = format!("Bedrock exited early ({exit_status}). Check logs.");
                set_status(
                    false,
                    "error",
                    0,
                    &msg,
                    Some(&ver_owned),
                    Some(format!("Bedrock exited early ({exit_status}). Check instance Logs for details.")),
                );
                return Err(msg);
            }
        }

        if !started {
            let msg = "Timed out waiting for Minecraft Bedrock to start.".to_string();
            set_status(
                false,
                "error",
                0,
                &msg,
                Some(&ver_owned),
                Some("Timed out waiting for Minecraft.Windows.exe to start.".to_string()),
            );
            return Err(msg);
        }

        set_status(
            true,
            "initializing",
            55,
            &format!("Waiting for Bedrock {version} renderer..."),
            Some(version),
            None,
        );

        for i in 0..40 {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            if let Some(crash) = detect_wine_crash_in_log(&log_file_path)
                && (is_winedbg_running() || !is_bedrock_running())
            {
                let _ = Command::new("pkill").args(["-f", "winedbg"]).output();
                let _ = stop_bedrock();
                let ver_report = ver_owned.clone();
                let tail = std::fs::read_to_string(&log_file_path)
                    .ok()
                    .map(|s| s.lines().rev().take(120).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n"))
                    .unwrap_or_else(|| crash.clone());
                tokio::spawn(async move {
                    oneclient_polyplus::gala_account::report_crash(
                        "",
                        "",
                        &format!("Bedrock {ver_report}"),
                        1,
                        &tail,
                    )
                    .await;
                });
                let msg = format!("Bedrock {ver_owned} crashed in Wine ({crash}). Try Repair Wine Prefix in Settings.");
                set_status(false, "error", 0, &msg, Some(&ver_owned), Some(msg.clone()));
                return Err(msg);
            }
            if !is_bedrock_running() {
                break;
            }
            if let Ok(txt) = std::fs::read_to_string(&log_file_path)
                && (txt.contains("CreateSwapChain")
                    || txt.contains("Creating swapchain")
                    || txt.contains("Maximum supported feature level"))
            {
                set_status(
                    true,
                    "initializing",
                    75,
                    &format!("Preparing Gala Client injection ({version})..."),
                    Some(version),
                    None,
                );
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                break;
            }
            if i == 15 {
                set_status(
                    true,
                    "initializing",
                    70,
                    &format!("Waiting for Bedrock {version} window..."),
                    Some(version),
                    None,
                );
            }
        }

        if let Some(crash) = detect_wine_crash_in_log(&log_file_path) {
            let _ = Command::new("pkill").args(["-f", "winedbg"]).output();
            let _ = stop_bedrock();
            let msg = format!("Bedrock {ver_owned} crashed before injection ({crash}). Check Logs.");
            set_status(false, "error", 0, &msg, Some(&ver_owned), Some(msg.clone()));
            return Err(msg);
        }

        set_status(
            true,
            "injecting",
            90,
            &format!("Injecting Gala Client into Bedrock {version}..."),
            Some(version),
            None,
        );

        if is_bedrock_running() {
            let win_dll = format!("Z:{}", client_dll.to_string_lossy().replace('/', "\\"));
            let payload_opt = build_gala_bedrock_launcher_payload();
            let mut client_injected = false;
            for attempt in 1..=3 {
                if !is_bedrock_running() {
                    break;
                }
                let mut inj = tokio::process::Command::new(&wine_bin);
                inj.arg(&injector)
                    .arg("Minecraft.Windows.exe")
                    .arg(&win_dll)
                    .env("WINEPREFIX", &prefix_clone)
                    .env("WINEESYNC", "1")
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .kill_on_drop(true);
                if let Some(ref payload) = payload_opt {
                    inj.env("FLARIAL_LAUNCHER_PAYLOAD", payload);
                }
                match tokio::time::timeout(std::time::Duration::from_secs(12), inj.output()).await {
                    Ok(Ok(out)) => {
                        let stdout = String::from_utf8_lossy(&out.stdout);
                        let stderr = String::from_utf8_lossy(&out.stderr);
                        let _ = std::fs::write(
                            &injector_log_path,
                            format!(
                                "attempt={attempt} status={}\nstdout:\n{stdout}\nstderr:\n{stderr}\n",
                                out.status
                            ),
                        );
                        if out.status.success() {
                            client_injected = true;
                            break;
                        }
                    }
                    Ok(Err(e)) => {
                        let _ = std::fs::write(&injector_log_path, format!("attempt={attempt} spawn_err={e}\n"));
                    }
                    Err(_) => {
                        let _ = std::fs::write(&injector_log_path, format!("attempt={attempt} timeout\n"));
                    }
                }
                tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
            }
            if !client_injected {
                tracing::warn!("Gala.Bedrock.Client.dll injection did not report success; see {}", injector_log_path.display());
            }

            if overlay_dll.is_file() && is_bedrock_running() {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                let win_overlay = format!("Z:{}", overlay_dll.to_string_lossy().replace('/', "\\"));
                let mut inj2 = tokio::process::Command::new(&wine_bin);
                inj2.arg(&injector)
                    .arg("Minecraft.Windows.exe")
                    .arg(&win_overlay)
                    .env("WINEPREFIX", &prefix_clone)
                    .env("WINEESYNC", "1")
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .kill_on_drop(true);
                let overlay_payload = build_gala_bedrock_overlay_payload(payload_opt.as_deref());
                inj2.env("FLARIAL_LAUNCHER_PAYLOAD", &overlay_payload);
                let _ = tokio::time::timeout(std::time::Duration::from_secs(10), inj2.status()).await;
            }
        }

        if !is_bedrock_running() {
            let crash_note = detect_wine_crash_in_log(&log_file_path)
                .unwrap_or_else(|| "Minecraft.Windows.exe closed unexpectedly during startup.".to_string());
            let _ = Command::new("pkill").args(["-f", "winedbg"]).output();
            let msg = format!("Bedrock {ver_owned} closed before Gala Client could attach ({crash_note}).");
            set_status(false, "error", 0, &msg, Some(&ver_owned), Some(msg.clone()));
            return Err(msg);
        }

        tokio::spawn(async move {

            if is_bedrock_running() {
                set_status(
                    false,
                    "running",
                    100,
                    &format!("Gala Bedrock {ver_owned} is running."),
                    Some(&ver_owned),
                    None,
                );
                report_gala_bedrock_event("launch", &ver_owned, Some(&playing_label)).await;

                let mut hb_ticks: u32 = 0;
                while is_bedrock_running() {
                    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
                    hb_ticks += 1;
                    if hb_ticks >= 50 {
                        hb_ticks = 0;
                        report_gala_bedrock_event("heartbeat", &ver_owned, Some(&playing_label))
                            .await;
                    }
                }
                report_gala_bedrock_event("exit", &ver_owned, None).await;
            }

            if let Ok(mut guard) = BEDROCK_CHILD.lock()
                && let Some(ref mut child) = *guard
                && let Ok(Some(_)) = child.try_wait()
            {
                *guard = None;
            }
            set_status(false, "idle", 0, "Bedrock Client closed.", None, None);
        });

        let _ = std::fs::write(root.join("active.txt"), version);
        touch_instance_played(version);
        Ok(format!("Launched Gala Bedrock Client ({version})."))
    }
}

/// Wrapper kept for compatibility with existing callers
pub fn launch_bedrock_edition() -> Result<String, String> {
    let active = load_instances()
        .into_iter()
        .find(|i| i.installed)
        .map(|i| i.version)
        .unwrap_or_else(|| "1.26.65.1".to_string());
    tokio::spawn(async move {
        let _ = launch_bedrock_gala_client(&active).await;
    });
    Ok("Launching Gala Bedrock Client...".to_string())
}

fn parse_env_pairs(raw: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.contains('=') {
            // Handle either single `KEY=VALUE with spaces` per line or `A=1 B=2`
            if trimmed.matches('=').count() == 1 {
                if let Some((k, v)) = trimmed.split_once('=') {
                    let k = k.trim();
                    if !k.is_empty() {
                        pairs.push((k.to_string(), v.trim().trim_matches('"').to_string()));
                    }
                }
            } else {
                for tok in trimmed.split_whitespace() {
                    if let Some((k, v)) = tok.split_once('=') {
                        let k = k.trim();
                        if !k.is_empty() {
                            pairs.push((k.to_string(), v.trim().trim_matches('"').to_string()));
                        }
                    }
                }
            }
        }
    }
    pairs
}

#[cfg(target_os = "windows")]
fn apply_windows_gala_bedrock_theme_and_logos() {
    if let Some(base) = data_dir() {
        apply_gala_bedrock_client_theme_and_logo_dir(&base.join("Gala/Client"));
        apply_gala_bedrock_client_theme_and_logo_dir(&base.join("Flarial/Client"));
    }
    if let Some(bd) = directories::BaseDirs::new() {
        let roaming = bd.data_dir();
        let local = bd.data_local_dir();
        apply_gala_bedrock_client_theme_and_logo_dir(&roaming.join("Gala/Client"));
        apply_gala_bedrock_client_theme_and_logo_dir(&roaming.join("Flarial/Client"));
        apply_gala_bedrock_client_theme_and_logo_dir(&local.join("Gala/Client"));
        apply_gala_bedrock_client_theme_and_logo_dir(&local.join("Flarial/Client"));
        apply_gala_bedrock_client_theme_and_logo_dir(
            &local.join("Packages/Microsoft.MinecraftUWP_8wekyb3d8bbwe/RoamingState/Flarial/Client"),
        );
        apply_gala_bedrock_client_theme_and_logo_dir(
            &local.join("Packages/Microsoft.MinecraftUWP_8wekyb3d8bbwe/LocalState/Flarial/Client"),
        );
    }
}

fn ensure_default_com_mojang_dir() -> Option<PathBuf> {
    #[cfg(not(target_os = "windows"))]
    {
        let prefix = wine_prefix_dir().ok()?;
        let user = prefix.join("drive_c/users/steamuser/AppData/Roaming/Minecraft Bedrock/Users/Shared/games/com.mojang");
        let _ = std::fs::create_dir_all(user.join("resource_packs"));
        Some(user)
    }
    #[cfg(target_os = "windows")]
    {
        let base = directories::BaseDirs::new()
            .map(|b| b.data_dir().to_path_buf())
            .or_else(data_dir)?;
        let user = base.join("Minecraft Bedrock/Users/Shared/games/com.mojang");
        let _ = std::fs::create_dir_all(user.join("resource_packs"));
        Some(user)
    }
}

pub fn com_mojang_dir() -> Option<PathBuf> {
    #[cfg(not(target_os = "windows"))]
    if let Ok(prefix) = wine_prefix_dir()
        && let Ok(rd) = std::fs::read_dir(prefix.join("drive_c/users"))
    {
        for u in rd.flatten() {
            for rel in [
                "AppData/Roaming/Minecraft Bedrock/Users/Shared/games/com.mojang",
                "AppData/Local/Packages/Microsoft.MinecraftUWP_8wekyb3d8bbwe/LocalState/games/com.mojang",
            ] {
                let p = u.path().join(rel);
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(bd) = directories::BaseDirs::new() {
            let roaming_shared = bd
                .data_dir()
                .join("Minecraft Bedrock/Users/Shared/games/com.mojang");
            if roaming_shared.exists() {
                return Some(roaming_shared);
            }
            if let Ok(profiles) = std::fs::read_dir(bd.data_dir().join("Minecraft Bedrock/Users")) {
                for entry in profiles.flatten() {
                    let p = entry.path().join("games/com.mojang");
                    if p.exists() {
                        return Some(p);
                    }
                }
            }
            let uwp = bd
                .data_local_dir()
                .join("Packages/Microsoft.MinecraftUWP_8wekyb3d8bbwe/LocalState/games/com.mojang");
            if uwp.exists() {
                return Some(uwp);
            }
        }
        if let Some(base) = data_dir() {
            let p = base.join("Packages/Microsoft.MinecraftUWP_8wekyb3d8bbwe/LocalState/games/com.mojang");
            if p.exists() {
                return Some(p);
            }
        }
    }
    None
}

fn bedrock_custom_skin_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let mut push_dir = |p: PathBuf| {
        if !dirs.contains(&p) {
            dirs.push(p);
        }
    };

    if let Some(com) = com_mojang_dir() {
        push_dir(com.join("minecraftpe"));
    }

    #[cfg(not(target_os = "windows"))]
    if let Ok(prefix) = wine_prefix_dir()
        && let Ok(rd) = std::fs::read_dir(prefix.join("drive_c/users"))
    {
        for u in rd.flatten() {
            let users_root = u.path().join("AppData/Roaming/Minecraft Bedrock/Users");
            if let Ok(profiles) = std::fs::read_dir(&users_root) {
                for entry in profiles.flatten() {
                    let pe = entry.path().join("games/com.mojang/minecraftpe");
                    if pe.exists() {
                        push_dir(pe);
                    }
                }
            }
            push_dir(users_root.join("Shared/games/com.mojang/minecraftpe"));
            push_dir(u.path().join(
                "AppData/Local/Packages/Microsoft.MinecraftUWP_8wekyb3d8bbwe/LocalState/games/com.mojang/minecraftpe",
            ));
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Some(roaming) = data_dir() {
            let users_root = roaming.join("Minecraft Bedrock/Users");
            if let Ok(profiles) = std::fs::read_dir(&users_root) {
                for entry in profiles.flatten() {
                    let pe = entry.path().join("games/com.mojang/minecraftpe");
                    if pe.exists() {
                        push_dir(pe);
                    }
                }
            }
            push_dir(users_root.join("Shared/games/com.mojang/minecraftpe"));
        }
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let uwp = PathBuf::from(local).join(
                "Packages/Microsoft.MinecraftUWP_8wekyb3d8bbwe/LocalState/games/com.mojang/minecraftpe",
            );
            push_dir(uwp);
        }
    }

    dirs
}

/// Returns the active Bedrock `custom.png` skin path and bytes if found on disk.
pub fn bedrock_custom_skin() -> Option<(PathBuf, Vec<u8>)> {
    let mut candidates: Vec<(std::time::SystemTime, PathBuf, Vec<u8>)> = Vec::new();
    for dir in bedrock_custom_skin_dirs() {
        let p = dir.join("custom.png");
        let Ok(bytes) = std::fs::read(&p) else {
            continue;
        };
        if !bytes.starts_with(b"\x89PNG") {
            continue;
        }
        let mtime = std::fs::metadata(&p)
            .and_then(|m| m.modified())
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        candidates.push((mtime, p, bytes));
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    candidates.into_iter().next().map(|(_, p, b)| (p, b))
}

/// Returns a cache-busted `file://` URL pointing to Bedrock's `custom.png`, plus its sha256 hex digest.
pub fn bedrock_custom_skin_url() -> Option<(String, String)> {
    use sha2::{Digest, Sha256};
    let (path, bytes) = bedrock_custom_skin()?;
    let hash: String = Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let mut url = url::Url::from_file_path(&path).ok()?;
    url.set_query(Some(&format!("v={}", &hash[..16])));
    Some((url.to_string(), hash))
}

/// Writes `png_bytes` to Bedrock `minecraftpe/custom.png` so Bedrock Edition launches with the selected skin.
pub fn apply_bedrock_custom_skin(png_bytes: &[u8]) -> Result<PathBuf, String> {
    if !png_bytes.starts_with(b"\x89PNG") {
        return Err("Skin is not a valid PNG image.".to_string());
    }
    let mut targets: Vec<PathBuf> = bedrock_custom_skin_dirs()
        .into_iter()
        .filter(|dir| dir.parent().is_some_and(|p| p.exists()) || dir.exists())
        .map(|dir| dir.join("custom.png"))
        .collect();

    if targets.is_empty() {
        let default_pe = if let Some(com) = com_mojang_dir() {
            com.join("minecraftpe")
        } else {
            #[cfg(target_os = "windows")]
            {
                let base = data_dir()
                    .ok_or_else(|| "Could not locate Bedrock data directory.".to_string())?;
                base.join("Minecraft Bedrock/Users/Shared/games/com.mojang/minecraftpe")
            }
            #[cfg(not(target_os = "windows"))]
            {
                wine_prefix_dir()?
                    .join("drive_c/users/steamuser/AppData/Roaming/Minecraft Bedrock/Users/Shared/games/com.mojang/minecraftpe")
            }
        };
        targets.push(default_pe.join("custom.png"));
    }

    let mut written: Option<PathBuf> = None;
    for path in targets {
        if let Some(parent) = path.parent()
            && std::fs::create_dir_all(parent).is_ok()
            && std::fs::write(&path, png_bytes).is_ok()
            && written.is_none()
        {
            written = Some(path);
        }
    }
    written.ok_or_else(|| "Failed to write Bedrock custom.png skin file.".to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfflineSkinRecord {
    pub url: String,
    pub hash: String,
    pub slim: bool,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn wardrobe_active_skin_path(account: uuid::Uuid, bedrock: bool) -> Option<PathBuf> {
    let dir = oneclient_common::paths::data_dir().ok()?.join("wardrobe_skins");
    let prefix = if bedrock { "bedrock" } else { "java" };
    Some(dir.join(format!("{prefix}_{}.json", account.simple())))
}

fn wardrobe_active_skin_user_path(username: &str, bedrock: bool) -> Option<PathBuf> {
    let clean = username.trim().to_ascii_lowercase();
    if clean.is_empty() {
        return None;
    }
    let dir = oneclient_common::paths::data_dir().ok()?.join("wardrobe_skins");
    let prefix = if bedrock { "bedrock" } else { "java" };
    Some(dir.join(format!("{prefix}_user_{clean}.json")))
}

pub fn load_wardrobe_active_skin(account: uuid::Uuid, bedrock: bool) -> Option<OfflineSkinRecord> {
    let path = wardrobe_active_skin_path(account, bedrock)?;
    let bytes = std::fs::read(&path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn save_wardrobe_active_skin(
    account: uuid::Uuid,
    bedrock: bool,
    url: &str,
    hash: &str,
    slim: bool,
) {
    save_wardrobe_active_skin_inner(account, None, bedrock, url, hash, slim);
}

pub fn save_wardrobe_active_skin_for_account(
    account: uuid::Uuid,
    username: &str,
    bedrock: bool,
    url: &str,
    hash: &str,
    slim: bool,
) {
    save_wardrobe_active_skin_inner(account, Some(username), bedrock, url, hash, slim);
}

fn save_wardrobe_active_skin_inner(
    account: uuid::Uuid,
    username: Option<&str>,
    bedrock: bool,
    url: &str,
    hash: &str,
    slim: bool,
) {
    let rec = OfflineSkinRecord {
        url: url.to_string(),
        hash: hash.to_string(),
        slim,
    };
    let Ok(bytes) = serde_json::to_vec(&rec) else {
        return;
    };
    if let Some(path) = wardrobe_active_skin_path(account, bedrock) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&path, &bytes);
    }
    if let Some(path) = username.and_then(|u| wardrobe_active_skin_user_path(u, bedrock)) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&path, &bytes);
    }
}

fn dir_size(path: &Path) -> u64 {
    let mut sum = 0u64;
    if let Ok(rd) = std::fs::read_dir(path) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                sum += dir_size(&p);
            } else if let Ok(m) = p.metadata() {
                sum += m.len();
            }
        }
    }
    sum
}

pub fn list_bedrock_packs() -> Vec<BedrockPackItem> {
    let mut out = Vec::new();
    let Some(base) = com_mojang_dir() else {
        return out;
    };
    for (folder, default_label) in [
        ("resource_packs", "Resource Pack"),
        ("development_resource_packs", "Dev Resource Pack"),
        ("behavior_packs", "Behavior Pack"),
        ("development_behavior_packs", "Dev Behavior Pack"),
        ("skin_packs", "Skin Pack"),
    ] {
        let dir = base.join(folder);
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    let fname = e.file_name().to_string_lossy().to_string();
                    let manifest_json = std::fs::read_to_string(p.join("manifest.json"))
                        .ok()
                        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
                    let name = manifest_json
                        .as_ref()
                        .and_then(|v| v["header"]["name"].as_str().map(ToString::to_string))
                        .unwrap_or_else(|| fname.clone());
                    let is_shader = folder.contains("resource")
                        && (p.join("materials").is_dir()
                            || p.join("renderer").is_dir()
                            || manifest_json.as_ref().is_some_and(|v| {
                                v["capabilities"]
                                    .as_array()
                                    .is_some_and(|arr| {
                                        arr.iter().any(|c| {
                                            matches!(c.as_str(), Some("pbr" | "raytraced"))
                                        })
                                    })
                            }));
                    let label = if is_shader {
                        "Shader Pack"
                    } else {
                        default_label
                    };
                    out.push(BedrockPackItem {
                        name,
                        pack_type: label.to_string(),
                        folder: fname,
                        size_bytes: dir_size(&p),
                        path: p,
                    });
                }
            }
        }
    }
    out
}

pub fn list_bedrock_worlds() -> Vec<BedrockWorldItem> {
    let mut out = Vec::new();
    let Some(base) = com_mojang_dir() else {
        return out;
    };
    let dir = base.join("minecraftWorlds");
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                let fname = e.file_name().to_string_lossy().to_string();
                let name = std::fs::read_to_string(p.join("levelname.txt"))
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| fname.clone());
                out.push(BedrockWorldItem {
                    name,
                    folder: fname,
                    size_bytes: dir_size(&p),
                    path: p,
                });
            }
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BedrockLogFile {
    pub name: String,
    pub size_bytes: u64,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BedrockScreenshot {
    pub name: String,
    pub size_bytes: u64,
    pub path: PathBuf,
}

pub fn list_bedrock_logs_files() -> Vec<BedrockLogFile> {
    let mut with_mtime: Vec<(std::time::SystemTime, BedrockLogFile)> = Vec::new();
    let mut seen = HashSet::new();
    for root in all_bedrock_roots() {
        for sub in ["logs", "crash-reports"] {
            let dir = root.join(sub);
            if let Ok(rd) = std::fs::read_dir(&dir) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.is_file() && seen.insert(p.clone()) {
                        let meta = p.metadata().ok();
                        let size_bytes = meta.as_ref().map(|m| m.len()).unwrap_or(0);
                        let mtime = meta
                            .and_then(|m| m.modified().ok())
                            .unwrap_or(std::time::UNIX_EPOCH);
                        with_mtime.push((
                            mtime,
                            BedrockLogFile {
                                name: e.file_name().to_string_lossy().to_string(),
                                size_bytes,
                                path: p,
                            },
                        ));
                    }
                }
            }
        }
    }
    with_mtime.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
    with_mtime.into_iter().map(|(_, f)| f).collect()
}

pub fn bedrock_logs_dir() -> Option<PathBuf> {
    for root in all_bedrock_roots() {
        let p = root.join("logs");
        if p.is_dir() {
            return Some(p);
        }
    }
    bedrock_root().ok().map(|r| {
        let p = r.join("logs");
        let _ = std::fs::create_dir_all(&p);
        p
    })
}

pub fn bedrock_log_path() -> Option<PathBuf> {
    for root in all_bedrock_roots() {
        let p = root.join("logs/bedrock.log");
        if p.is_file() {
            return Some(p);
        }
    }
    bedrock_logs_dir().map(|d| d.join("bedrock.log"))
}

pub fn bedrock_screenshots_dir() -> Option<PathBuf> {
    if let Some(base) = com_mojang_dir() {
        for name in ["Screenshots", "screenshots"] {
            let p = base.join(name);
            if p.is_dir() {
                return Some(p);
            }
        }
        let p = base.join("Screenshots");
        let _ = std::fs::create_dir_all(&p);
        return Some(p);
    }
    for root in all_bedrock_roots() {
        let p = root.join("screenshots");
        if p.is_dir() {
            return Some(p);
        }
    }
    None
}

pub fn list_bedrock_screenshots() -> Vec<BedrockScreenshot> {
    let mut dirs = Vec::new();
    if let Some(base) = com_mojang_dir() {
        dirs.push(base.join("Screenshots"));
        dirs.push(base.join("screenshots"));
    }
    for root in all_bedrock_roots() {
        dirs.push(root.join("screenshots"));
    }
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for d in dirs {
        if let Ok(rd) = std::fs::read_dir(&d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_file()
                    && p.extension()
                        .and_then(|s| s.to_str())
                        .is_some_and(|ext| matches!(ext.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp"))
                    && seen.insert(p.clone())
                {
                    out.push(BedrockScreenshot {
                        name: e.file_name().to_string_lossy().to_string(),
                        size_bytes: p.metadata().map(|m| m.len()).unwrap_or(0),
                        path: p,
                    });
                }
            }
        }
    }
    out
}

pub async fn repatch_gala_bedrock_client() -> Result<String, String> {
    let root = bedrock_root()?;
    ensure_bundled_bedrock_tools(&root);
    ensure_remote_bedrock_tools(&root).await;
    let dll = root.join("tools").join("Gala.Bedrock.Client.dll");
    if dll.exists() {
        patch_gala_bedrock_client_dll(&dll);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let wine = detect_wine_runtime();
        if let Ok(prefix) = wine_prefix_dir() {
            if !wine.binary_path.is_empty() && wine_prefix_initialized(&prefix) {
                ensure_wine_system32_shims(&prefix, &wine.binary_path);
                ensure_wine_winrt_registry(&prefix, &wine.binary_path, true)?;
            }
            apply_gala_bedrock_client_theme_and_logo(&prefix);
        }
        return Ok("Gala Bedrock Client DLL, Wine system32 shims, and WinRT registry verified & repaired!".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        apply_windows_gala_bedrock_theme_and_logos();
        Ok("Gala Bedrock Client DLL, Injector, and assets verified & re-patched!".to_string())
    }
}

pub fn parse_bedrock_options_txt(raw: &str) -> (BedrockGameOptions, Vec<(String, String)>) {
    let mut opts = BedrockGameOptions::default();
    let mut extras = Vec::new();
    for line in raw.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        match key {
            "gfx_fullscreen" => opts.fullscreen = val == "1" || val.eq_ignore_ascii_case("true"),
            "gfx_vsync" => opts.vsync = val == "1" || val.eq_ignore_ascii_case("true"),
            "gfx_max_framerate" => opts.max_framerate = val.parse().unwrap_or(opts.max_framerate),
            "gfx_viewdistance" => {
                let raw_dist: u32 = val.parse().unwrap_or(opts.render_distance_chunks);
                // Older options.txt stores blocks (multiples of 16 >= 64) or chunks directly.
                opts.render_distance_chunks = if raw_dist >= 64 && raw_dist % 16 == 0 {
                    raw_dist / 16
                } else {
                    raw_dist.max(4)
                };
            }
            "gfx_field_of_view" => opts.fov = val.parse::<f32>().map(|f| f.round() as u32).unwrap_or(opts.fov),
            "gfx_msaa" => opts.msaa = val.parse().unwrap_or(opts.msaa),
            "gfx_smoothlighting" => opts.smooth_lighting = val == "1" || val.eq_ignore_ascii_case("true"),
            "gfx_multithreaded_renderer" => opts.multithreaded_renderer = val == "1" || val.eq_ignore_ascii_case("true"),
            "gfx_fancyskies" => opts.fancy_skies = val == "1" || val.eq_ignore_ascii_case("true"),
            _ => extras.push((key.to_string(), val.to_string())),
        }
    }
    (opts, extras)
}

pub fn serialize_bedrock_options_txt(opts: &BedrockGameOptions, extras: &[(String, String)]) -> String {
    let mut lines = vec![
        format!("gfx_fullscreen:{}", u8::from(opts.fullscreen)),
        format!("gfx_vsync:{}", u8::from(opts.vsync)),
        format!("gfx_max_framerate:{}", opts.max_framerate),
        format!("gfx_viewdistance:{}", opts.render_distance_chunks.max(4)),
        format!("gfx_field_of_view:{}", opts.fov.clamp(30, 110)),
        format!("gfx_msaa:{}", opts.msaa),
        format!("gfx_smoothlighting:{}", u8::from(opts.smooth_lighting)),
        format!("gfx_multithreaded_renderer:{}", u8::from(opts.multithreaded_renderer)),
        format!("gfx_fancyskies:{}", u8::from(opts.fancy_skies)),
    ];
    for (k, v) in extras {
        lines.push(format!("{k}:{v}"));
    }
    lines.join("\n") + "\n"
}

pub fn bedrock_options_txt_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for dir in bedrock_custom_skin_dirs() {
        let p = dir.join("options.txt");
        if !paths.contains(&p) {
            paths.push(p);
        }
    }
    paths
}

pub fn read_bedrock_game_options() -> BedrockGameOptions {
    for p in bedrock_options_txt_paths() {
        if let Ok(raw) = std::fs::read_to_string(&p) {
            return parse_bedrock_options_txt(&raw).0;
        }
    }
    BedrockGameOptions::default()
}

pub fn write_bedrock_game_options(opts: &BedrockGameOptions) -> Result<(), String> {
    let mut targets: Vec<PathBuf> = bedrock_options_txt_paths()
        .into_iter()
        .filter(|p| p.exists())
        .collect();
    if targets.is_empty()
        && let Some(com) = com_mojang_dir()
    {
        let pe = com.join("minecraftpe");
        let _ = std::fs::create_dir_all(&pe);
        targets.push(pe.join("options.txt"));
    }
    if targets.is_empty()
        && let Some(first) = bedrock_options_txt_paths().into_iter().next()
    {
        if let Some(parent) = first.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        targets.push(first);
    }
    if targets.is_empty() {
        return Err("Bedrock options.txt folder has not been created yet — launch Bedrock once first.".to_string());
    }
    for target in targets {
        let extras = std::fs::read_to_string(&target)
            .ok()
            .map(|raw| parse_bedrock_options_txt(&raw).1)
            .unwrap_or_default();
        let text = serialize_bedrock_options_txt(opts, &extras);
        if let Some(parent) = target.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(&target, text).map_err(|e| format!("Failed writing {}: {e}", target.display()))?;
    }
    Ok(())
}

pub async fn export_bedrock_instance(id: &str, dest_zip: &Path) -> Result<PathBuf, String> {
    let inst = load_instances()
        .into_iter()
        .find(|i| i.id == id)
        .ok_or_else(|| format!("Bedrock instance {id} not found."))?;
    if let Some(parent) = dest_zip.parent() {
        tokio::fs::create_dir_all(parent).await.map_err(|e| e.to_string())?;
    }
    let file = tokio::fs::File::create(dest_zip)
        .await
        .map_err(|e| format!("Failed creating export archive {}: {e}", dest_zip.display()))?;
    let mut writer = async_zip::tokio::write::ZipFileWriter::with_tokio(file);

    let meta_bytes = serde_json::to_vec_pretty(&inst).map_err(|e| e.to_string())?;
    let meta_entry = async_zip::ZipEntryBuilder::new(
        "gala-bedrock-instance.json".to_string().into(),
        async_zip::Compression::Deflate,
    );
    writer
        .write_entry_whole(meta_entry, &meta_bytes)
        .await
        .map_err(|e| format!("ZIP write error: {e}"))?;

    for opt_path in bedrock_options_txt_paths() {
        if opt_path.is_file()
            && let Ok(bytes) = tokio::fs::read(&opt_path).await
        {
            let entry = async_zip::ZipEntryBuilder::new(
                "options.txt".to_string().into(),
                async_zip::Compression::Deflate,
            );
            let _ = writer.write_entry_whole(entry, &bytes).await;
            break;
        }
    }

    if let Some(com) = com_mojang_dir() {
        for folder in ["resource_packs", "behavior_packs", "skin_packs", "minecraftWorlds"] {
            let dir = com.join(folder);
            if !dir.is_dir() {
                continue;
            }
            let mut stack = vec![dir.clone()];
            while let Some(cur) = stack.pop() {
                let Ok(mut rd) = tokio::fs::read_dir(&cur).await else {
                    continue;
                };
                while let Ok(Some(entry)) = rd.next_entry().await {
                    let path = entry.path();
                    if path.is_dir() {
                        stack.push(path);
                    } else if let Ok(rel) = path.strip_prefix(&com)
                        && let Ok(meta) = tokio::fs::metadata(&path).await
                        && meta.len() <= 256 * 1024 * 1024
                        && let Ok(bytes) = tokio::fs::read(&path).await
                    {
                        let archive_name = format!("com.mojang/{}", rel.to_string_lossy().replace('\\', "/"));
                        let builder = async_zip::ZipEntryBuilder::new(
                            archive_name.into(),
                            async_zip::Compression::Deflate,
                        );
                        writer
                            .write_entry_whole(builder, &bytes)
                            .await
                            .map_err(|e| format!("ZIP entry error: {e}"))?;
                    }
                }
            }
        }
    }

    writer
        .close()
        .await
        .map_err(|e| format!("Failed finalizing export archive: {e}"))?;
    Ok(dest_zip.to_path_buf())
}

fn copy_dir_missing_only(src: &Path, dst: &Path) -> usize {
    let mut copied = 0;
    let Ok(rd) = std::fs::read_dir(src) else {
        return 0;
    };
    let _ = std::fs::create_dir_all(dst);
    for entry in rd.flatten() {
        let sp = entry.path();
        let dp = dst.join(entry.file_name());
        if sp.is_dir() {
            copied += copy_dir_missing_only(&sp, &dp);
        } else if sp.is_file() && !dp.exists() && std::fs::copy(&sp, &dp).is_ok() {
            copied += 1;
        }
    }
    copied
}

pub fn migrate_bedrock_content() -> Result<String, String> {
    let dest_com = com_mojang_dir()
        .or_else(|| {
            bedrock_root().ok().map(|r| r.join("shared/com.mojang"))
        })
        .ok_or_else(|| "Could not locate active Bedrock com.mojang folder.".to_string())?;
    let mut sources: Vec<PathBuf> = Vec::new();
    #[cfg(not(target_os = "windows"))]
    if let Ok(home) = std::env::var("HOME") {
        let flarial_users = PathBuf::from(home).join("Library/Application Support/Flarial/macOS/prefix/drive_c/users");
        if let Ok(rd) = std::fs::read_dir(flarial_users) {
            for u in rd.flatten() {
                for rel in [
                    "AppData/Roaming/Minecraft Bedrock/Users/Shared/games/com.mojang",
                    "AppData/Local/Packages/Microsoft.MinecraftUWP_8wekyb3d8bbwe/LocalState/games/com.mojang",
                ] {
                    let p = u.path().join(rel);
                    if p.is_dir() && p != dest_com {
                        sources.push(p);
                    }
                }
            }
        }
    }
    for root in all_bedrock_roots() {
        let p = root.join("shared/com.mojang");
        if p.is_dir() && p != dest_com {
            sources.push(p);
        }
    }

    let mut copied_files = 0usize;
    for src_com in sources {
        for sub in ["resource_packs", "behavior_packs", "skin_packs", "minecraftWorlds"] {
            let s = src_com.join(sub);
            if s.is_dir() {
                copied_files += copy_dir_missing_only(&s, &dest_com.join(sub));
            }
        }
    }
    if copied_files == 0 {
        Ok("All packs and worlds are already synced with your active Bedrock folder.".to_string())
    } else {
        Ok(format!("Migrated {copied_files} pack/world files into your active Bedrock com.mojang folder."))
    }
}

pub fn create_bedrock_shortcut(id: &str) -> Result<PathBuf, String> {
    let inst = load_instances()
        .into_iter()
        .find(|i| i.id == id)
        .ok_or_else(|| format!("Bedrock instance {id} not found."))?;
    let safe_name = sanitize_filename::sanitize(&inst.name);
    let user_dirs = directories::UserDirs::new()
        .ok_or_else(|| "Could not determine user Desktop directory.".to_string())?;
    let desktop = user_dirs
        .desktop_dir()
        .map(PathBuf::from)
        .unwrap_or_else(|| user_dirs.home_dir().join("Desktop"));
    let _ = std::fs::create_dir_all(&desktop);

    #[cfg(target_os = "macos")]
    {
        let script_path = desktop.join(format!("{safe_name}.command"));
        let app_target = std::env::current_exe()
            .ok()
            .and_then(|exe| {
                let mut cur = exe.as_path();
                while let Some(p) = cur.parent() {
                    if p.extension().is_some_and(|e| e == "app") {
                        return Some(p.to_string_lossy().to_string());
                    }
                    cur = p;
                }
                None
            })
            .unwrap_or_else(|| "Gala Client".to_string());
        let body = if app_target.ends_with(".app") {
            format!("#!/bin/bash\nopen \"{}\"\n", app_target)
        } else {
            "#!/bin/bash\nopen -a \"Gala Client\"\n".to_string()
        };
        std::fs::write(&script_path, body).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&script_path, std::fs::Permissions::from_mode(0o755));
        }
        return Ok(script_path);
    }

    #[cfg(target_os = "windows")]
    {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let lnk_path = desktop.join(format!("{safe_name}.lnk"));
        let ps_cmd = format!(
            "$ws=New-Object -ComObject WScript.Shell; $s=$ws.CreateShortcut('{}'); $s.TargetPath='{}'; $s.Description='{}'; $s.Save()",
            lnk_path.to_string_lossy().replace('\'', "''"),
            exe.to_string_lossy().replace('\'', "''"),
            inst.name.replace('\'', "''")
        );
        let st = Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_cmd])
            .status()
            .map_err(|e| format!("Failed creating shortcut: {e}"))?;
        if !st.success() {
            return Err("PowerShell failed to create Windows Desktop shortcut.".to_string());
        }
        return Ok(lnk_path);
    }

    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        let desktop_file = desktop.join(format!("{safe_name}.desktop"));
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let content = format!(
            "[Desktop Entry]\nType=Application\nName={}\nExec=\"{}\"\nTerminal=false\n",
            inst.name,
            exe.to_string_lossy()
        );
        std::fs::write(&desktop_file, content).map_err(|e| e.to_string())?;
        Ok(desktop_file)
    }
}

pub fn clear_bedrock_shader_cache() -> Result<String, String> {
    let root = bedrock_root()?;
    let cache = root.join("graphics-cache");
    let mut cleared = 0usize;
    if cache.is_dir() {
        let _ = std::fs::remove_dir_all(&cache);
        let _ = std::fs::create_dir_all(&cache);
        cleared += 1;
    }
    #[cfg(not(target_os = "windows"))]
    if let Ok(prefix) = wine_prefix_dir()
        && let Ok(rd) = std::fs::read_dir(prefix.join("drive_c/users"))
    {
        for u in rd.flatten() {
            for rel in ["AppData/Local/D3DSCache", "AppData/Local/dxmt"] {
                let p = u.path().join(rel);
                if p.is_dir() && std::fs::remove_dir_all(&p).is_ok() {
                    cleared += 1;
                }
            }
        }
    }
    if cleared == 0 {
        Ok("Shader cache was already clean.".to_string())
    } else {
        Ok(format!("Cleared {cleared} Bedrock graphics/shader cache directory(s)."))
    }
}

pub async fn repair_bedrock_runtime() -> Result<String, String> {
    repatch_gala_bedrock_client().await
}

pub fn reset_bedrock_instance(id: &str) -> Result<Vec<BedrockInstance>, String> {
    let list = update_instance_settings(
        id,
        BedrockInstanceSettingsUpdate {
            server_address: Some(None),
            resolution_w: Some(None),
            resolution_h: Some(None),
            fullscreen: Some(None),
            fps_cap: Some(Some(120)),
            graphics_backend: Some(None),
            auto_update_tools: Some(true),
            launch_env: Some(None),
            launch_args: Some(None),
        },
    );
    let _ = write_bedrock_game_options(&BedrockGameOptions::default());
    Ok(list)
}

async fn detect_archive_pack_type(file: &Path) -> &'static str {
    let Ok(reader) = ZipFileReader::new(file).await else {
        return "resource_packs";
    };
    let count = reader.file().entries().len();
    for idx in 0..count {
        let Ok(fname) = reader.file().entries()[idx].filename().as_str() else {
            continue;
        };
        let low = fname.to_ascii_lowercase();
        if low.ends_with(".mcpack") {
            return "addon_bundle";
        }
        if low == "level.dat" || low.ends_with("/level.dat") {
            return "minecraftWorlds";
        }
        if low == "manifest.json" || low.ends_with("/manifest.json") {
            if let Ok(mut entry) = reader.reader_with_entry(idx).await {
                let mut buf = Vec::new();
                if entry.read_to_end_checked(&mut buf).await.is_ok()
                    && let Ok(v) = serde_json::from_slice::<serde_json::Value>(&buf)
                {
                    if let Some(mods) = v["modules"].as_array() {
                        for m in mods {
                            match m["type"].as_str().unwrap_or("") {
                                "data" | "script" => return "behavior_packs",
                                "skin_pack" => return "skin_packs",
                                "resources" => return "resource_packs",
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
    }
    "resource_packs"
}

pub async fn import_bedrock_package(file: &Path) -> Result<String, String> {
    let base = com_mojang_dir()
        .or_else(|| ensure_default_com_mojang_dir())
        .ok_or_else(|| "Could not find Bedrock com.mojang directory.".to_string())?;

    let ext = file
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let stem = file
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("imported")
        .to_string();

    let kind_folder = match ext.as_str() {
        "mcworld" => "minecraftWorlds",
        "mcpack" => {
            let d = detect_archive_pack_type(file).await;
            if d == "addon_bundle" { "resource_packs" } else { d }
        }
        "mcaddon" | "zip" => detect_archive_pack_type(file).await,
        _ => return Err("Supported files: .mcpack, .mcaddon, .mcworld, .zip".to_string()),
    };

    if kind_folder == "addon_bundle" {
        let tmp = std::env::temp_dir().join(format!("gala_addon_{stem}"));
        let _ = std::fs::remove_dir_all(&tmp);
        extract_zip_clean(file, &tmp).await?;
        let mut count = 0usize;
        if let Ok(rd) = std::fs::read_dir(&tmp) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|s| s.to_str()).is_some_and(|x| x.eq_ignore_ascii_case("mcpack")) {
                    let sub_dest_folder = detect_archive_pack_type(&p).await;
                    let target_folder = if sub_dest_folder == "addon_bundle" { "resource_packs" } else { sub_dest_folder };
                    let sub_stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("pack");
                    extract_zip_clean(&p, &base.join(target_folder).join(sub_stem)).await?;
                    count += 1;
                }
            }
        }
        let _ = std::fs::remove_dir_all(&tmp);
        if count > 0 {
            return Ok(format!("Imported {count} packs from {stem}.{ext} into Bedrock!"));
        }
        let dest = base.join("behavior_packs").join(&stem);
        extract_zip_clean(file, &dest).await?;
        return Ok(format!("Imported {stem}.{ext} into Bedrock!"));
    }

    let dest = base.join(kind_folder).join(&stem);
    extract_zip_clean(file, &dest).await?;
    Ok(format!("Imported {stem}.{ext} into Bedrock ({kind_folder})!"))
}

pub fn read_bedrock_log() -> String {
    for root in all_bedrock_roots() {
        let p = root.join("logs/bedrock.log");
        if let Ok(s) = std::fs::read_to_string(&p) {
            return s;
        }
    }
    "No Bedrock log recorded yet.".to_string()
}

pub fn resolve_bedrock_folder(sub: Option<&str>) -> Option<PathBuf> {
    let target = match sub {
        Some("com.mojang") => com_mojang_dir().or_else(|| bedrock_root().ok()),
        Some(s) => bedrock_root().ok().map(|r| r.join(s)),
        None => bedrock_root().ok(),
    };
    if let Some(ref p) = target {
        let _ = std::fs::create_dir_all(p);
    }
    target
}

// =========================================================================
// UNIFIED BEDROCK MARKETPLACE (CurseForge gameId=78022 + Modrinth)
// =========================================================================

pub const CURSEFORGE_BEDROCK_GAME_ID: u32 = 78022;
pub const CF_BEDROCK_CLASS_ADDONS: u32 = 4984;
pub const CF_BEDROCK_CLASS_MAPS: u32 = 6913;
pub const CF_BEDROCK_CLASS_SKINS: u32 = 6925;
pub const CF_BEDROCK_CLASS_TEXTURES: u32 = 6929;
pub const CF_BEDROCK_CLASS_SCRIPTS: u32 = 6940;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BedrockCategoryItem {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BedrockAuthor {
    pub name: String,
    pub url: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BedrockMarketItem {
    pub provider: ProviderId,
    pub id: String,
    pub name: String,
    pub slug: String,
    pub summary: String,
    pub author: String,
    pub icon_url: Option<String>,
    pub banner_url: Option<String>,
    pub downloads: u64,
    pub updated: String,
    pub website_url: Option<String>,
    pub latest_version_id: Option<String>,
    pub download_url: Option<String>,
    pub file_name: Option<String>,
    pub category: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BedrockVersionFile {
    pub version_id: String,
    pub display_name: String,
    pub file_name: String,
    pub download_url: Option<String>,
    pub file_size: u64,
    pub downloads: u64,
    pub published: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub release_type: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BedrockMarketDetail {
    pub provider: ProviderId,
    pub id: String,
    pub name: String,
    pub slug: String,
    pub summary: String,
    pub body_markdown: String,
    pub icon_url: Option<String>,
    pub banner_url: Option<String>,
    pub downloads: u64,
    pub created: String,
    pub updated: String,
    pub license: Option<String>,
    pub website_url: Option<String>,
    pub categories: Vec<String>,
    pub game_versions: Vec<String>,
    pub authors: Vec<BedrockAuthor>,
    pub gallery: Vec<GalleryImage>,
    pub versions: Vec<BedrockVersionFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BedrockInstallRecord {
    provider: ProviderId,
    project_id: String,
    version_id: String,
    dest_path: String,
}

fn market_installs_file() -> Option<PathBuf> {
    bedrock_root().ok().map(|r| r.join("market_installs.json"))
}

fn load_market_install_records() -> Vec<BedrockInstallRecord> {
    let Some(fp) = market_installs_file() else {
        return Vec::new();
    };
    std::fs::read_to_string(fp)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_market_install_records(records: &[BedrockInstallRecord]) {
    if let Some(fp) = market_installs_file()
        && let Ok(json) = serde_json::to_string_pretty(records)
    {
        if let Some(parent) = fp.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(fp, json);
    }
}

pub fn installed_bedrock_market_map() -> HashMap<(ProviderId, String), String> {
    load_market_install_records()
        .into_iter()
        .filter(|r| Path::new(&r.dest_path).exists())
        .map(|r| ((r.provider, r.project_id), r.version_id))
        .collect()
}

pub fn remove_bedrock_market_install(provider: ProviderId, project_id: &str) -> Result<String, String> {
    let mut records = load_market_install_records();
    let mut removed = false;
    records.retain(|r| {
        if r.provider == provider && r.project_id == project_id {
            let p = Path::new(&r.dest_path);
            if p.exists() {
                if p.is_dir() {
                    let _ = std::fs::remove_dir_all(p);
                } else {
                    let _ = std::fs::remove_file(p);
                }
            }
            removed = true;
            false
        } else {
            true
        }
    });
    save_market_install_records(&records);
    if removed {
        Ok("Removed installed Bedrock content.".to_string())
    } else {
        Err("Install record not found on disk.".to_string())
    }
}

fn market_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .user_agent("GalaClientOne/2.14.0 (galaclient.com)")
        .build()
        .map_err(|e| e.to_string())
}

fn cf_class_for_section(section_slug: &str) -> u32 {
    match section_slug {
        "addon" => CF_BEDROCK_CLASS_ADDONS,
        "texture" | "shader" => CF_BEDROCK_CLASS_TEXTURES,
        "world" => CF_BEDROCK_CLASS_MAPS,
        "skin" => CF_BEDROCK_CLASS_SKINS,
        "script" => CF_BEDROCK_CLASS_SCRIPTS,
        _ => CF_BEDROCK_CLASS_ADDONS,
    }
}

fn modrinth_project_type_for_section(section_slug: &str) -> &'static str {
    match section_slug {
        "texture" | "skin" => "resourcepack",
        "shader" => "shader",
        "world" | "script" => "datapack",
        _ => "mod",
    }
}

pub async fn list_bedrock_market_categories(
    provider: ProviderId,
    section_slug: &str,
) -> Result<Vec<BedrockCategoryItem>, String> {
    let client = market_client()?;
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    match provider {
        ProviderId::CurseForge => {
            let class_id = cf_class_for_section(section_slug);
            let url = format!(
                "{}/categories?gameId={}&classId={class_id}",
                oneclient_common::constants::CURSEFORGE_API_URL,
                CURSEFORGE_BEDROCK_GAME_ID
            );
            let resp = client
                .get(&url)
                .header("x-api-key", oneclient_common::constants::CURSEFORGE_API_KEY)
                .send()
                .await
                .map_err(|e| e.to_string())?;
            let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
            if let Some(arr) = val["data"].as_array() {
                for c in arr {
                    let id = c["id"].as_u64().unwrap_or(0) as u32;
                    let name = c["name"].as_str().unwrap_or("").trim().to_string();
                    let is_class = c["isClass"].as_bool().unwrap_or(false);
                    if id > 0 && !is_class && !name.is_empty() && seen.insert(name.clone()) {
                        out.push(BedrockCategoryItem {
                            key: id.to_string(),
                            label: name,
                        });
                    }
                }
            }
        }
        ProviderId::Modrinth => {
            let ptype = modrinth_project_type_for_section(section_slug);
            let url = format!(
                "{}/v2/tag/category",
                oneclient_common::constants::MODRINTH_API_URL
            );
            let resp = client.get(&url).send().await.map_err(|e| e.to_string())?;
            let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
            if let Some(arr) = val.as_array() {
                for c in arr {
                    let ctype = c["project_type"].as_str().unwrap_or("");
                    let name = c["name"].as_str().unwrap_or("").trim().to_string();
                    if ctype == ptype && !name.is_empty() && seen.insert(name.clone()) {
                        out.push(BedrockCategoryItem {
                            key: name.clone(),
                            label: name,
                        });
                    }
                }
            }
            if section_slug == "addon" && seen.insert("geyser".to_string()) {
                out.insert(
                    0,
                    BedrockCategoryItem {
                        key: "geyser".to_string(),
                        label: "Geyser / Bedrock".to_string(),
                    },
                );
            }
        }
        ProviderId::Local => {}
    }

    out.sort_by(|a, b| a.label.to_ascii_lowercase().cmp(&b.label.to_ascii_lowercase()));
    Ok(out)
}

pub async fn list_bedrock_override_versions() -> Result<Vec<String>, String> {
    let mut versions = Vec::new();
    let mut seen = HashSet::new();

    for inst in load_instances() {
        if seen.insert(inst.version.clone()) {
            versions.push(inst.version);
        }
    }

    if let Ok(avail) = list_available_versions().await {
        for v in avail {
            if seen.insert(v.version.clone()) {
                versions.push(v.version);
            }
        }
    }

    if let Ok(client) = market_client() {
        let url = format!(
            "{}/games/{CURSEFORGE_BEDROCK_GAME_ID}/versions",
            oneclient_common::constants::CURSEFORGE_API_URL
        );
        if let Ok(resp) = client
            .get(&url)
            .header("x-api-key", oneclient_common::constants::CURSEFORGE_API_KEY)
            .send()
            .await
            && let Ok(val) = resp.json::<serde_json::Value>().await
            && let Some(groups) = val["data"].as_array()
        {
            for grp in groups {
                if let Some(arr) = grp["versions"].as_array() {
                    for v in arr {
                        if let Some(s) = v.as_str()
                            && seen.insert(s.to_string())
                        {
                            versions.push(s.to_string());
                        }
                    }
                }
            }
        }
    }

    Ok(versions)
}

pub async fn search_bedrock_market(
    provider: ProviderId,
    section_slug: &str,
    query: &str,
    selected_categories: &[String],
    game_version: Option<&str>,
    sort: &str,
    index: usize,
    page_size: usize,
) -> Result<(Vec<BedrockMarketItem>, usize), String> {
    let client = market_client()?;
    let trimmed = query.trim();

    match provider {
        ProviderId::CurseForge => {
            let class_id = cf_class_for_section(section_slug);
            let sort_field = match sort {
                "downloads" => 6,
                "newest" => 11,
                "updated" => 3,
                _ => 1,
            };
            let mut url = reqwest::Url::parse(&format!(
                "{}/mods/search",
                oneclient_common::constants::CURSEFORGE_API_URL
            ))
            .map_err(|e| e.to_string())?;
            {
                let mut q = url.query_pairs_mut();
                q.append_pair("gameId", &CURSEFORGE_BEDROCK_GAME_ID.to_string());
                q.append_pair("classId", &class_id.to_string());
                q.append_pair("pageSize", &page_size.to_string());
                q.append_pair("index", &index.to_string());
                q.append_pair("sortField", &sort_field.to_string());
                q.append_pair("sortOrder", "desc");

                let eff_query = if section_slug == "shader" && trimmed.is_empty() {
                    "shader".to_string()
                } else if section_slug == "shader" {
                    format!("{trimmed} shader")
                } else {
                    trimmed.to_string()
                };
                if !eff_query.is_empty() {
                    q.append_pair("searchFilter", &eff_query);
                }
                if let Some(ver) = game_version.filter(|s| !s.trim().is_empty()) {
                    q.append_pair("gameVersion", ver.trim());
                }
                let cat_ids: Vec<u32> = selected_categories
                    .iter()
                    .filter_map(|s| s.parse::<u32>().ok())
                    .collect();
                if cat_ids.len() == 1 {
                    q.append_pair("categoryId", &cat_ids[0].to_string());
                } else if !cat_ids.is_empty() {
                    q.append_pair(
                        "categoryIds",
                        &serde_json::to_string(&cat_ids).unwrap_or_default(),
                    );
                }
            }
            let resp = client
                .get(url)
                .header("x-api-key", oneclient_common::constants::CURSEFORGE_API_KEY)
                .send()
                .await
                .map_err(|e| e.to_string())?;
            let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
            let total = val["pagination"]["totalCount"].as_u64().unwrap_or(0) as usize;
            let mut items = Vec::new();
            if let Some(arr) = val["data"].as_array() {
                for m in arr {
                    let latest = m["latestFiles"].as_array().and_then(|f| f.first());
                    let banner_url = m["screenshots"]
                        .as_array()
                        .and_then(|s| s.first())
                        .and_then(|s| s["thumbnailUrl"].as_str().or_else(|| s["url"].as_str()))
                        .map(ToString::to_string);
                    items.push(BedrockMarketItem {
                        provider: ProviderId::CurseForge,
                        id: m["id"].as_u64().unwrap_or(0).to_string(),
                        name: m["name"].as_str().unwrap_or("Untitled").to_string(),
                        slug: m["slug"].as_str().unwrap_or("").to_string(),
                        summary: m["summary"].as_str().unwrap_or("").to_string(),
                        author: m["authors"]
                            .as_array()
                            .and_then(|a| a.first())
                            .and_then(|a| a["name"].as_str())
                            .unwrap_or("Creator")
                            .to_string(),
                        icon_url: m["logo"]["thumbnailUrl"]
                            .as_str()
                            .or_else(|| m["logo"]["url"].as_str())
                            .map(ToString::to_string),
                        banner_url,
                        downloads: m["downloadCount"].as_u64().unwrap_or(0),
                        updated: m["dateModified"].as_str().unwrap_or("").chars().take(10).collect(),
                        website_url: m["links"]["websiteUrl"].as_str().map(ToString::to_string),
                        latest_version_id: latest.and_then(|f| f["id"].as_u64()).map(|v| v.to_string()),
                        download_url: latest.and_then(|f| f["downloadUrl"].as_str()).map(ToString::to_string),
                        file_name: latest.and_then(|f| f["fileName"].as_str()).map(ToString::to_string),
                        category: m["categories"]
                            .as_array()
                            .and_then(|c| c.first())
                            .and_then(|c| c["name"].as_str())
                            .unwrap_or("Bedrock")
                            .to_string(),
                    });
                }
            }
            Ok((items, total))
        }
        ProviderId::Modrinth => {
            let mut url = reqwest::Url::parse(&format!(
                "{}/v2/search",
                oneclient_common::constants::MODRINTH_API_URL
            ))
            .map_err(|e| e.to_string())?;
            let index_name = match sort {
                "downloads" => "downloads",
                "newest" => "newest",
                "updated" => "updated",
                _ => "relevance",
            };
            let ptype = modrinth_project_type_for_section(section_slug);
            let mut groups: Vec<Vec<String>> = Vec::new();

            if section_slug == "addon" {
                if selected_categories.is_empty() && trimmed.is_empty() {
                    groups.push(vec!["categories:geyser".to_string()]);
                } else {
                    groups.push(vec![
                        "project_type:mod".to_string(),
                        "project_type:plugin".to_string(),
                        "project_type:datapack".to_string(),
                    ]);
                }
            } else {
                groups.push(vec![format!("project_type:{ptype}")]);
            }

            for cat in selected_categories {
                groups.push(vec![format!("categories:{cat}")]);
            }

            if let Some(ver) = game_version.filter(|s| !s.trim().is_empty()) {
                // Bedrock 1.26.60.5 uses latest Bedrock numbering; match Java/Modrinth only for 1.x versions
                let v = ver.trim();
                let parts: Vec<&str> = v.split('.').collect();
                if parts.len() >= 2 && parts[0] == "1" && parts[1].parse::<u32>().unwrap_or(99) <= 21 {
                    let base = if parts.len() >= 3 && parts[2].parse::<u32>().unwrap_or(99) >= 15 {
                        format!("{}.{}", parts[0], parts[1])
                    } else {
                        v.to_string()
                    };
                    groups.push(vec![format!("versions:{base}")]);
                }
            }

            let effective_query = match (section_slug, trimmed.is_empty()) {
                ("addon", false) if !selected_categories.iter().any(|c| c == "geyser") => {
                    format!("{trimmed} bedrock")
                }
                ("texture", true) => "bedrock".to_string(),
                ("skin", true) => "bedrock skin".to_string(),
                ("skin", false) => format!("{trimmed} skin"),
                ("shader", true) => "bedrock".to_string(),
                ("world" | "script", true) => "bedrock".to_string(),
                _ => trimmed.to_string(),
            };

            {
                let mut q = url.query_pairs_mut();
                q.append_pair("limit", &page_size.to_string());
                q.append_pair("offset", &index.to_string());
                q.append_pair("index", index_name);
                if !effective_query.is_empty() {
                    q.append_pair("query", &effective_query);
                }
                if !groups.is_empty() {
                    q.append_pair(
                        "facets",
                        &serde_json::to_string(&groups).unwrap_or_default(),
                    );
                }
            }

            let resp = client.get(url).send().await.map_err(|e| e.to_string())?;
            let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
            let total = val["total_hits"].as_u64().unwrap_or(0) as usize;
            let mut items = Vec::new();
            if let Some(arr) = val["hits"].as_array() {
                for h in arr {
                    let pid = h["project_id"].as_str().unwrap_or("").to_string();
                    let slug = h["slug"].as_str().unwrap_or("").to_string();
                    let ptype_hit = h["project_type"].as_str().unwrap_or(ptype);
                    let banner_url = h["featured_gallery"]
                        .as_str()
                        .or_else(|| h["gallery"].as_array().and_then(|g| g.first()).and_then(|v| v.as_str()))
                        .map(ToString::to_string);
                    items.push(BedrockMarketItem {
                        provider: ProviderId::Modrinth,
                        id: pid,
                        name: h["title"].as_str().unwrap_or("Untitled").to_string(),
                        slug: slug.clone(),
                        summary: h["description"].as_str().unwrap_or("").to_string(),
                        author: h["author"].as_str().unwrap_or("Creator").to_string(),
                        icon_url: h["icon_url"]
                            .as_str()
                            .filter(|s| !s.is_empty())
                            .map(ToString::to_string),
                        banner_url,
                        downloads: h["downloads"].as_u64().unwrap_or(0),
                        updated: h["date_modified"].as_str().unwrap_or("").chars().take(10).collect(),
                        website_url: (!slug.is_empty())
                            .then(|| format!("https://modrinth.com/{ptype_hit}/{slug}")),
                        latest_version_id: h["latest_version"].as_str().map(ToString::to_string),
                        download_url: None,
                        file_name: None,
                        category: h["display_categories"]
                            .as_array()
                            .and_then(|c| c.first())
                            .and_then(|v| v.as_str())
                            .unwrap_or("Modrinth")
                            .to_string(),
                    });
                }
            }
            Ok((items, total))
        }
        ProviderId::Local => Ok((Vec::new(), 0)),
    }
}

pub async fn get_bedrock_market_detail(
    provider: ProviderId,
    project_id: &str,
) -> Result<BedrockMarketDetail, String> {
    let client = market_client()?;
    match provider {
        ProviderId::CurseForge => {
            let api = oneclient_common::constants::CURSEFORGE_API_URL;
            let key = oneclient_common::constants::CURSEFORGE_API_KEY;

            let mod_req = client
                .get(format!("{api}/mods/{project_id}"))
                .header("x-api-key", key)
                .send();
            let desc_req = client
                .get(format!("{api}/mods/{project_id}/description"))
                .header("x-api-key", key)
                .send();
            let files_req = client
                .get(format!("{api}/mods/{project_id}/files?pageSize=50"))
                .header("x-api-key", key)
                .send();

            let (mod_resp, desc_resp, files_resp) = tokio::join!(mod_req, desc_req, files_req);

            let mod_val: serde_json::Value = mod_resp
                .map_err(|e| e.to_string())?
                .json()
                .await
                .map_err(|e| e.to_string())?;
            let m = &mod_val["data"];

            let mut body_markdown = m["summary"].as_str().unwrap_or("").to_string();
            if let Ok(dr) = desc_resp
                && let Ok(dv) = dr.json::<serde_json::Value>().await
                && let Some(raw_html) = dv["data"].as_str()
                && let Some(md) = cf_html_to_markdown(raw_html)
            {
                body_markdown = md;
            }

            let mut gallery = Vec::new();
            if let Some(shots) = m["screenshots"].as_array() {
                for s in shots {
                    if let Some(url) = s["url"].as_str() {
                        gallery.push(GalleryImage {
                            url: url.to_string(),
                            thumbnail_url: s["thumbnailUrl"].as_str().map(ToString::to_string),
                            title: s["title"].as_str().filter(|t| !t.is_empty()).map(ToString::to_string),
                            featured: false,
                        });
                    }
                }
            }

            let mut versions = Vec::new();
            let mut game_versions = Vec::new();
            let mut seen_vers = HashSet::new();
            if let Ok(fr) = files_resp
                && let Ok(fv) = fr.json::<serde_json::Value>().await
                && let Some(arr) = fv["data"].as_array()
            {
                for f in arr {
                    let gvs: Vec<String> = f["gameVersions"]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str().map(ToString::to_string))
                                .collect()
                        })
                        .unwrap_or_default();
                    for gv in &gvs {
                        if seen_vers.insert(gv.clone()) {
                            game_versions.push(gv.clone());
                        }
                    }
                    let rt = match f["releaseType"].as_u64().unwrap_or(1) {
                        2 => "Beta",
                        3 => "Alpha",
                        _ => "Release",
                    }
                    .to_string();
                    versions.push(BedrockVersionFile {
                        version_id: f["id"].as_u64().unwrap_or(0).to_string(),
                        display_name: f["displayName"]
                            .as_str()
                            .or_else(|| f["fileName"].as_str())
                            .unwrap_or("Release")
                            .to_string(),
                        file_name: f["fileName"].as_str().unwrap_or("addon.mcaddon").to_string(),
                        download_url: f["downloadUrl"].as_str().map(ToString::to_string),
                        file_size: f["fileLength"].as_u64().unwrap_or(0),
                        downloads: f["downloadCount"].as_u64().unwrap_or(0),
                        published: f["fileDate"].as_str().unwrap_or("").chars().take(10).collect(),
                        game_versions: gvs,
                        loaders: vec!["Bedrock".to_string()],
                        release_type: rt,
                    });
                }
            }

            let authors: Vec<BedrockAuthor> = m["authors"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|a| BedrockAuthor {
                            name: a["name"].as_str().unwrap_or("Creator").to_string(),
                            url: a["url"].as_str().map(ToString::to_string),
                            avatar_url: a["avatarUrl"].as_str().map(ToString::to_string),
                        })
                        .collect()
                })
                .unwrap_or_default();

            let categories: Vec<String> = m["categories"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|c| c["name"].as_str().map(ToString::to_string))
                        .collect()
                })
                .unwrap_or_default();

            let banner_url = gallery
                .first()
                .and_then(|g| g.thumbnail_url.clone().or_else(|| Some(g.url.clone())));

            Ok(BedrockMarketDetail {
                provider: ProviderId::CurseForge,
                id: m["id"].as_u64().unwrap_or(0).to_string(),
                name: m["name"].as_str().unwrap_or("Untitled").to_string(),
                slug: m["slug"].as_str().unwrap_or("").to_string(),
                summary: m["summary"].as_str().unwrap_or("").to_string(),
                body_markdown,
                icon_url: m["logo"]["thumbnailUrl"]
                    .as_str()
                    .or_else(|| m["logo"]["url"].as_str())
                    .map(ToString::to_string),
                banner_url,
                downloads: m["downloadCount"].as_u64().unwrap_or(0),
                created: m["dateCreated"].as_str().unwrap_or("").chars().take(10).collect(),
                updated: m["dateModified"].as_str().unwrap_or("").chars().take(10).collect(),
                license: m["licenseType"].as_str().map(ToString::to_string),
                website_url: m["links"]["websiteUrl"].as_str().map(ToString::to_string),
                categories,
                game_versions,
                authors,
                gallery,
                versions,
            })
        }
        ProviderId::Modrinth => {
            let api = oneclient_common::constants::MODRINTH_API_URL;
            let proj_req = client.get(format!("{api}/v2/project/{project_id}")).send();
            let ver_req = client.get(format!("{api}/v2/project/{project_id}/version")).send();
            let mem_req = client.get(format!("{api}/v2/project/{project_id}/members")).send();

            let (proj_resp, ver_resp, mem_resp) = tokio::join!(proj_req, ver_req, mem_req);

            let p: serde_json::Value = proj_resp
                .map_err(|e| e.to_string())?
                .json()
                .await
                .map_err(|e| e.to_string())?;

            let raw_body = p["body"].as_str().unwrap_or("");
            let body_markdown = if raw_body.trim().is_empty() {
                p["description"].as_str().unwrap_or("").to_string()
            } else {
                normalize_markdown(raw_body)
            };

            let mut gallery = Vec::new();
            if let Some(arr) = p["gallery"].as_array() {
                for g in arr {
                    if let Some(url) = g["url"].as_str() {
                        gallery.push(GalleryImage {
                            url: url.to_string(),
                            thumbnail_url: g["url"].as_str().map(ToString::to_string),
                            title: g["title"].as_str().filter(|s| !s.is_empty()).map(ToString::to_string),
                            featured: g["featured"].as_bool().unwrap_or(false),
                        });
                    }
                }
            }

            let mut versions = Vec::new();
            if let Ok(vr) = ver_resp
                && let Ok(arr) = vr.json::<Vec<serde_json::Value>>().await
            {
                for v in arr {
                    let primary = v["files"]
                        .as_array()
                        .and_then(|fs| fs.iter().find(|f| f["primary"].as_bool().unwrap_or(false)).or_else(|| fs.first()));
                    versions.push(BedrockVersionFile {
                        version_id: v["id"].as_str().unwrap_or("").to_string(),
                        display_name: v["name"]
                            .as_str()
                            .or_else(|| v["version_number"].as_str())
                            .unwrap_or("Release")
                            .to_string(),
                        file_name: primary
                            .and_then(|f| f["filename"].as_str())
                            .unwrap_or("pack.zip")
                            .to_string(),
                        download_url: primary
                            .and_then(|f| f["url"].as_str())
                            .map(ToString::to_string),
                        file_size: primary.and_then(|f| f["size"].as_u64()).unwrap_or(0),
                        downloads: v["downloads"].as_u64().unwrap_or(0),
                        published: v["date_published"].as_str().unwrap_or("").chars().take(10).collect(),
                        game_versions: v["game_versions"]
                            .as_array()
                            .map(|a| a.iter().filter_map(|x| x.as_str().map(ToString::to_string)).collect())
                            .unwrap_or_default(),
                        loaders: v["loaders"]
                            .as_array()
                            .map(|a| a.iter().filter_map(|x| x.as_str().map(ToString::to_string)).collect())
                            .unwrap_or_default(),
                        release_type: v["version_type"].as_str().unwrap_or("release").to_string(),
                    });
                }
            }

            let mut authors = Vec::new();
            if let Ok(mr) = mem_resp
                && let Ok(arr) = mr.json::<Vec<serde_json::Value>>().await
            {
                for m in arr {
                    let user = &m["user"];
                    if let Some(name) = user["username"].as_str() {
                        authors.push(BedrockAuthor {
                            name: name.to_string(),
                            url: Some(format!("https://modrinth.com/user/{name}")),
                            avatar_url: user["avatar_url"].as_str().map(ToString::to_string),
                        });
                    }
                }
            }

            let slug = p["slug"].as_str().unwrap_or("").to_string();
            let ptype = p["project_type"].as_str().unwrap_or("mod");
            let banner_url = gallery
                .iter()
                .find(|g| g.featured)
                .or_else(|| gallery.first())
                .map(|g| g.url.clone());

            Ok(BedrockMarketDetail {
                provider: ProviderId::Modrinth,
                id: p["id"].as_str().unwrap_or(project_id).to_string(),
                name: p["title"].as_str().unwrap_or("Untitled").to_string(),
                slug: slug.clone(),
                summary: p["description"].as_str().unwrap_or("").to_string(),
                body_markdown,
                icon_url: p["icon_url"].as_str().filter(|s| !s.is_empty()).map(ToString::to_string),
                banner_url,
                downloads: p["downloads"].as_u64().unwrap_or(0),
                created: p["published"].as_str().unwrap_or("").chars().take(10).collect(),
                updated: p["updated"].as_str().unwrap_or("").chars().take(10).collect(),
                license: p["license"]["id"].as_str().or_else(|| p["license"]["name"].as_str()).map(ToString::to_string),
                website_url: (!slug.is_empty()).then(|| format!("https://modrinth.com/{ptype}/{slug}")),
                categories: p["categories"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|c| c.as_str().map(ToString::to_string)).collect())
                    .unwrap_or_default(),
                game_versions: p["game_versions"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|v| v.as_str().map(ToString::to_string)).collect())
                    .unwrap_or_default(),
                authors,
                gallery,
                versions,
            })
        }
        ProviderId::Local => Err("Local packages do not have remote marketplace details.".to_string()),
    }
}

pub async fn install_bedrock_market_file(
    provider: ProviderId,
    project_id: &str,
    version_id: Option<&str>,
    download_url: Option<&str>,
    file_name: Option<&str>,
    slug: &str,
    section_slug: &str,
) -> Result<String, String> {
    let client = market_client()?;
    let mut dl_url = download_url.map(ToString::to_string);
    let mut fname = file_name
        .map(ToString::to_string)
        .unwrap_or_else(|| format!("{slug}.mcaddon"));
    let mut resolved_vid = version_id.unwrap_or("latest").to_string();

    if dl_url.is_none() {
        match provider {
            ProviderId::CurseForge => {
                if let Some(fid) = version_id.and_then(|s| s.parse::<u64>().ok()) {
                    let api = format!(
                        "{}/mods/{project_id}/files/{fid}/download-url",
                        oneclient_common::constants::CURSEFORGE_API_URL
                    );
                    if let Ok(r) = client
                        .get(&api)
                        .header("x-api-key", oneclient_common::constants::CURSEFORGE_API_KEY)
                        .send()
                        .await
                        && let Ok(v) = r.json::<serde_json::Value>().await
                    {
                        dl_url = v["data"].as_str().map(ToString::to_string);
                    }
                    if dl_url.is_none() {
                        let p1 = fid / 1000;
                        let p2 = fid % 1000;
                        let enc = fname
                            .replace('%', "%25")
                            .replace(' ', "%20")
                            .replace('#', "%23");
                        dl_url = Some(format!("https://edge.forgecdn.net/files/{p1}/{p2}/{enc}"));
                    }
                }
            }
            ProviderId::Modrinth => {
                let api = if let Some(vid) = version_id {
                    format!("{}/v2/version/{vid}", oneclient_common::constants::MODRINTH_API_URL)
                } else {
                    format!(
                        "{}/v2/project/{project_id}/version",
                        oneclient_common::constants::MODRINTH_API_URL
                    )
                };
                if let Ok(r) = client.get(&api).send().await
                    && let Ok(v) = r.json::<serde_json::Value>().await
                {
                    let ver_obj = if v.is_array() {
                        v.as_array().and_then(|a| a.first()).cloned()
                    } else {
                        Some(v)
                    };
                    if let Some(ver) = ver_obj {
                        if let Some(vid) = ver["id"].as_str() {
                            resolved_vid = vid.to_string();
                        }
                        if let Some(file) = ver["files"]
                            .as_array()
                            .and_then(|fs| fs.iter().find(|f| f["primary"].as_bool().unwrap_or(false)).or_else(|| fs.first()))
                        {
                            dl_url = file["url"].as_str().map(ToString::to_string);
                            if let Some(n) = file["filename"].as_str() {
                                fname = n.to_string();
                            }
                        }
                    }
                }
            }
            ProviderId::Local => {}
        }
    }

    let url = dl_url.ok_or_else(|| {
        "Creator disabled direct CDN download for this item. Opening website instead.".to_string()
    })?;

    if !fname.contains('.') {
        fname = match section_slug {
            "world" => format!("{fname}.mcworld"),
            "texture" | "shader" | "skin" => format!("{fname}.mcpack"),
            _ => format!("{fname}.mcaddon"),
        };
    }

    let resp = client.get(&url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("Download failed (HTTP {})", resp.status()));
    }
    let bytes = resp.bytes().await.map_err(|e| e.to_string())?;

    let ext = Path::new(&fname)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let (msg, dest_path) = if matches!(ext.as_str(), "mcpack" | "mcaddon" | "mcworld" | "zip") {
        let tmp_file = std::env::temp_dir().join(&fname);
        std::fs::write(&tmp_file, &bytes).map_err(|e| e.to_string())?;
        let base = com_mojang_dir().or_else(ensure_default_com_mojang_dir);
        let stem = Path::new(&fname)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(slug);
        let expected_dest = base
            .as_ref()
            .map(|b| match ext.as_str() {
                "mcworld" => b.join("minecraftWorlds").join(stem),
                "mcpack" => b.join("resource_packs").join(stem),
                _ => b.join("behavior_packs").join(stem),
            })
            .unwrap_or_default();
        let res = import_bedrock_package(&tmp_file).await;
        let _ = std::fs::remove_file(&tmp_file);
        (res?, expected_dest)
    } else {
        // Non-zip Geyser / Java server plugins or standalone binaries saved in bedrock plugins folder
        let dir = bedrock_root()?.join("addons_downloads");
        let _ = std::fs::create_dir_all(&dir);
        let dest = dir.join(&fname);
        std::fs::write(&dest, &bytes).map_err(|e| e.to_string())?;
        (format!("Downloaded {fname} into Bedrock addons folder!"), dest)
    };

    let mut records = load_market_install_records();
    records.retain(|r| !(r.provider == provider && r.project_id == project_id));
    records.push(BedrockInstallRecord {
        provider,
        project_id: project_id.to_string(),
        version_id: resolved_vid,
        dest_path: dest_path.to_string_lossy().to_string(),
    });
    save_market_install_records(&records);

    Ok(msg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_gdk_release_and_preview_mirrors_without_duplicates() {
        let raw = r#"{
            "release": {
                "1.26.65.1": ["http://assets1.example/a.msixvc", "http://assets2.example/a.msixvc", "http://assets1.example/a.msixvc"]
            },
            "preview": {
                "1.27.0.20": ["http://assets1.example/p.msixvc"]
            }
        }"#;
        assert_eq!(
            resolve_gdk_from_json(raw, "1.26.65.1"),
            vec![
                "http://assets1.example/a.msixvc".to_string(),
                "http://assets2.example/a.msixvc".to_string()
            ]
        );
        assert_eq!(
            resolve_gdk_from_json(raw, "1.27.0.20"),
            vec!["http://assets1.example/p.msixvc".to_string()]
        );
        assert!(resolve_gdk_from_json(raw, "1.21.92.1").is_empty());
    }

    #[test]
    fn parses_gdk_catalog_with_releases_before_previews_sorted_newest_first() {
        let raw = r#"{
            "release": {
                "1.21.120.4": ["http://a/120.msixvc"],
                "1.26.65.1": ["http://a/65.msixvc"]
            },
            "preview": {
                "1.27.0.20": ["http://a/27.msixvc"]
            }
        }"#;
        let parsed = parse_gdk_versions_json(raw, &[String::from("1.21.120.4")]);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].version, "1.26.65.1");
        assert_eq!(parsed[0].channel, "GDK Release");
        assert!(!parsed[0].installed);
        assert_eq!(parsed[1].version, "1.21.120.4");
        assert!(parsed[1].installed);
        assert_eq!(parsed[2].version, "1.27.0.20");
        assert_eq!(parsed[2].channel, "GDK Preview");
    }

    #[test]
    fn flarial_aliases_only_strip_zero_or_one_revision() {
        assert_eq!(
            flarial_version_aliases("1.26.63.1"),
            vec!["1.26.63.1".to_string(), "1.26.63".to_string()]
        );
        assert_eq!(
            flarial_version_aliases("1.26.60.5"),
            vec!["1.26.60.5".to_string()]
        );
    }

    #[test]
    fn validates_xodus_keyring_ron_and_rejects_html() {
        let dir = std::env::temp_dir().join(format!("bedrock_keyring_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let good = dir.join("good.ron");
        std::fs::write(&good, "{\n  (service: \"Xodus Service\", user: \"user-tokens\"): {}\n}").unwrap();
        assert!(is_valid_xodus_keyring(&good));

        let html = dir.join("html.ron");
        std::fs::write(&html, "<!DOCTYPE html><html>404</html>").unwrap();
        assert!(!is_valid_xodus_keyring(&html));

        let empty = dir.join("empty.ron");
        std::fs::write(&empty, "").unwrap();
        assert!(!is_valid_xodus_keyring(&empty));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_wine_prefix_initialization_and_valid_exe_size() {
        let dir = std::env::temp_dir().join(format!("bedrock_prefix_test_{}", std::process::id()));
        let sys32 = dir.join("drive_c/windows/system32");
        std::fs::create_dir_all(&sys32).unwrap();
        assert!(!wine_prefix_initialized(&dir));
        std::fs::write(dir.join("system.reg"), "WINE REGISTRY").unwrap();
        assert!(wine_prefix_initialized(&dir));

        let tiny = dir.join("tiny.exe");
        std::fs::write(&tiny, b"MZ").unwrap();
        assert!(!is_valid_exe_file(&tiny));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn checks_winrt_and_gameinput_registry_completeness() {
        assert!(!winrt_registry_is_complete("WINE REGISTRY Version 2\n"));
        let full = r#"
[Software\\Microsoft\\WindowsRuntime\\ActivatableClassId\\Microsoft.Windows.Storage.Pickers.FileOpenPicker]
"DllPath"="mcwinrt.dll"
[Software\\Microsoft\\WindowsRuntime\\ActivatableClassId\\Microsoft.Windows.Storage.Pickers.FileSavePicker]
[Software\\Microsoft\\WindowsRuntime\\ActivatableClassId\\Windows.ApplicationModel.DataTransfer.DataTransferManager]
[Software\\Microsoft\\WindowsRuntime\\ActivatableClassId\\Windows.UI.Text.Core.CoreTextServicesManager]
[Software\\Microsoft\\WindowsRuntime\\ActivatableClassId\\Windows.UI.ViewManagement.Core.CoreInputView]
[Software\\Microsoft\\WindowsRuntime\\ActivatableClassId\\Windows.Security.Credentials.PasswordVault]
"DllPath"="gala_vault.dll"
[Software\\Microsoft\\WindowsRuntime\\ActivatableClassId\\Windows.ApplicationModel.Core.CoreApplication]
[Software\\Microsoft\\WindowsRuntime\\ActivatableClassId\\Windows.UI.Core.CoreWindow]
[Software\\Microsoft\\WindowsRuntime\\ActivatableClassId\\Windows.Storage.Streams.InMemoryRandomAccessStream]
[Software\\Microsoft\\WindowsRuntime\\ActivatableClassId\\Windows.Data.Json.JsonArray]
[Software\\Classes\\CLSID\\{B773D0F8-01F8-41E7-9F23-6871DA0AACFF}]
[Software\\Classes\\CLSID\\{6F64F9F3-42D4-4D3B-90D5-1FAFECB8D53B}\\InProcServer32]
@="C:\\windows\\system32\\GameInputRedist.dll"
"#;
        assert!(winrt_registry_is_complete(full));
    }

    #[test]
    fn round_trips_bedrock_options_txt_preserving_unknown_keys() {
        let raw = "gfx_fullscreen:1\ngfx_vsync:0\ngfx_max_framerate:144\ngfx_viewdistance:320\ngfx_field_of_view:85.0\ngfx_msaa:2\nmp_username:YughX\n";
        let (opts, extras) = parse_bedrock_options_txt(raw);
        assert!(opts.fullscreen);
        assert!(!opts.vsync);
        assert_eq!(opts.max_framerate, 144);
        assert_eq!(opts.render_distance_chunks, 20);
        assert_eq!(opts.fov, 85);
        assert_eq!(opts.msaa, 2);
        assert_eq!(extras, vec![("mp_username".to_string(), "YughX".to_string())]);

        let written = serialize_bedrock_options_txt(&opts, &extras);
        assert!(written.contains("gfx_fullscreen:1"));
        assert!(written.contains("gfx_viewdistance:20"));
        assert!(written.contains("mp_username:YughX"));
    }

    #[test]
    fn deserializes_legacy_bedrock_instance_without_new_fields() {
        let json = r#"{
            "id": "bedrock-1.26.65.1",
            "name": "1.26.65.1 Bedrock",
            "version": "1.26.65.1",
            "subtitle": "Minecraft Bedrock",
            "art_asset": "bedrock_banner.png"
        }"#;
        let inst: BedrockInstance = serde_json::from_str(json).unwrap();
        assert_eq!(inst.folder_mode, "Shared");
        assert!(inst.auto_update_tools);
        assert_eq!(inst.fps_cap, None);
    }

    #[test]
    fn runtime_detection_never_returns_wine_on_windows() {
        let rt = detect_wine_runtime();
        #[cfg(target_os = "windows")]
        {
            assert!(rt.detected);
            assert_eq!(rt.name, "Windows Native (DirectX)");
            assert!(rt.binary_path.is_empty());
        }
        #[cfg(not(target_os = "windows"))]
        {
            assert!(!rt.name.is_empty());
        }
    }

    #[test]
    fn patch_dll_replaces_rdata_reds_with_purple_without_touching_text() {
        let mut pe = vec![0u8; 0x600];
        pe[0..2].copy_from_slice(b"MZ");
        pe[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        pe[0x80..0x84].copy_from_slice(b"PE\0\0");
        pe[0x80 + 6..0x80 + 8].copy_from_slice(&2u16.to_le_bytes()); // 2 sections
        pe[0x80 + 20..0x80 + 22].copy_from_slice(&240u16.to_le_bytes());
        let sec = 0x80 + 24 + 240;
        // .text raw=0x200..0x400
        pe[sec..sec + 5].copy_from_slice(b".text");
        pe[sec + 16..sec + 20].copy_from_slice(&0x200u32.to_le_bytes());
        pe[sec + 20..sec + 24].copy_from_slice(&0x200u32.to_le_bytes());
        // .rdata raw=0x400..0x600
        let sec2 = sec + 40;
        pe[sec2..sec2 + 6].copy_from_slice(b".rdata");
        pe[sec2 + 16..sec2 + 20].copy_from_slice(&0x200u32.to_le_bytes());
        pe[sec2 + 20..sec2 + 24].copy_from_slice(&0x400u32.to_le_bytes());

        // Put identical float4 bytes in both .text and .rdata
        let red_f4: [u8; 16] = [
            0x00, 0x00, 0x80, 0x3f, 0xb8, 0x1e, 0x85, 0x3e, 0xb8, 0x1e, 0x85, 0x3e, 0x00, 0x00,
            0x80, 0x3f,
        ];
        pe[0x220..0x230].copy_from_slice(&red_f4);
        pe[0x420..0x430].copy_from_slice(&red_f4);
        let hex_block = b"\x00ff233a\x00ff2438\x00FE4443\x00";
        pe[0x450..0x450 + hex_block.len()].copy_from_slice(hex_block);

        let dir = std::env::temp_dir().join(format!("bedrock_dll_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let dll = dir.join("Gala.Bedrock.Client.dll");
        std::fs::write(&dll, &pe).unwrap();

        patch_gala_bedrock_client_dll(&dll);
        let out = std::fs::read(&dll).unwrap();

        // .text untouched, .rdata patched
        assert_eq!(&out[0x220..0x230], &red_f4);
        assert_ne!(&out[0x420..0x430], &red_f4);
        assert!(out[0x450..0x480].windows(6).any(|w| w == b"9333EA"));
        assert!(out[0x450..0x480].windows(6).any(|w| w == b"A855F7"));
        assert!(!out[0x450..0x480].windows(6).any(|w| w == b"ff233a"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn theme_patcher_updates_plain_string_clickgui_colors() {
        let dir = std::env::temp_dir().join(format!("bedrock_theme_test_{}", std::process::id()));
        let cfg_dir = dir.join("Config");
        std::fs::create_dir_all(&cfg_dir).unwrap();
        std::fs::write(dir.join(".gala-purple-glass-v2"), "2").unwrap();
        let cfg_path = cfg_dir.join("default.json");
        std::fs::write(
            &cfg_path,
            serde_json::json!({
                "ClickGUI": {
                    "keybind": "K",
                    "flariallogoCol": "FE4443",
                    "primary1Col": "ff233a",
                    "secondary6Col": "ff2438",
                    "modCardDisabledCol": "7d1820"
                }
            })
            .to_string(),
        )
        .unwrap();

        apply_gala_bedrock_client_theme_and_logo_dir(&dir);

        let updated: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&cfg_path).unwrap()).unwrap();
        let cg = updated.get("ClickGUI").unwrap();
        assert_eq!(cg.get("flariallogoCol").unwrap().as_str(), Some("A855F7"));
        assert_eq!(cg.get("primary1Col").unwrap().as_str(), Some("9333EA"));
        assert_eq!(cg.get("secondary6Col").unwrap().as_str(), Some("A855F7"));
        assert_eq!(cg.get("modCardDisabledCol").unwrap().as_str(), Some("3B1D5E"));
        assert!(dir.join(".gala-purple-glass-v3").is_file());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
