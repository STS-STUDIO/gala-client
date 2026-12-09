// Modified by STS Studio - 2026
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::{PlusError, REQUEST_TIMEOUT, api, base_url};

const GALA_ACCOUNT_FILE: &str = "gala_account.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GalaAccountSession {
    pub token: String,
    pub gala_username: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub nexgems: i64,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub last_login_at: Option<i64>,
    #[serde(default)]
    pub devices: Vec<String>,
}

fn account_file() -> Option<PathBuf> {
    oneclient_common::paths::data_dir()
        .ok()
        .map(|d| d.join(GALA_ACCOUNT_FILE))
}

fn load_from(path: &std::path::Path) -> Option<GalaAccountSession> {
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn load() -> Option<GalaAccountSession> {
    let path = account_file()?;
    load_from(&path)
}

pub fn load_dev_channel() -> Option<GalaAccountSession> {
    let data = oneclient_common::paths::data_dir().ok()?;
    let org = data.parent()?;
    load_from(&org.join("Dev").join(GALA_ACCOUNT_FILE))
}

/// Deterministic UUID matching the Gala backend `galaUuidForSeed` algorithm.
pub fn synthetic_uuid(gala_username: &str) -> uuid::Uuid {
    use sha2::{Digest, Sha256};
    let seed = format!("gala-uuid:{}", gala_username.trim().to_ascii_lowercase());
    let mut bytes: [u8; 16] = Sha256::digest(seed.as_bytes())[..16]
        .try_into()
        .unwrap_or([0; 16]);
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    uuid::Uuid::from_bytes(bytes)
}

/// Virtual account representing the signed-in Gala Account for chat, friends, and party.
pub fn active_virtual_account() -> Option<oneclient_auth::MinecraftAccount> {
    let gala = load()?;
    Some(oneclient_auth::MinecraftAccount {
        id: synthetic_uuid(&gala.gala_username),
        username: gala.gala_username,
        access_token: gala.token,
        refresh_token: String::new(),
        expires: chrono::Utc::now() + chrono::Duration::days(30),
        kind: oneclient_auth::AccountKind::Offline,
        signed_out: false,
    })
}

pub fn save(session: &GalaAccountSession) -> Result<(), String> {
    let path = account_file().ok_or_else(|| "Could not resolve Gala data directory".to_string())?;
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let json = serde_json::to_string_pretty(session).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

pub fn clear() {
    if let Some(path) = account_file() {
        let _ = std::fs::remove_file(path);
    }
}

#[derive(Deserialize)]
struct SignInResponse {
    #[serde(default)]
    ok: bool,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    token: Option<String>,
    #[serde(default)]
    account: Option<serde_json::Value>,
}

fn session_from_account_json(token: String, acc: &serde_json::Value) -> GalaAccountSession {
    let mut devices: Vec<String> = acc
        .get("devices")
        .or_else(|| acc.get("sessions"))
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    item.as_str()
                        .map(ToOwned::to_owned)
                        .or_else(|| item.get("device").and_then(|d| d.as_str()).map(ToOwned::to_owned))
                        .or_else(|| item.get("name").and_then(|d| d.as_str()).map(ToOwned::to_owned))
                })
                .collect()
        })
        .unwrap_or_default();
    if devices.is_empty() {
        devices.push(format!("Gala Client • {}", std::env::consts::OS));
    }
    GalaAccountSession {
        token,
        gala_username: acc
            .get("galaUsername")
            .or_else(|| acc.get("username"))
            .and_then(|v| v.as_str())
            .unwrap_or("GalaUser")
            .to_string(),
        email: acc
            .get("email")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        nexgems: acc.get("nexgems").and_then(|v| v.as_i64()).unwrap_or(0),
        avatar_url: acc
            .get("avatarUrl")
            .or_else(|| acc.get("avatar"))
            .and_then(|v| v.as_str())
            .map(ToOwned::to_owned),
        last_login_at: acc.get("lastLoginAt").and_then(|v| v.as_i64()),
        devices,
    }
}

