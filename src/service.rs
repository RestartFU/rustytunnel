use crate::{
    Dialer,
    auth::XboxSession,
    login::{self, TokenVerifier},
    protocol::CURRENT_VERSION,
};
use anyhow::{Context, Result, ensure};
use reqwest::{Client, RequestBuilder};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

async fn result(req: RequestBuilder) -> Result<Value> {
    let mut v = req
        .header("User-Agent", "libhttpclient/1.0.0.0")
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;
    ensure!(!v["result"].is_null(), "missing service result");
    Ok(v["result"].take())
}
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Discovery {
    pub service_environments: Value,
    #[serde(default)]
    pub supported_environments: Value,
}
impl Discovery {
    pub async fn discover(http: &Client) -> Result<Self> {
        Self::fetch(http, "MinecraftPE", CURRENT_VERSION).await
    }
    pub async fn fetch(http: &Client, app: &str, version: &str) -> Result<Self> {
        let url = format!(
            "https://client.discovery.minecraft-services.net/api/v1.0/discovery/{app}/builds/{version}"
        );
        Ok(serde_json::from_value(result(http.get(url)).await?)?)
    }
    pub fn production(&self, service: &str) -> Result<&Value> {
        self.service_environments[service]
            .get("prod")
            .context("missing production service")
    }
    pub fn authorization(&self) -> Result<Authorization> {
        let mut env: Authorization = serde_json::from_value(self.production("auth")?.clone())?;
        ensure!(
            env.service_uri.starts_with("https://") && env.issuer.starts_with("https://"),
            "invalid authorization endpoint"
        );
        let issuer = reqwest::Url::parse(&env.issuer)?;
        env.issuer = issuer.to_string();
        Ok(env)
    }
}
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Authorization {
    pub service_uri: String,
    pub issuer: String,
    #[serde(alias = "playfabTitleId")]
    pub play_fab_title_id: String,
}
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceToken {
    pub authorization_header: String,
    pub valid_until: String,
    #[serde(default)]
    pub treatments: Vec<String>,
}
impl Authorization {
    fn post(&self, http: &Client, path: &str) -> RequestBuilder {
        http.post(format!(
            "{}/api/v1.0/{path}",
            self.service_uri.trim_end_matches('/')
        ))
    }
    pub async fn verifier(&self, http: &Client) -> Result<TokenVerifier> {
        TokenVerifier::discover(http, &self.issuer).await
    }
    pub fn config(&self, ticket: &str) -> Value {
        json!({
            "device": {
                "applicationType": "MinecraftPE",
                "capabilities": [],
                "gameVersion": CURRENT_VERSION,
                "id": Uuid::new_v4(),
                "memory": "17179869184",
                "platform": "Windows10",
                "playFabTitleId": self.play_fab_title_id,
                "storePlatform": "uwp.store",
                "type": "Windows10"
            },
            "user": {
                "language": "en",
                "languageCode": "en-US",
                "regionCode": "US",
                "token": ticket,
                "tokenType": "PlayFab"
            }
        })
    }
    pub async fn start(&self, http: &Client, config: &Value) -> Result<ServiceToken> {
        Ok(serde_json::from_value(
            result(self.post(http, "session/start").json(config)).await?,
        )?)
    }
    pub async fn renew(
        &self,
        http: &Client,
        token: &ServiceToken,
        user: &Value,
    ) -> Result<ServiceToken> {
        Ok(serde_json::from_value(
            result(
                self.post(http, "session/renew")
                    .header("Authorization", &token.authorization_header)
                    .json(user),
            )
            .await?,
        )?)
    }
    pub async fn multiplayer_token(
        &self,
        http: &Client,
        token: &ServiceToken,
        key: &p384::PublicKey,
    ) -> Result<String> {
        let data = result(
            self.post(http, "multiplayer/session/start")
                .header("Authorization", &token.authorization_header)
                .json(&json!({"publicKey":login::public_key(key)?})),
        )
        .await?;
        Ok(data["signedToken"]
            .as_str()
            .context("missing multiplayer token")?
            .into())
    }
    pub async fn dialer(&self, http: &Client, xbox: &XboxSession) -> Result<Dialer> {
        let key = login::generate_key();
        let public = key.public_key();
        let (chain, ticket, verifier) = tokio::try_join!(
            xbox.minecraft_chain(&public),
            xbox.playfab_ticket(&self.play_fab_title_id),
            self.verifier(http)
        )?;
        let session = self.start(http, &self.config(&ticket)).await?;
        let token = self.multiplayer_token(http, &session, &public).await?;
        let claims = verifier.verify(&token)?;
        ensure!(
            claims["cpk"] == login::public_key(&public)?,
            "multiplayer token key mismatch"
        );
        let identity = login::identity_from_token(&claims)?;
        identity.validate()?;
        Ok(Dialer {
            identity_domain: self.issuer.clone(),
            identity,
            key,
            chain,
            token: Some(token),
            ..Default::default()
        })
    }
}
pub struct Gatherings {
    http: Client,
    url: String,
    token: ServiceToken,
}
impl Gatherings {
    pub fn new(http: Client, token: ServiceToken) -> Self {
        Self {
            http,
            token,
            url: "https://gatherings-secondary.franchise.minecraft-services.net".into(),
        }
    }
    fn request(&self, path: &str, get: bool) -> RequestBuilder {
        let url = format!("{}/api/v2.0/{path}", self.url);
        let req = if get {
            self.http.get(url)
        } else {
            self.http.post(url)
        };
        req.header("Client-Version", CURRENT_VERSION)
            .header("Authorization", &self.token.authorization_header)
    }
    pub async fn search_items(&self, filter: Value) -> Result<Value> {
        let v = self
            .request("discovery/blob/client", false)
            .header("User-Agent", "libhttpclient/1.0.0.0")
            .json(&filter)
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?;
        Ok(v.get("data").context("missing catalog data")?.clone())
    }
    async fn catalog(&self, operator: &str) -> Result<Value> {
        self.search_items(json!({"Filter":format!("(ContentType eq '3PP_V2.0') and (DisplayProperties/experienceId {operator} '')"),"OrderBy":"startDate desc","Select":"images"})).await
    }
    pub async fn experiences(&self) -> Result<Value> {
        self.catalog("ne").await
    }
    pub async fn featured_servers(&self) -> Result<Value> {
        self.catalog("eq").await
    }
    pub async fn join_experience(&self, id: Uuid) -> Result<Value> {
        ensure!(!id.is_nil(), "missing experience ID");
        result(
            self.request("join/experience", false)
                .json(&json!({"experienceId":id})),
        )
        .await
    }
    pub async fn join_friend(&self, experience: Uuid, world: Uuid, friend: &str) -> Result<Value> {
        let mut req = self.request("join/world/client", false);
        if !friend.is_empty() {
            req = req.query(&[("friendId", friend)]);
        }
        let mut body = json!({"experienceId":experience});
        if !world.is_nil() {
            body["worldId"] = json!(world);
        }
        result(req.json(&body)).await
    }
    pub async fn player_counts(&self) -> Result<std::collections::HashMap<Uuid, u64>> {
        let data = result(self.request("dataquery/playercounts", true)).await?;
        data.as_array()
            .context("invalid counts")?
            .iter()
            .map(|v| {
                Ok((
                    serde_json::from_value(v["experienceId"].clone())?,
                    v["playerCount"].as_u64().context("invalid count")?,
                ))
            })
            .collect()
    }
}
