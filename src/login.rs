use crate::protocol::{CURRENT_VERSION, Io};
use anyhow::{Context, Result, bail, ensure};
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE_NO_PAD},
};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, jwk::JwkSet};
use p384::{
    PublicKey, SecretKey,
    ecdsa::{
        Signature, SigningKey, VerifyingKey,
        signature::{Signer, Verifier},
    },
    pkcs8::{DecodePublicKey, EncodePublicKey},
};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const AUDIENCE: &str = "api://auth-minecraft-services/multiplayer";
const MOJANG: &str = "MHYwEAYHKoZIzj0CAQYFK4EEACIDYgAECRXueJeTDqNRRgJi/vlRufByu/2G0i2Ebt6YMar5QX/R0DIIyrJMcUpruK4QveTfJSTp3Shlq4Gk34cD/4GUWwkv0DVuzeuB+tXija7HBxii03NHDbPAD0AKnLr2wdAp";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct IdentityData {
    #[serde(rename = "displayName")]
    pub display_name: String,
    pub identity: Uuid,
    #[serde(default, rename = "XUID")]
    pub xuid: String,
    #[serde(default, rename = "titleId")]
    pub title_id: String,
    #[serde(skip)]
    pub play_fab_id: String,
    #[serde(skip)]
    pub play_fab_title_id: String,
}
impl IdentityData {
    pub fn offline(name: impl Into<String>) -> Self {
        Self {
            display_name: name.into(),
            identity: Uuid::new_v4(),
            xuid: String::new(),
            title_id: String::new(),
            play_fab_id: String::new(),
            play_fab_title_id: String::new(),
        }
    }
    pub fn validate(&self) -> Result<()> {
        let name = &self.display_name;
        ensure!(
            !self.identity.is_nil() && (self.xuid.is_empty() || self.xuid.parse::<i64>().is_ok()),
            "invalid identity"
        );
        let max = if self.xuid.is_empty() { 16 } else { 15 };
        ensure!(
            (1..=max).contains(&name.len())
                && name.trim() == name
                && !name.contains("  ")
                && !name.as_bytes()[0].is_ascii_digit()
                && !name.chars().any(char::is_control),
            "invalid display name"
        );
        Ok(())
    }
}

pub fn client_data(address: &str, name: &str) -> Value {
    json!({
        "ServerAddress": address,
        "ThirdPartyName": name,
        "DeviceOS": 1,
        "DefaultInputMode": 2,
        "CurrentInputMode": 2,
        "GameVersion": CURRENT_VERSION,
        "ClientRandomId": rand::random::<i64>()&i64::MAX,
        "DeviceId": Uuid::new_v4(),
        "LanguageCode": "en_GB",
        "PlayFabId": hex::encode(rand::random::<[u8;8]>()),
        "AnimatedImageData": [],
        "PersonaPieces": [],
        "PieceTintColors": [],
        "SelfSignedId": Uuid::new_v4(),
        "SkinId": Uuid::new_v4(),
        "SkinImageWidth": 64,
        "SkinImageHeight": 32,
        "SkinData": STANDARD.encode([0,0,0,255u8].repeat(2048)),
        "SkinResourcePatch": STANDARD.encode(include_bytes!("skin_resource_patch.json")),
        "SkinGeometryData": STANDARD.encode(include_bytes!("skin_geometry.json")),
        "SkinGeometryDataEngineVersion": STANDARD.encode("0.0.0")
    })
}
fn field<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v[key].as_str().with_context(|| format!("missing {key}"))
}
pub fn validate_client(v: &Value) -> Result<()> {
    ensure!(
        (1..=15).contains(&v["DeviceOS"].as_i64().unwrap_or_default()),
        "invalid device OS"
    );
    ensure!(
        !field(v, "SkinId")?.is_empty()
            && !field(v, "LanguageCode")?.is_empty()
            && !field(v, "ServerAddress")?.is_empty(),
        "missing client fields"
    );
    ensure!(
        field(v, "GameVersion")?
            .bytes()
            .all(|b| b.is_ascii_digit() || b == b'.'),
        "invalid game version"
    );
    for prefix in ["Skin", "Cape"] {
        let w = v[format!("{prefix}ImageWidth")].as_u64().unwrap_or(0);
        let h = v[format!("{prefix}ImageHeight")].as_u64().unwrap_or(0);
        let data = STANDARD.decode(v[format!("{prefix}Data")].as_str().unwrap_or_default())?;
        ensure!(
            w.checked_mul(h).and_then(|x| x.checked_mul(4)) == Some(data.len() as u64),
            "invalid {prefix} dimensions"
        );
    }
    for key in ["SkinResourcePatch", "SkinGeometryData"] {
        if key == "SkinGeometryData" && v[key].as_str().unwrap_or_default().is_empty() {
            continue;
        }
        ensure!(
            serde_json::from_slice::<Value>(&STANDARD.decode(field(v, key)?)?)?.is_object(),
            "invalid {key}"
        );
    }
    Ok(())
}