pub async fn sign_in_password(
    identifier: &str,
    password: &str,
) -> Result<GalaAccountSession, String> {
    let url = format!("{}/gala-account/signin", base_url());
    let resp = api::client()
        .map_err(|e| e.to_string())?
        .post(&url)
        .timeout(REQUEST_TIMEOUT)
        .json(&serde_json::json!({
            "identifier": identifier,
            "password": password,
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let body: SignInResponse = resp.json().await.map_err(|e| e.to_string())?;
    if !body.ok {
        return Err(body
            .error
            .unwrap_or_else(|| "Invalid Gala Account credentials.".to_string()));
    }
    let token = body.token.ok_or_else(|| "Missing auth token".to_string())?;
    let acc = body.account.unwrap_or(serde_json::Value::Null);
    let session = session_from_account_json(token, &acc);
    save(&session)?;
    Ok(session)
}

#[derive(Debug, Clone, Deserialize)]
pub struct BrowserAuthStart {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    #[serde(rename = "authUrl")]
    pub auth_url: String,
}

pub async fn start_browser_session() -> Result<BrowserAuthStart, String> {
    let url = format!("{}/gala-account/app-session/start", base_url());
    let resp = api::client()
        .map_err(|e| e.to_string())?
        .post(&url)
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("Failed to start browser sign-in ({})", resp.status()));
    }
    resp.json::<BrowserAuthStart>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn poll_browser_session(session_id: &str) -> Result<Option<GalaAccountSession>, String> {
    let url = format!("{}/gala-account/app-session/{session_id}", base_url());
    let resp = api::client()
        .map_err(|e| e.to_string())?
        .get(&url)
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err("Sign-in session expired. Please try again.".to_string());
    }
    let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    if val.get("status").and_then(|s| s.as_str()) == Some("completed") {
        let token = val
            .get("token")
            .and_then(|t| t.as_str())
            .ok_or_else(|| "Missing token".to_string())?
            .to_string();
        let acc = val.get("account").cloned().unwrap_or(serde_json::Value::Null);
        let session = session_from_account_json(token, &acc);
        save(&session)?;
        return Ok(Some(session));
    }
    Ok(None)
}

pub async fn refresh_me() -> Result<Option<GalaAccountSession>, PlusError> {
    let Some(current) = load() else {
        return Ok(None);
    };
    let url = format!("{}/gala-account/me", base_url());
    let resp = api::client()?
        .get(&url)
        .timeout(REQUEST_TIMEOUT)
        .bearer_auth(&current.token)
        .send()
        .await?;
    if !resp.status().is_success() {
        return Ok(Some(current));
    }
    if let Ok(val) = resp.json::<serde_json::Value>().await
        && let Some(acc) = val.get("account")
    {
        let updated = session_from_account_json(current.token, acc);
        let _ = save(&updated);
        return Ok(Some(updated));
    }
    Ok(Some(current))
}

pub async fn report_playtime(cluster: &str, seconds: u64) {
    let Some(session) = load() else {
        return;
    };
    if seconds == 0 {
        return;
    }
    let url = format!("{}/gala-account/playtime", base_url());
    if let Ok(client) = api::client() {
        let _ = client
            .post(&url)
            .timeout(REQUEST_TIMEOUT)
            .bearer_auth(&session.token)
            .json(&serde_json::json!({
                "cluster": cluster,
                "seconds": seconds,
            }))
            .send()
            .await;
    }
}

pub async fn report_log(cluster: &str, log_url: &str) {
    let Some(session) = load() else {
        return;
    };
    let url = format!("{}/gala-account/logs", base_url());
    if let Ok(client) = api::client() {
        let _ = client
            .post(&url)
            .timeout(REQUEST_TIMEOUT)
            .bearer_auth(&session.token)
            .json(&serde_json::json!({
                "cluster": cluster,
                "url": log_url,
            }))
            .send()
            .await;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NexGemsTier {
    pub slug: &'static str,
    pub title: &'static str,
    pub amount: u64,
    pub price: &'static str,
    pub badge: Option<&'static str>,
}

pub const NEXGEMS_TIERS: [NexGemsTier; 7] = [
    NexGemsTier {
        slug: "gems_100",
        title: "100 NexGems",
        amount: 100,
        price: "$0.99",
        badge: None,
    },
    NexGemsTier {
        slug: "gems_300",
        title: "300 NexGems",
        amount: 300,
        price: "$2.99",
        badge: None,
    },
    NexGemsTier {
        slug: "gems_500",
        title: "500 NexGems",
        amount: 500,
        price: "$3.99",
        badge: None,
    },
    NexGemsTier {
        slug: "gems_1200",
        title: "1,200 NexGems",
        amount: 1200,
        price: "$9.99",
        badge: Some("POPULAR"),
    },
    NexGemsTier {
        slug: "gems_2600",
        title: "2,600 NexGems",
        amount: 2600,
        price: "$19.99",
        badge: None,
    },
    NexGemsTier {
        slug: "gems_7000",
        title: "7,000 NexGems",
        amount: 7000,
        price: "$49.99",
        badge: None,
    },
    NexGemsTier {
        slug: "gems_15000",
        title: "15,000 NexGems",
        amount: 15000,
        price: "$99.99",
        badge: Some("BEST VALUE"),
    },
];

#[derive(Debug, Clone)]
pub enum NexGemsPurchaseError {
    NotSignedIn,
    InsufficientNexGems { message: String },
    Failed(String),
}

impl std::fmt::Display for NexGemsPurchaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotSignedIn => write!(f, "Sign in with your Gala Account to use NexGems."),
            Self::InsufficientNexGems { message } | Self::Failed(message) => {
                write!(f, "{message}")
            }
        }
    }
}

