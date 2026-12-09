// Added by STS Studio - 2026
use serde::{Deserialize, Serialize};

use crate::{PlusError, REQUEST_TIMEOUT, api};

pub const BEACON_STATUS_URL: &str = "https://galaclient.com/api/beacon/status";
pub const BEACON_QUEUE_URL: &str = "https://galaclient.com/beacon/queue";
pub const BEACON_VERIFY_URL: &str = "https://galaclient.com/api/queue/verify";
pub const BEACON_PORTAL_URL: &str = "https://galaclient.com/beacon";
pub const BEACON_STORE_URL: &str = "https://galaclient.com/api/beacon/go?coupon=NEXUS20";
pub const BEACON_REWARD_CLAIM_URL: &str = "https://galaclient.com/api/beacon/claim-reward";
pub const BEACON_PROMO_CODE: &str = "NEXUS20";

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BeaconSpecs {
    pub ram: String,
    pub cpu: String,
    pub disk: String,
    pub network: String,
    pub partner: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BeaconOffer {
    #[serde(rename = "bonusNexgems")]
    pub bonus_nexgems: i64,
    #[serde(rename = "promoCode")]
    pub promo_code: String,
    #[serde(rename = "discountPercent")]
    pub discount_percent: u8,
    pub headline: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BeaconStatus {
    pub enabled: bool,
    pub status: String,
    pub title: String,
    pub message: String,
    pub pool: String,
    pub node: String,
    pub promo: String,
    #[serde(rename = "serverStatus")]
    pub server_status: String,
    pub specs: BeaconSpecs,
    #[serde(rename = "partnerUrl")]
    pub partner_url: String,
    #[serde(rename = "portalUrl")]
    pub portal_url: String,
    #[serde(rename = "queueUrl")]
    pub queue_url: String,
    pub offer: BeaconOffer,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BeaconVerifyRequest {
    pub code: String,
    pub server_name: Option<String>,
    pub subdomain: Option<String>,
    pub software: Option<String>,
    pub version: Option<String>,
    pub crossplay: bool,
    pub gala_username: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BeaconVerifyResponse {
    pub ok: bool,
    pub message: Option<String>,
    pub error: Option<String>,
    #[serde(rename = "serverIp")]
    pub server_ip: Option<String>,
    #[serde(rename = "assignedHost")]
    pub assigned_host: Option<String>,
    pub subdomain: Option<String>,
    pub software: Option<String>,
    pub version: Option<String>,
    pub crossplay: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BeaconRewardClaimResponse {
    pub ok: bool,
    pub status: Option<String>,
    pub credited: Option<i64>,
    pub new_balance: Option<i64>,
    pub order_id: Option<String>,
    pub plan: Option<String>,
    pub message: Option<String>,
    pub error: Option<String>,
}

pub fn normalize_subdomain(raw: &str) -> String {
    let filtered: String = raw
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .take(28)
        .collect();
    filtered.trim_matches('-').to_string()
}

pub fn beacon_go_url(plan: Option<&str>, gala_username: Option<&str>) -> String {
    let mut url = format!("{BEACON_STORE_URL}");
    if let Some(p) = plan.map(str::trim).filter(|s| !s.is_empty()) {
        url.push_str("&plan=");
        url.push_str(p);
    }
    if let Some(u) = gala_username.map(str::trim).filter(|s| !s.is_empty()) {
        url.push_str("&user=");
        url.push_str(u);
    }
    url
}

pub fn normalize_queue_code(raw: &str) -> Result<String, String> {
    let digits: String = raw.trim().chars().filter(|c| !c.is_whitespace()).collect();
    if digits.len() == 5 && digits.bytes().all(|b| b.is_ascii_digit()) {
        Ok(digits)
    } else {
        Err("Enter the 5-digit OTP code from galaclient.com/beacon/queue.".to_string())
    }
}

pub async fn fetch_beacon_status() -> Result<BeaconStatus, PlusError> {
    let response = api::client()?
        .get(BEACON_STATUS_URL)
        .timeout(REQUEST_TIMEOUT)
        .header("Accept", "application/json")
        .send()
        .await?;
    if !response.status().is_success() {
        return Err(PlusError::Api {
            status: response.status().as_u16(),
            body: response.text().await.unwrap_or_default(),
        });
    }
    Ok(response.json::<BeaconStatus>().await?)
}

pub async fn verify_queue_launch(req: BeaconVerifyRequest) -> Result<BeaconVerifyResponse, PlusError> {
    let code = match normalize_queue_code(&req.code) {
        Ok(valid) => valid,
        Err(msg) => {
            return Ok(BeaconVerifyResponse {
                ok: false,
                error: Some(msg),
                ..Default::default()
            });
        }
    };

    let sub = req
        .subdomain
        .as_deref()
        .map(normalize_subdomain)
        .filter(|s| s.len() >= 2);
    let body = BeaconVerifyRequest {
        code,
        subdomain: sub,
        ..req
    };

    let response = api::client()?
        .post(BEACON_VERIFY_URL)
        .timeout(REQUEST_TIMEOUT)
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .await?;

    let status = response.status();
    let text = response.text().await.unwrap_or_default();
    if let Ok(parsed) = serde_json::from_str::<BeaconVerifyResponse>(&text) {
        return Ok(parsed);
    }
    if status.is_success() {
        return Ok(BeaconVerifyResponse {
            ok: true,
            message: Some("Queue code verified.".to_string()),
            ..Default::default()
        });
    }
    Err(PlusError::Api {
        status: status.as_u16(),
        body: text,
    })
}

pub async fn verify_queue_code(raw_code: &str) -> Result<BeaconVerifyResponse, PlusError> {
    verify_queue_launch(BeaconVerifyRequest {
        code: raw_code.to_string(),
        crossplay: true,
        ..Default::default()
    })
    .await
}

pub async fn claim_beacon_reward(
    gala_token: &str,
    order_id: Option<&str>,
    beacon_username: Option<&str>,
) -> Result<BeaconRewardClaimResponse, PlusError> {
    let response = api::client()?
        .post(BEACON_REWARD_CLAIM_URL)
        .timeout(REQUEST_TIMEOUT)
        .header("Accept", "application/json")
        .header("X-Gala-Token", gala_token)
        .json(&serde_json::json!({
            "order_id": order_id.map(str::trim).filter(|s| !s.is_empty()),
            "beacon_username": beacon_username.map(str::trim).filter(|s| !s.is_empty()),
        }))
        .send()
        .await?;

    let status = response.status();
    let text = response.text().await.unwrap_or_default();
    if let Ok(parsed) = serde_json::from_str::<BeaconRewardClaimResponse>(&text) {
        return Ok(parsed);
    }
    Err(PlusError::Api {
        status: status.as_u16(),
        body: text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_code_requires_five_ascii_digits() {
        assert_eq!(normalize_queue_code("12345").as_deref(), Ok("12345"));
        assert_eq!(normalize_queue_code(" 9 0 4 2 1 ").as_deref(), Ok("90421"));
        assert!(normalize_queue_code("").is_err());
        assert!(normalize_queue_code("1234").is_err());
        assert!(normalize_queue_code("123456").is_err());
        assert!(normalize_queue_code("12ab5").is_err());
    }

    #[test]
    fn normalizes_subdomain_and_go_urls() {
        assert_eq!(normalize_subdomain(" My Cool SMP! "), "my-cool-smp");
        assert_eq!(normalize_subdomain("---"), "");
        assert_eq!(
            beacon_go_url(Some("plus"), Some("YughX")),
            "https://galaclient.com/api/beacon/go?coupon=NEXUS20&plan=plus&user=YughX"
        );
    }

    #[test]
    fn parses_beacon_status_and_verify_payloads() {
        let status_json = r#"{"enabled":true,"status":"ready","title":"Beacon Cloud Pilot Ready","message":"Free 24/7 Cloud Servers","pool":"nx-pool-01","node":"EU London","promo":"NEXUS20","serverStatus":"offline","specs":{"ram":"4 GB DDR5","cpu":"2 AMD EPYC vCPUs","disk":"25 GB NVMe SSD","network":"1 Gbps Anti-DDoS","partner":"Beacon Hosting"},"partnerUrl":"https://galaclient.com/api/beacon/go","portalUrl":"https://galaclient.com/beacon","queueUrl":"https://galaclient.com/beacon/queue","offer":{"bonusNexgems":1000,"promoCode":"NEXUS20","discountPercent":20,"headline":"Buy Any Server Plan -> Get 1,000 FREE NexGems + 20% Off","note":"Enter username"}}"#;
        let status: BeaconStatus = serde_json::from_str(status_json).unwrap();
        assert!(status.enabled);
        assert_eq!(status.server_status, "offline");
        assert_eq!(status.specs.ram, "4 GB DDR5");
        assert_eq!(status.offer.bonus_nexgems, 1000);

        let ok_json = r#"{"ok":true,"message":"Server starting!","serverIp":"srv-beacon-1.galaclient.com:25565","assignedHost":"smp.galaclient.com","software":"Paper","version":"1.21.4","crossplay":true}"#;
        let verified: BeaconVerifyResponse = serde_json::from_str(ok_json).unwrap();
        assert!(verified.ok);
        assert_eq!(verified.server_ip.as_deref(), Some("srv-beacon-1.galaclient.com:25565"));
        assert_eq!(verified.assigned_host.as_deref(), Some("smp.galaclient.com"));

        let err_json = r#"{"ok":false,"error":"Invalid queue code."}"#;
        let rejected: BeaconVerifyResponse = serde_json::from_str(err_json).unwrap();
        assert!(!rejected.ok);
        assert_eq!(rejected.error.as_deref(), Some("Invalid queue code."));

        let reward_json = r#"{"ok":true,"status":"claimed","credited":1000,"new_balance":1113,"plan":"Plus SMP"}"#;
        let claimed: BeaconRewardClaimResponse = serde_json::from_str(reward_json).unwrap();
        assert!(claimed.ok);
        assert_eq!(claimed.credited, Some(1000));
    }
}
