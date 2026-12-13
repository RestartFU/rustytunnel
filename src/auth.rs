use crate::{login, protocol::CURRENT_VERSION};
use anyhow::{Context, Result, bail, ensure};
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use rand::rngs::OsRng;
use reqwest::{Client, Url};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::time::{sleep, timeout};
use uuid::Uuid;

const SCOPE: &str = "service::user.auth.xboxlive.com::MBI_SSL";
const TOKEN_URL: &str = "https://login.live.com/oauth20_token.srf";
pub const REALMS: &str = "https://pocket.realms.minecraft.net/";
pub const MULTIPLAYER: &str = "https://multiplayer.minecraft.net/";
pub const PLAYFAB: &str = "http://playfab.xboxlive.com/";

#[derive(Clone)]
pub struct LiveClient {
    http: Client,
    pub client_id: String,
}
#[derive(Deserialize)]
pub struct DeviceCode {
    pub user_code: String,
    #[serde(alias = "verification_url")]
    pub verification_uri: String,
    device_code: String,
    pub expires_in: u64,
    #[serde(default)]
    interval: u64,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct LiveToken {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    pub expires_in: u64,
}
impl LiveClient {
    pub fn android(http: Client) -> Self {
        Self {
            http,
            client_id: "0000000048183522".into(),
        }
    }
    pub async fn device_code(&self) -> Result<DeviceCode> {
        Ok(self
            .http
            .post("https://login.live.com/oauth20_connect.srf")
            .form(&[
                ("client_id", self.client_id.as_str()),
                ("scope", SCOPE),
                ("response_type", "device_code"),
            ])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?)
    }
    pub async fn authorize(&self, code: DeviceCode) -> Result<LiveToken> {
        timeout(Duration::from_secs(code.expires_in), async {
            let mut interval = code.interval.max(5);
            loop {
                sleep(Duration::from_secs(interval)).await;
                let response = self
                    .http
                    .post(TOKEN_URL)
                    .form(&[
                        ("client_id", self.client_id.as_str()),
                        ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                        ("device_code", &code.device_code),
                    ])
                    .send()
                    .await?;
                let data: Value = response.json().await?;
                match data["error"].as_str() {
                    Some("authorization_pending") => continue,
                    Some("slow_down") => interval += 5,
                    Some(e) => bail!("Live authorization failed ({e})"),
                    None => return Ok(serde_json::from_value(data)?),
                }
            }
        })
        .await?
    }
    pub async fn refresh(&self, token: &LiveToken) -> Result<LiveToken> {
        ensure!(!token.refresh_token.is_empty(), "no refresh token");
        let mut new: LiveToken = self
            .http
            .post(TOKEN_URL)
            .form(&[
                ("client_id", self.client_id.as_str()),
                ("grant_type", "refresh_token"),
                ("refresh_token", &token.refresh_token),
                ("scope", SCOPE),
            ])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        if new.refresh_token.is_empty() {
            new.refresh_token.clone_from(&token.refresh_token);
        }
        Ok(new)
    }
    pub async fn xbox(&self, token: &LiveToken) -> Result<XboxSession> {
        let key = SigningKey::random(&mut OsRng);
        let point = key.verifying_key().to_encoded_point(false);
        let proof = json!({"kty":"EC","use":"sig","alg":"ES256","crv":"P-256","x":URL_SAFE_NO_PAD.encode(point.x().unwrap()),"y":URL_SAFE_NO_PAD.encode(point.y().unwrap())});
        let device = signed_post(
            &self.http,
            &key,
            "https://device.auth.xboxlive.com/device/authenticate",
            json!({
                "RelyingParty": "http://auth.xboxlive.com",
                "TokenType": "JWT",
                "Properties": {
                    "AuthMethod": "ProofOfPossession",
                    "Id": format!("{{{}}}",Uuid::new_v4()),
                    "DeviceType": "Android",
                    "Version": "13",
                    "ProofKey": proof
                }
            }),
        )
        .await?;
        let device = device["Token"]
            .as_str()
            .context("missing device token")?
            .to_owned();
        let auth = signed_post(
            &self.http,
            &key,
            "https://sisu.xboxlive.com/authorize",
            json!({
                "AccessToken": format!("t={}",token.access_token),
                "AppId": self.client_id,
                    "DeviceToken": device,
                "Sandbox": "RETAIL",
                "UseModernGamertag": true,
                "SiteName": "user.auth.xboxlive.com",
                "RelyingParty": "http://xboxlive.com",
                    "ProofKey": proof
            }),
        )
        .await?;
        Ok(XboxSession {
            http: self.http.clone(),
            key,
            device,
            user: auth["UserToken"]["Token"]
                .as_str()
                .context("missing user token")?
                .into(),
            title: auth["TitleToken"]["Token"]
                .as_str()
                .context("missing title token")?
                .into(),
        })
    }
}
fn signature(key: &SigningKey, path: &str, body: &[u8], time: SystemTime) -> Result<String> {
    let version = 1u32.to_be_bytes();
    let ticks = (u64::try_from(time.duration_since(UNIX_EPOCH)?.as_nanos() / 100)?
        + 116444736000000000)
        .to_be_bytes();
    let message = [
        &version[..],
        &[0],
        &ticks,
        b"\0POST\0",
        path.as_bytes(),
        b"\0\0",
        body,
        &[0],
    ]
    .concat();
    let sig: Signature = key.sign(&message);
    Ok(STANDARD.encode([&version[..], &ticks, &sig.to_bytes()[..]].concat()))
}
async fn signed_post(http: &Client, key: &SigningKey, url: &str, value: Value) -> Result<Value> {
    let url = Url::parse(url)?;
    let body = serde_json::to_vec(&value)?;
    let sig = signature(key, url.path(), &body, SystemTime::now())?;
    Ok(http
        .post(url)
        .header("Signature", sig)
        .header("Content-Type", "application/json")
        .header("User-Agent", "XAL Android 2025.04.20250326.000")
        .header("x-xbl-contract-version", "1")
        .body(body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}
pub struct XboxSession {
    http: Client,
    key: SigningKey,
    device: String,
    user: String,
    title: String,
}
pub struct XboxToken {
    pub user_hash: String,
    pub token: String,
}
impl XboxToken {
    pub fn authorization(&self) -> String {
        format!("XBL3.0 x={};{}", self.user_hash, self.token)
    }
}
impl XboxSession {
    pub async fn token(&self, relying_party: &str) -> Result<XboxToken> {
        let v = signed_post(
            &self.http,
            &self.key,
            "https://xsts.auth.xboxlive.com/xsts/authorize",
            json!({
                "RelyingParty": relying_party,
                "TokenType": "JWT",
                "Properties": {
                    "SandboxId": "RETAIL",
                    "DeviceToken": self.device,
                    "TitleToken": self.title,
                    "UserTokens": [self.user]
                }
            }),
        )
        .await?;
        Ok(XboxToken {
            user_hash: v["DisplayClaims"]["xui"][0]["uhs"]
                .as_str()
                .context("missing Xbox user hash")?
                .into(),
            token: v["Token"].as_str().context("missing Xbox token")?.into(),
        })
    }
    pub async fn minecraft_chain(&self, key: &p384::PublicKey) -> Result<Vec<String>> {
        let token = self.token(MULTIPLAYER).await?;
        let data: Value = self
            .http
            .post("https://multiplayer.minecraft.net/authentication")
            .header("User-Agent", "MCPE/Android")
            .header("Client-Version", CURRENT_VERSION)
            .header("Authorization", token.authorization())
            .json(&json!({"identityPublicKey":login::public_key(key)?}))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        Ok(serde_json::from_value(data["chain"].clone())?)
    }
    pub async fn playfab_ticket(&self, title: &str) -> Result<String> {
        ensure!(
            !title.is_empty() && title.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid PlayFab title"
        );
        let token = self.token(PLAYFAB).await?;
        let data: Value = self
            .http
            .post(format!(
                "https://{title}.playfabapi.com/Client/LoginWithXbox"
            ))
            .json(&json!({"TitleId":title,"CreateAccount":true,"XboxToken":token.authorization()}))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        Ok(data["data"]["SessionTicket"]
            .as_str()
            .context("missing session ticket")?
            .into())
    }
}