pub async fn create_paynow_checkout(slug: &str) -> Result<String, String> {
    let session = load().ok_or_else(|| "Sign in with your Gala Account first.".to_string())?;
    let url = format!("{}/paynow/create-checkout", base_url());
    let resp = api::client()
        .map_err(|e| e.to_string())?
        .post(&url)
        .timeout(REQUEST_TIMEOUT)
        .bearer_auth(&session.token)
        .header("X-Gala-Token", &session.token)
        .header("X-Gala-User", &session.gala_username)
        .json(&serde_json::json!({
            "slug": slug,
            "galaAccountCheckout": true,
            "galaUsername": session.gala_username,
            "username": session.gala_username,
            "email": session.email,
            "accountId": session.gala_username,
            "return_url": "https://galaclient.com/store?checkout=success",
            "cancel_url": "https://galaclient.com/store?checkout=cancel",
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let status = resp.status();
    let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    if !status.is_success() || val.get("ok").and_then(|v| v.as_bool()) == Some(false) {
        let msg = val
            .get("error")
            .and_then(|e| e.as_str())
            .unwrap_or("Failed to start PayNow checkout.");
        return Err(msg.to_string());
    }

    val.get("url")
        .or_else(|| val.get("checkoutUrl"))
        .and_then(|v| v.as_str())
        .map(ToString::to_string)
        .ok_or_else(|| "Checkout URL missing from server response.".to_string())
}

pub async fn buy_cosmetics_with_nexgems(
    items: &[(i32, Option<u64>, String)],
    label: &str,
) -> Result<String, NexGemsPurchaseError> {
    let session = load().ok_or(NexGemsPurchaseError::NotSignedIn)?;
    if items.is_empty() {
        return Err(NexGemsPurchaseError::Failed("Nothing selected to purchase.".into()));
    }
    let payload_items: Vec<serde_json::Value> = items
        .iter()
        .map(|(id, gems, name)| {
            serde_json::json!({
                "variantId": id,
                "itemId": id,
                "priceGems": gems.unwrap_or(500),
                "name": name,
            })
        })
        .collect();
    let url = format!("{}/store/buy-item", base_url());
    send_nexgems_purchase(
        &session,
        &url,
        serde_json::json!({
            "items": payload_items,
            "name": label,
        }),
    )
    .await
}

pub async fn buy_bundle_with_nexgems(
    bundle_id: i32,
    variant_ids: &[i32],
    price_gems: Option<u64>,
    name: &str,
) -> Result<String, NexGemsPurchaseError> {
    let session = load().ok_or(NexGemsPurchaseError::NotSignedIn)?;
    let url = format!("{}/store/buy-bundle", base_url());
    send_nexgems_purchase(
        &session,
        &url,
        serde_json::json!({
            "bundleId": bundle_id,
            "variantIds": variant_ids,
            "priceGems": price_gems.unwrap_or(1000),
            "name": name,
        }),
    )
    .await
}

async fn send_nexgems_purchase(
    session: &GalaAccountSession,
    url: &str,
    body: serde_json::Value,
) -> Result<String, NexGemsPurchaseError> {
    let edition = if api::is_bedrock_wardrobe() {
        "bedrock"
    } else {
        "java"
    };
    let mut req = api::client()
        .map_err(|e| NexGemsPurchaseError::Failed(e.to_string()))?
        .post(url)
        .timeout(REQUEST_TIMEOUT)
        .bearer_auth(&session.token)
        .header("X-Gala-Token", &session.token)
        .header("X-Gala-User", &session.gala_username)
        .header("X-Gala-Edition", edition);
    if oneclient_common::paths::is_dev_channel() {
        let ch = if api::is_bedrock_wardrobe() {
            "bedrock-dev"
        } else {
            "gala-dev"
        };
        req = req.header("X-Gala-Channel", ch);
    }
    let resp = req
        .json(&body)
        .send()
        .await
        .map_err(|e| NexGemsPurchaseError::Failed(e.to_string()))?;

    let status = resp.status();
    let val: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| NexGemsPurchaseError::Failed(e.to_string()))?;

    let ok = status.is_success()
        && val.get("ok").and_then(|v| v.as_bool()).unwrap_or(true)
        && val.get("success").and_then(|v| v.as_bool()).unwrap_or(true);

    if !ok {
        let msg = val
            .get("error")
            .or_else(|| val.get("message"))
            .and_then(|v| v.as_str())
            .unwrap_or("Purchase failed.")
            .to_string();
        if msg.to_ascii_lowercase().contains("insufficient nexgems") {
            return Err(NexGemsPurchaseError::InsufficientNexGems { message: msg });
        }
        return Err(NexGemsPurchaseError::Failed(msg));
    }

    let _ = refresh_me().await;
    Ok(val
        .get("message")
        .and_then(|v| v.as_str())
        .unwrap_or("Purchased with NexGems!")
        .to_string())
}

/// Checks whether a specific Gala Account session is authorized for Gala Client (Dev).
pub async fn check_dev_access_for_session(session: &GalaAccountSession) -> DevAccessResult {
    if session.token.trim().is_empty() {
        return DevAccessResult::Unauthenticated;
    }
    let client = match api::client() {
        Ok(c) => c,
        Err(err) => return DevAccessResult::NetworkError(err.to_string()),
    };
    let url = format!("{}/gala-account/dev-access", base_url());
    let resp = match client
        .get(&url)
        .timeout(REQUEST_TIMEOUT)
        .bearer_auth(&session.token)
        .header("X-Gala-Token", &session.token)
        .send()
        .await
    {
        Ok(r) => r,
        Err(err) => return DevAccessResult::NetworkError(err.to_string()),
    };
    let status = resp.status();
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return DevAccessResult::Unauthenticated;
    }
    let body: serde_json::Value = resp.json().await.unwrap_or(serde_json::Value::Null);
    if status == reqwest::StatusCode::FORBIDDEN {
        let message = body
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("Gala Client (Dev) is restricted to Gala Client developers.")
            .to_string();
        return DevAccessResult::Forbidden {
            username: Some(session.gala_username.clone()),
            message,
        };
    }
    if status.is_success() && body.get("authorized").and_then(|v| v.as_bool()) == Some(true) {
        let updated = body
            .get("account")
            .map(|acc| session_from_account_json(session.token.clone(), acc))
            .unwrap_or_else(|| session.clone());
        return DevAccessResult::Authorized(updated);
    }
    DevAccessResult::NetworkError(format!("Unexpected dev-access response status: {status}"))
}

/// Sends a structured crash report directly to Gala's crash pipeline.
pub async fn report_crash(
    username: &str,
    uuid: &str,
    version: &str,
    exit_code: i32,
    logs: &str,
) {
    let Ok(client) = api::client() else { return };
    let session = load();
    let gala_user = session
        .as_ref()
        .map(|s| s.gala_username.as_str())
        .filter(|s| !s.is_empty());
    let payload = serde_json::json!({
        "username": if username.trim().is_empty() { gala_user.unwrap_or("Player") } else { username.trim() },
        "uuid": uuid,
        "email": session.as_ref().map(|s| s.email.as_str()).unwrap_or(""),
        "version": version,
        "nexusClient": true,
        "launcherVersion": env!("CARGO_PKG_VERSION"),
        "os": std::env::consts::OS,
        "exitCode": exit_code,
        "logs": logs.chars().take(50_000).collect::<String>(),
    });
    let mut req = client
        .post(oneclient_common::constants::CRASH_UPLOAD_URL)
        .timeout(std::time::Duration::from_secs(10))
        .json(&payload);
    if let Some(s) = &session {
        req = req
            .bearer_auth(&s.token)
            .header("X-Gala-Token", &s.token)
            .header("X-Gala-User", &s.gala_username);
    }
    let _ = req.send().await;
}

#[derive(Debug, Clone)]
pub enum DevAccessResult {
    Authorized(GalaAccountSession),
    Forbidden {
        username: Option<String>,
        message: String,
    },
    Unauthenticated,
    NetworkError(String),
}

pub async fn check_dev_access() -> DevAccessResult {
    let Some(session) = load() else {
        return DevAccessResult::Unauthenticated;
    };
    let url = format!("{}/gala-account/dev-access", base_url());
    let client = match api::client() {
        Ok(c) => c,
        Err(e) => return DevAccessResult::NetworkError(e.to_string()),
    };
    let resp = match client
        .get(&url)
        .timeout(REQUEST_TIMEOUT)
        .bearer_auth(&session.token)
        .header("X-Gala-Token", &session.token)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => return DevAccessResult::NetworkError(e.to_string()),
    };
    let status = resp.status();
    let val = resp.json::<serde_json::Value>().await.ok();
    if status == reqwest::StatusCode::UNAUTHORIZED {
        let _ = clear();
        return DevAccessResult::Unauthenticated;
    }
    if status == reqwest::StatusCode::FORBIDDEN {
        let msg = val
            .as_ref()
            .and_then(|v| v.get("error").and_then(|e| e.as_str()))
            .unwrap_or("Gala Client (Dev) is restricted to Gala Client developers.")
            .to_string();
        return DevAccessResult::Forbidden {
            username: Some(session.gala_username),
            message: msg,
        };
    }
    if !status.is_success() {
        return DevAccessResult::NetworkError(format!("Server returned HTTP {status}"));
    }
    if val
        .as_ref()
        .and_then(|v| v.get("authorized").and_then(|a| a.as_bool()))
        == Some(true)
    {
        let updated = val
            .as_ref()
            .and_then(|v| v.get("account"))
            .map(|acc| {
                let s = session_from_account_json(session.token.clone(), acc);
                let _ = save(&s);
                s
            })
            .unwrap_or(session);
        return DevAccessResult::Authorized(updated);
    }
    DevAccessResult::Forbidden {
        username: Some(session.gala_username),
        message: "Developer verification did not pass.".to_string(),
    }
}