#[derive(Clone)]
pub struct TokenVerifier {
    issuer: String,
    keys: JwkSet,
}
impl TokenVerifier {
    pub fn new(issuer: String, keys: JwkSet) -> Self {
        Self { issuer, keys }
    }
    pub async fn discover(client: &reqwest::Client, issuer: &str) -> Result<Self> {
        ensure!(issuer.starts_with("https://"), "expected HTTPS issuer");
        let config = client
            .get(format!(
                "{}/.well-known/openid-configuration",
                issuer.trim_end_matches('/')
            ))
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?;
        let published = field(&config, "issuer")?;
        ensure!(
            reqwest::Url::parse(published)? == reqwest::Url::parse(issuer)?,
            "issuer mismatch"
        );
        let url = field(&config, "jwks_uri")?;
        ensure!(url.starts_with("https://"), "expected HTTPS JWKS");
        Ok(Self::new(
            published.into(),
            client
                .get(url)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?,
        ))
    }
    pub fn verify(&self, token: &str) -> Result<Value> {
        let kid = jsonwebtoken::decode_header(token)?
            .kid
            .context("missing key ID")?;
        let key = DecodingKey::from_jwk(self.keys.find(&kid).context("unknown signing key")?)?;
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_required_spec_claims(&["exp", "iss", "aud"]);
        validation.set_audience(&[AUDIENCE]);
        validation.set_issuer(&[&self.issuer]);
        validation.validate_nbf = true;
        Ok(jsonwebtoken::decode::<Value>(token, &key, &validation)?.claims)
    }
}
pub struct Profile {
    pub identity: IdentityData,
    pub client: Value,
    pub key: PublicKey,
    pub authenticated: bool,
}
pub fn public_key(key: &PublicKey) -> Result<String> {
    Ok(STANDARD.encode(key.to_public_key_der()?.as_bytes()))
}
fn parse_key(s: &str) -> Result<PublicKey> {
    Ok(PublicKey::from_public_key_der(&STANDARD.decode(s)?)?)
}
pub fn generate_key() -> SecretKey {
    SecretKey::random(&mut OsRng)
}
fn now() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}
fn sign(key: &SecretKey, claims: &Value) -> Result<String> {
    let header = json!({"alg":"ES384","x5u":public_key(&key.public_key())?});
    let data = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(serde_json::to_vec(&header)?),
        URL_SAFE_NO_PAD.encode(serde_json::to_vec(claims)?)
    );
    let sig: Signature = SigningKey::from(key).sign(data.as_bytes());
    Ok(format!("{data}.{}", URL_SAFE_NO_PAD.encode(sig.to_bytes())))
}
fn header(token: &str) -> Result<Value> {
    Ok(serde_json::from_slice(&URL_SAFE_NO_PAD.decode(
        token.split('.').next().context("missing header")?,
    )?)?)
}
fn signer(token: &str) -> Result<PublicKey> {
    parse_key(field(&header(token)?, "x5u")?)
}
fn verify(token: &str, key: &PublicKey) -> Result<Value> {
    let (data, sig) = token.rsplit_once('.').context("missing signature")?;
    ensure!(header(token)?["alg"] == "ES384", "expected ES384");
    VerifyingKey::from(*key).verify(
        data.as_bytes(),
        &Signature::from_slice(&URL_SAFE_NO_PAD.decode(sig)?)?,
    )?;
    let claims: Value = serde_json::from_slice(
        &URL_SAFE_NO_PAD.decode(data.split_once('.').context("missing claims")?.1)?,
    )?;
    let time = now()?;
    ensure!(
        claims["exp"].as_u64().is_none_or(|e| time < e)
            && claims["nbf"].as_u64().is_none_or(|e| time >= e),
        "token outside validity period"
    );
    Ok(claims)
}
fn request(envelope: Value, client: &Value, key: &SecretKey) -> Result<Vec<u8>> {
    let mut out = Io::writer();
    for b in [
        serde_json::to_vec(&envelope)?,
        sign(key, client)?.into_bytes(),
    ] {
        out.i32(&mut b.len().try_into()?)?;
        out.write(&b);
    }
    Ok(out.finish())
}
pub fn encode_offline(
    identity: &IdentityData,
    client: &Value,
    key: &SecretKey,
    legacy: bool,
) -> Result<Vec<u8>> {
    identity.validate()?;
    ensure!(
        identity.xuid.is_empty(),
        "offline login cannot claim an XUID"
    );
    let pk = public_key(&key.public_key())?;
    let t = now()?;
    let envelope = if legacy {
        let cert = sign(
            key,
            &json!({"exp":t+21600,"nbf":t-21600,"extraData":identity,"identityPublicKey":pk}),
        )?;
        json!({"chain":[cert]})
    } else {
        let token = sign(
            key,
            &json!({"exp":t+21600,"nbf":t-21600,"aud":[AUDIENCE],"cpk":pk,"leguuid":identity.identity,"xname":identity.display_name,"xid":"","mid":identity.play_fab_id,"tid":identity.play_fab_title_id}),
        )?;
        json!({"AuthenticationType":2,"Certificate":json!({"chain":[""]}).to_string(),"Token":token})
    };
    request(envelope, client, key)
}
pub fn encode_online(
    chain: &[String],
    token: &str,
    client: &Value,
    key: &SecretKey,
    legacy: bool,
) -> Result<Vec<u8>> {
    let mut certificates = Vec::new();
    if let Some(first) = chain.first() {
        let t = now()?;
        certificates.push(sign(key,&json!({"identityPublicKey":field(&header(first)?,"x5u")?,"certificateAuthority":true,"exp":t+21600,"nbf":t-21600}))?);
        certificates.extend_from_slice(chain);
    }
    let cert = json!({"chain":certificates});
    ensure!(
        if legacy {
            !certificates.is_empty()
        } else {
            !token.is_empty()
        },
        "missing online credentials"
    );
    request(
        if legacy {
            cert
        } else {
            json!({"Certificate":cert.to_string(),"AuthenticationType":0,"Token":token})
        },
        client,
        key,
    )
}
pub(crate) fn identity_from_token(claims: &Value) -> Result<IdentityData> {
    let xuid = claims["xid"].as_str().unwrap_or_default().to_owned();
    let identity = match claims["leguuid"].as_str().filter(|s| !s.is_empty()) {
        Some(s) => s.parse()?,
        None if xuid.is_empty() => Uuid::new_v4(),
        None => {
            let digest = md5::Md5::new()
                .chain_update(b"pocket-auth-1-xuid:")
                .chain_update(&xuid)
                .finalize();
            uuid::Builder::from_md5_bytes(digest.into()).into_uuid()
        }
    };
    Ok(IdentityData {
        identity,
        display_name: field(claims, "xname")?.into(),
        xuid,
        title_id: String::new(),
        play_fab_id: claims["mid"].as_str().unwrap_or_default().into(),
        play_fab_title_id: claims["tid"].as_str().unwrap_or_default().into(),
    })
}
pub fn parse(bytes: &[u8], verifier: Option<&TokenVerifier>) -> Result<Profile> {
    let mut io = Io::reader(bytes);
    let mut next = || -> Result<&[u8]> {
        let mut n = 0;
        io.i32(&mut n)?;
        io.take(n.try_into()?)
    };
    let envelope: Value = serde_json::from_slice(next()?)?;
    let data = std::str::from_utf8(next()?)?;
    ensure!(io.remaining() == 0, "trailing login data");
    let (mut identity, key, authenticated) =
        if let Some(token) = envelope["Token"].as_str().filter(|s| !s.is_empty()) {
            let claims = if let Some(v) = verifier {
                v.verify(token)?
            } else {
                verify(token, &signer(token)?)?
            };
            let key = parse_key(field(&claims, "cpk")?)?;
            if verifier.is_none() {
                ensure!(key == signer(token)?, "offline key mismatch");
            }
            (identity_from_token(&claims)?, key, verifier.is_some())
        } else {
            let cert = match envelope["Certificate"].as_str() {
                Some(s) => serde_json::from_str(s)?,
                None => envelope,
            };
            let chain: Vec<String> = serde_json::from_value(cert["chain"].clone())?;
            ensure!(matches!(chain.len(), 1 | 3), "invalid certificate count");
            let mut key = signer(&chain[0])?;
            let mut claims = Value::Null;
            for (i, token) in chain.iter().enumerate() {
                if i == 1 {
                    ensure!(key == parse_key(MOJANG)?, "untrusted identity chain");
                }
                claims = verify(token, &key)?;
                key = parse_key(field(&claims, "identityPublicKey")?)?;
            }
            (
                serde_json::from_value(claims["extraData"].clone())?,
                key,
                chain.len() == 3,
            )
        };
    if !authenticated {
        identity.xuid.clear();
        identity.title_id.clear();
    }
    if verifier.is_some() {
        ensure!(
            authenticated && !identity.xuid.is_empty(),
            "Xbox authentication required"
        );
    }
    identity.validate()?;
    let client = verify(data, &key)?;
    validate_client(&client)?;
    Ok(Profile {
        identity,
        key,
        client,
        authenticated,
    })
}
fn shared(key: &SecretKey, peer: &PublicKey, salt: &[u8]) -> [u8; 32] {
    let secret = p384::ecdh::diffie_hellman(key.to_nonzero_scalar(), peer.as_affine());
    Sha256::new()
        .chain_update(salt)
        .chain_update(secret.raw_secret_bytes())
        .finalize()
        .into()
}
pub fn handshake(key: &SecretKey, peer: &PublicKey) -> Result<(Vec<u8>, [u8; 32])> {
    let salt = rand::random::<[u8; 16]>();
    Ok((
        sign(key, &json!({"salt":STANDARD_NO_PAD.encode(salt)}))?.into_bytes(),
        shared(key, peer, &salt),
    ))
}
pub fn accept_handshake(key: &SecretKey, bytes: &[u8]) -> Result<[u8; 32]> {
    let token = std::str::from_utf8(bytes)?;
    let peer = signer(token)?;
    let claims = verify(token, &peer)?;
    let salt = STANDARD_NO_PAD.decode(field(&claims, "salt")?.trim_end_matches('='))?;
    if salt.is_empty() {
        bail!("empty handshake salt");
    }
    Ok(shared(key, &peer, &salt))
}
