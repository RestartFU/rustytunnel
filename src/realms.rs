use crate::{
    auth::{REALMS, XboxSession, XboxToken},
    protocol::CURRENT_VERSION,
};
use anyhow::{Context, Result, bail, ensure};
use reqwest::{Client, Response, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;
use tokio::{sync::Mutex, time::sleep};
const BASE: &str = "https://bedrock.frontendlegacy.realms.minecraft-services.net";
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Player {
    pub uuid: String,
    #[serde(alias = "Name")]
    pub name: String,
    pub operator: bool,
    pub accepted: bool,
    pub online: bool,
    pub permission: String,
}
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Realm {
    pub id: u64,
    pub name: String,
    pub owner: String,
    #[serde(rename = "ownerUUID")]
    pub owner_uuid: String,
    pub motd: String,
    pub state: String,
    pub expired: bool,
    pub players: Vec<Player>,
    pub max_players: usize,
    pub member: bool,
    #[serde(flatten)]
    pub properties: serde_json::Map<String, Value>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorySettings {
    pub autostories: bool,
    pub coordinates: bool,
    pub notifications: bool,
    pub player_opt_in: String,
    pub realm_opt_in: String,
    pub timeline: bool,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RealmAddress {
    pub address: String,
    pub network_protocol: String,
    #[serde(default)]
    pub pending_update: bool,
    #[serde(default)]
    pub session_region_data: Value,
}
impl RealmAddress {
    pub fn uses_nethernet(&self) -> bool {
        self.network_protocol.eq_ignore_ascii_case("nethernet")
            || self
                .network_protocol
                .eq_ignore_ascii_case("nethernet_jsonrpc")
    }
}
pub struct Realms {
    http: Client,
    token: XboxToken,
    version: Mutex<String>,
}
impl Realms {
    pub fn new(http: Client, token: XboxToken) -> Self {
        Self {
            http,
            token,
            version: Mutex::new(CURRENT_VERSION.into()),
        }
    }
    pub async fn from_xbox(http: Client, xbox: &XboxSession) -> Result<Self> {
        Ok(Self::new(http, xbox.token(REALMS).await?))
    }
    pub fn set_client_version(&mut self, version: String) {
        *self.version.get_mut() = version;
    }
    async fn send(
        &self,
        path: &str,
        body: Option<&StorySettings>,
        version: &str,
    ) -> Result<Response> {
        let url = format!("{BASE}{path}");
        let req = match body {
            Some(v) => self.http.post(url).json(v),
            None => self.http.get(url),
        };
        Ok(req
            .header("User-Agent", "MCPE/UWP")
            .header("Client-Version", version)
            .header("Authorization", self.token.authorization())
            .send()
            .await?)
    }
    async fn request(&self, path: &str, body: Option<&StorySettings>) -> Result<Response> {
        let version = self.version.lock().await.clone();
        let resp = self.send(path, body, &version).await?;
        if resp.status() != StatusCode::BAD_REQUEST {
            return Ok(resp);
        }
        let reason = resp.json::<Value>().await?;
        ensure!(
            reason["reason"] == "unknown_client_version",
            "Realms request rejected"
        );
        let mut current = self.version.lock().await;
        if *current == version {
            let mut compatible = None;
            for candidate in version_candidates(&version)
                .into_iter()
                .filter(|c| *c != version)
            {
                let reply = self
                    .send("/mco/client/compatible", None, &candidate)
                    .await?
                    .error_for_status()?
                    .text()
                    .await?;
                if reply.trim().eq_ignore_ascii_case("COMPATIBLE") {
                    compatible = Some(candidate);
                    break;
                }
            }
            *current = compatible.context("no compatible Realms version")?;
        }
        self.send(path, body, &current).await
    }
    pub async fn realms(&self) -> Result<Vec<Realm>> {
        #[derive(Deserialize)]
        struct Worlds {
            servers: Vec<Realm>,
        }
        Ok(self
            .request("/worlds", None)
            .await?
            .error_for_status()?
            .json::<Worlds>()
            .await?
            .servers)
    }
    pub async fn realm(&self, code: &str) -> Result<Realm> {
        ensure!(
            !code.is_empty()
                && code
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')),
            "invalid invitation code"
        );
        Ok(self
            .request(&format!("/worlds/v1/link/{code}"), None)
            .await?
            .error_for_status()?
            .json()
            .await?)
    }
    pub async fn address(&self, id: u64) -> Result<RealmAddress> {
        loop {
            let resp = self.request(&format!("/worlds/{id}/join"), None).await?;
            match resp.status() {
                StatusCode::SERVICE_UNAVAILABLE => sleep(Duration::from_secs(3)).await,
                StatusCode::NOT_FOUND => bail!("realm not found"),
                StatusCode::FORBIDDEN => bail!("not a member of this realm"),
                _ => return Ok(resp.error_for_status()?.json().await?),
            }
        }
    }
    pub async fn online_players(&self, id: u64) -> Result<Vec<Player>> {
        Ok(self
            .request(&format!("/worlds/{id}"), None)
            .await?
            .error_for_status()?
            .json::<Realm>()
            .await?
            .players)
    }
    pub async fn story_settings(&self, id: u64) -> Result<StorySettings> {
        Ok(self
            .request(&format!("/worlds/{id}/stories/settings"), None)
            .await?
            .error_for_status()?
            .json()
            .await?)
    }
    pub async fn update_story_settings(&self, id: u64, settings: &StorySettings) -> Result<()> {
        self.request(&format!("/worlds/{id}/stories/settings"), Some(settings))
            .await?
            .error_for_status()?;
        Ok(())
    }
    pub async fn opt_in_to_story_timeline(&self, id: u64) -> Result<()> {
        let mut settings = self.story_settings(id).await?;
        if settings.player_opt_in != "OPT_IN" {
            settings.player_opt_in = "OPT_IN".into();
            self.update_story_settings(id, &settings).await?;
        }
        Ok(())
    }
}
pub fn version_candidates(version: &str) -> Vec<String> {
    let parts: Vec<_> = version
        .trim()
        .split('.')
        .take(3)
        .map(str::parse::<u32>)
        .collect();
    let [Ok(a), Ok(b), Ok(c)] = parts.as_slice() else {
        return vec![version.to_owned()];
    };
    (c.saturating_sub(24)..=*c)
        .rev()
        .map(|v| format!("{a}.{b}.{v}"))
        .collect()
}
