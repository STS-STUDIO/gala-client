use std::time::Duration;

use freya::query::{Query, QueryCapability, UseQuery, use_query};
use oneclient_core::LauncherError;
use oneclient_mc::{self as minecraft, PlayerProfileView};

const PROFILE_STALE: Duration = Duration::from_secs(30 * 60);
const PROFILE_CLEAN: Duration = Duration::from_secs(2 * 60 * 60);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FetchPlayerProfileQuery;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlayerProfileQueryKeys {
    pub uuid: String,
    pub access_token: Option<String>,
}

impl QueryCapability for FetchPlayerProfileQuery {
    type Ok = PlayerProfileView;
    type Err = LauncherError;
    type Keys = PlayerProfileQueryKeys;

    async fn run(&self, keys: &Self::Keys) -> Result<Self::Ok, Self::Err> {
        let access_token = keys.access_token.clone();

        let state = crate::launcher::state()?;
        let client = &state.services.requester;

        match minecraft::fetch_player_profile_view(client, &keys.uuid, access_token.as_deref())
            .await
        {
            Ok(profile) => Ok(profile),
            Err(err) => {
                // Offline / Gala Account fallback: resolve Mojang skin by active username
                let parsed_uuid = uuid::Uuid::parse_str(&keys.uuid).ok();
                let mut candidate_name = parsed_uuid
                    .filter(|u| !u.is_nil())
                    .and_then(|u| {
                        // Look up account name from auth store asynchronously below
                        Some(u)
                    });
                let mut username: Option<String> = None;
                if let Some(u) = candidate_name.take() {
                    if let Some(acc) = state.auth.get_account(u).await {
                        if !acc.username.trim().is_empty() {
                            username = Some(acc.username);
                        }
                    }
                }
                if username.is_none() {
                    if let Some(gala) = oneclient_polyplus::gala_account::load() {
                        if !gala.gala_username.trim().is_empty() {
                            username = Some(gala.gala_username);
                        }
                    }
                }
                if let Some(name) = username.as_deref() {
                    let mojang_url = format!(
                        "https://api.mojang.com/users/profiles/minecraft/{}",
                        name.trim()
                    );
                    if let Ok(resp) = client.http().get(&mojang_url).send().await
                        && resp.status().is_success()
                        && let Ok(val) = resp.json::<serde_json::Value>().await
                        && let Some(real_id) = val.get("id").and_then(|v| v.as_str())
                        && let Ok(profile) =
                            minecraft::fetch_player_profile_view(client, real_id, None).await
                    {
                        return Ok(profile);
                    }
                }
                if access_token.is_none()
                    && let Some(parsed_uuid) = parsed_uuid
                    && let Some(plus) = oneclient_polyplus::client()
                    && let Ok(resolved) = plus.resolve_players(&[parsed_uuid]).await
                    && let Some(hit) = resolved
                        .into_iter()
                        .find(|p| p.id == parsed_uuid && !p.username.trim().is_empty())
                {
                    return Ok(PlayerProfileView {
                        uuid: keys.uuid.clone(),
                        username: hit.username,
                        ..PlayerProfileView::default()
                    });
                }
                Err(err.into())
            }
        }
    }

    // TODO Cache
    // fn matches(&self, keys: &Self::Keys) -> bool {
    //     keys.uuid.as_deref().is_some_and(|id| !id.is_empty())
    // }
}

pub fn use_player_profile(
    uuid: impl Into<String>,
    access_token: Option<impl Into<String>>,
) -> UseQuery<FetchPlayerProfileQuery> {
    use_query(
        Query::new(
            PlayerProfileQueryKeys {
                uuid: uuid.into(),
                access_token: access_token.map(|s| s.into()),
            },
            FetchPlayerProfileQuery,
        )
        .stale_time(PROFILE_STALE)
        .clean_time(PROFILE_CLEAN),
    )
}
