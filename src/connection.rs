use crate::{
    batch::{BatchCodec, Compression},
    login::{self, IdentityData, TokenVerifier},
    protocol::*,
    resource::{EDUCATION_PACKS, Pack, PackCache},
    transport::Transport,
};
use anyhow::{Context, Result, bail, ensure};
use p384::SecretKey;
use rs_nethernet::{
    self as nethernet, Signaling,
    endpoint::{Client, Handler, HandlerConfig, Status},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, VecDeque},
    net::SocketAddr,
    sync::Arc,
    time::Duration,
};
use tokio::{sync::Mutex, time::timeout};
use uuid::Uuid;
#[derive(Clone)]
pub struct GameData {
    pub start: StartGame,
    pub dimensions: DimensionData,
    pub shapes: VoxelShapes,
    pub items: ItemRegistry,
    pub chunk_radius: i32,
}
impl Default for GameData {
    fn default() -> Self {
        Self {
            start: StartGame {
                entity_runtime_id: 1,
                entity_unique_id: 1,
                generator: 1,
                achievements_disabled: true,
                education_features_enabled: true,
                multi_player_game: true,
                multi_player_correlation_id: Uuid::new_v4().to_string(),
                commands_enabled: true,
                lan_broadcast_enabled: true,
                world_name: "World".into(),
                base_game_version: CURRENT_VERSION.into(),
                game_version: CURRENT_VERSION.into(),
                ..Default::default()
            },
            dimensions: DimensionData::default(),
            shapes: VoxelShapes::default(),
            items: ItemRegistry::default(),
            chunk_radius: 0,
        }
    }
}
struct Receiver {
    codec: BatchCodec,
    pending: VecDeque<RawPacket>,
}
#[derive(Debug, PartialEq, Eq)]
enum Phase {
    Client,
    Server,
    Playing,
}
pub struct Conn {
    transport: Box<dyn Transport>,
    reader: Mutex<Receiver>,
    writer: Mutex<BatchCodec>,
    shield_id: i32,
    slice_limit: usize,
    pub identity: IdentityData,
    pub client_data: Value,
    pub game: GameData,
    pub packs: Vec<Pack>,
    pub cache_enabled: bool,
    authenticated: bool,
    phase: Phase,
}
impl Conn {
    fn new(t: impl Transport, phase: Phase) -> Self {
        let mut codec = BatchCodec::default();
        codec.header = t.batch_header().to_vec();
        if phase == Phase::Client {
            codec.max_size = 64 << 20;
            codec.max_packets = 65_536;
        }
        let mut writer = BatchCodec::default();
        writer.header = codec.header.clone();
        Self {
            transport: Box::new(t),
            reader: Mutex::new(Receiver {
                codec,
                pending: VecDeque::new(),
            }),
            writer: Mutex::new(writer),
            shield_id: 0,
            slice_limit: if phase == Phase::Client {
                1 << 18
            } else {
                1024
            },
            identity: IdentityData::offline("Steve"),
            client_data: Value::Null,
            game: GameData::default(),
            packs: vec![],
            cache_enabled: false,
            authenticated: false,
            phase,
        }
    }
    fn compression(&mut self, settings: &NetworkSettings) -> Result<()> {
        let mode = Some((
            Compression::try_from(settings.compression_algorithm)?,
            settings.compression_threshold as usize,
        ));
        self.writer.get_mut().compression = mode;
        self.reader.get_mut().codec.compression = mode;
        Ok(())
    }
    fn encrypt(&mut self, key: [u8; 32]) {
        self.reader.get_mut().codec.enable_encryption(key);
        self.writer.get_mut().enable_encryption(key);
    }
    pub fn authenticated(&self) -> bool {
        self.authenticated
    }
    pub async fn read_raw(&self) -> Result<RawPacket> {
        let mut reader = self.reader.lock().await;
        loop {
            if let Some(packet) = reader.pending.pop_front() {
                return Ok(packet);
            }
            let frame = self.transport.receive().await?;
            let packets = reader.codec.decode(&frame)?;
            reader.pending.extend(packets);
        }
    }
    pub async fn read_packet(&self) -> Result<AnyPacket> {
        let packet = self.read_raw().await?;
        AnyPacket::decode_with_limit(
            packet.header.id,
            &packet.payload,
            self.shield_id,
            self.slice_limit,
        )
    }
    pub async fn write_batch(&self, packets: &[RawPacket]) -> Result<()> {
        let mut codec = self.writer.lock().await;
        let frame = codec.encode(packets)?;
        self.transport.send(&frame).await
    }
    pub async fn write_raw(&self, packet: &RawPacket) -> Result<()> {
        self.write_batch(std::slice::from_ref(packet)).await
    }
    pub async fn write_any(&self, packet: &AnyPacket) -> Result<()> {
        self.write_raw(&packet.to_packet_with_shield(self.shield_id)?)
            .await
    }
    pub async fn write_packet<P: Packet>(&self, p: &P) -> Result<()> {
        let mut io = Io::writer();
        io.shield_id = self.shield_id;
        p.clone().marshal(&mut io)?;
        self.write_raw(&RawPacket {
            header: Header {
                id: P::ID,
                ..Default::default()
            },
            payload: io.finish(),
        })
        .await
    }
    pub async fn close(&self) -> Result<()> {
        self.transport.close().await
    }
    pub async fn disconnect(&self, message: impl Into<String>) -> Result<()> {
        self.write_packet(&Disconnect {
            message: message.into(),
            ..Default::default()
        })
        .await?;
        self.close().await
    }
    async fn next(&self) -> Result<RawPacket> {
        let p = self.read_raw().await?;
        if p.header.id == Disconnect::ID {
            bail!("disconnected: {}", p.parse::<Disconnect>()?.message);
        }
        Ok(p)
    }
    async fn expect<P: Packet>(&self) -> Result<P> {
        let p = self.next().await?;
        p.parse()
            .with_context(|| format!("expected {}", std::any::type_name::<P>()))
    }
    fn update_shield(&mut self) {
        self.shield_id = self
            .game
            .items
            .items
            .iter()
            .find(|e| e.name == "minecraft:shield")
            .map_or(0, |e| e.runtime_id.into());
    }
    pub async fn start_game(&mut self, game: GameData) -> Result<()> {
        ensure!(
            self.phase == Phase::Server,
            "expected server awaiting spawn"
        );
        self.game = game;
        self.update_shield();
        let mut packets = vec![];
        if !self.game.dimensions.definitions.is_empty() {
            packets.push(self.game.dimensions.to_packet()?);
        }
        let structure_data = ["processors", "template_pools", "jigsaws", "structure_sets"]
            .into_iter()
            .map(|k| (k.into(), crate::nbt::Value::List(vec![])))
            .collect();
        packets.extend([
            JigsawStructureData { structure_data }.to_packet()?,
            self.game.shapes.to_packet()?,
            self.game.start.to_packet()?,
            self.game.items.to_packet()?,
        ]);
        self.write_batch(&packets).await?;
        let requested = self.expect::<RequestChunkRadius>().await?.chunk_radius;
        ensure!(requested > 0, "invalid chunk radius");
        let chunk_radius = if self.game.chunk_radius > 0 {
            self.game.chunk_radius
        } else {
            requested
        };
        self.game.chunk_radius = requested;
        self.write_batch(&[
            ChunkRadiusUpdated { chunk_radius }.to_packet()?,
            PlayStatus { status: 3 }.to_packet()?,
            CreativeContent::default().to_packet()?,
        ])
        .await?;
        let init = self.expect::<SetLocalPlayerAsInitialised>().await?;
        ensure!(
            init.entity_runtime_id == self.game.start.entity_runtime_id,
            "wrong player ID"
        );
        self.phase = Phase::Playing;
        Ok(())
    }
    pub async fn do_spawn(&mut self) -> Result<()> {
        ensure!(
            self.phase == Phase::Client,
            "expected client awaiting spawn"
        );
        let (mut started, mut items, mut spawned, mut radius) = (false, false, false, false);
        let mut deferred = VecDeque::new();
        while !(started && items && spawned && radius) {
            let packet = self.next().await?;
            match packet.header.id {
                DimensionData::ID => self.game.dimensions = packet.parse()?,
                VoxelShapes::ID => self.game.shapes = packet.parse_with_limit(self.slice_limit)?,
                StartGame::ID => {
                    self.game.start = packet.parse_with_limit(self.slice_limit)?;
                    started = true;
                }
                ItemRegistry::ID => {
                    self.game.items = packet.parse_with_limit(self.slice_limit)?;
                    self.update_shield();
                    items = true;
                    self.write_packet(&RequestChunkRadius {
                        chunk_radius: 16,
                        max_chunk_radius: 16,
                    })
                    .await?;
                }
                ChunkRadiusUpdated::ID => {
                    self.game.chunk_radius = packet.parse::<ChunkRadiusUpdated>()?.chunk_radius;
                    ensure!(self.game.chunk_radius > 0, "invalid radius");
                    radius = true;
                }
                PlayStatus::ID => {
                    let status = packet.parse::<PlayStatus>()?.status;
                    ensure!(status == 3, "unexpected play status {status}");
                    spawned = true;
                }
                _ => {
                    ensure!(deferred.len() < 1024, "too many deferred packets");
                    deferred.push_back(packet);
                }
            }
        }
        self.write_packet(&SetLocalPlayerAsInitialised {
            entity_runtime_id: self.game.start.entity_runtime_id,
        })
        .await?;
        let pending = &mut self.reader.get_mut().pending;
        deferred.append(pending);
        *pending = deferred;
        self.phase = Phase::Playing;
        Ok(())
    }
    async fn receive_packs(&mut self, info: ResourcePacksInfo, dialer: &Dialer) -> Result<()> {
        let mut missing = HashMap::new();
        let mut requested = vec![];
        let mut remaining = dialer.pack_limit;
        for p in info.texture_packs {
            remaining = remaining
                .checked_sub(p.size)
                .context("resource packs exceed size limit")?;
            let cached = match dialer.cached_packs.iter().find(|pack| pack.matches(&p)) {
                Some(pack) => Some(pack.clone()),
                None => match &dialer.pack_cache {
                    Some(cache) => cache
                        .load(&p)
                        .await
                        .ok()
                        .flatten()
                        .filter(|pack| pack.matches(&p)),
                    None => None,
                },
            };
            if let Some(mut pack) = cached {
                pack.content_key = p.content_key;
                self.packs.push(pack);
                continue;
            }
            requested.push(format!("{}_{}", p.uuid, p.version));
            ensure!(missing.insert(p.uuid, p).is_none(), "duplicate pack");
        }
        if !requested.is_empty() {
            self.write_packet(&ResourcePackClientResponse {
                response: 1,
                packs_to_download: requested,
            })
            .await?;
            while !missing.is_empty() {
                let data = self.expect::<ResourcePackDataInfo>().await?;
                let id: Uuid = data.uuid.split('_').next().unwrap_or_default().parse()?;
                let p = missing.remove(&id).context("unexpected pack ID")?;
                ensure!(
                    data.size == p.size
                        && data.data_chunk_size != 0
                        && data.size.div_ceil(data.data_chunk_size.into())
                            == u64::from(data.chunk_count),
                    "invalid chunk metadata"
                );
                let mut bytes = Vec::new();
                for index in 0..data.chunk_count {
                    self.write_packet(&ResourcePackChunkRequest {
                        uuid: data.uuid.clone(),
                        chunk_index: index.try_into()?,
                    })
                    .await?;
                    let chunk = self.expect::<ResourcePackChunkData>().await?;
                    ensure!(
                        chunk.uuid == data.uuid
                            && chunk.chunk_index == index
                            && chunk.data_offset == bytes.len() as u64
                            && chunk.data.len() as u64
                                == (data.size - chunk.data_offset).min(data.data_chunk_size.into()),
                        "invalid pack chunk"
                    );
                    bytes.extend(chunk.data);
                }
                ensure!(
                    data.hash.is_empty() || Sha256::digest(&bytes)[..] == data.hash,
                    "pack checksum mismatch"
                );
                let mut pack = tokio::task::spawn_blocking(move || Pack::read(bytes)).await??;
                ensure!(
                    pack.uuid() == id && pack.version() == p.version,
                    "pack manifest mismatch"
                );
                if let Some(cache) = &dialer.pack_cache {
                    let _ = cache.store(&pack).await;
                }
                pack.content_key = p.content_key;
                self.packs.push(pack);
            }
        }
        self.write_packet(&ResourcePackClientResponse {
            response: 2,
            ..Default::default()
        })
        .await?;
        let stack = self.expect::<ResourcePackStack>().await?;
        for entry in stack.texture_packs {
            ensure!(
                self.packs
                    .iter()
                    .any(|p| p.uuid().to_string() == entry.uuid && p.version() == entry.version)
                    || EDUCATION_PACKS.contains(&(entry.uuid.as_str(), entry.version.as_str())),
                "missing pack {}",
                entry.uuid
            );
        }
        self.write_packet(&ResourcePackClientResponse {
            response: 3,
            ..Default::default()
        })
        .await
    }
    async fn serve_packs(&mut self, cfg: &ListenConfig) -> Result<()> {
        let info = ResourcePacksInfo {
            texture_pack_required: cfg.require_packs,
            texture_packs: self.packs.iter().map(Pack::info).collect(),
            ..Default::default()
        };
        self.write_batch(&[PlayStatus { status: 0 }.to_packet()?, info.to_packet()?])
            .await?;
        let mut stacked = false;
        let mut sent = false;
        loop {
            let pk = self.next().await?;
            if pk.header.id == ClientCacheStatus::ID {
                self.cache_enabled = pk.parse::<ClientCacheStatus>()?.enabled;
                continue;
            }
            let response = pk.parse::<ResourcePackClientResponse>()?;
            match response.response {
                1 if !stacked && !sent => {
                    sent = true;
                    let mut requested = std::collections::HashSet::new();
                    for id in response.packs_to_download {
                        ensure!(requested.insert(id.clone()), "duplicate pack request");
                        let p = self
                            .packs
                            .iter()
                            .find(|p| p.identifier() == id)
                            .context("unknown pack")?;
                        let info = p.data_info(cfg.chunk_size)?;
                        self.write_packet(&info).await?;
                        for (i, chunk) in p.bytes().chunks(cfg.chunk_size as usize).enumerate() {
                            let request = self.expect::<ResourcePackChunkRequest>().await?;
                            ensure!(
                                request.uuid == id && request.chunk_index == i as i32,
                                "unexpected chunk request"
                            );
                            self.write_packet(&ResourcePackChunkData {
                                uuid: id.clone(),
                                chunk_index: i as u32,
                                data_offset: i as u64 * u64::from(cfg.chunk_size),
                                data: chunk.to_vec(),
                            })
                            .await?;
                        }
                    }
                }
                2 if !stacked => {
                    let mut texture_packs: Vec<_> =
                        self.packs.iter().map(Pack::stack_entry).collect();
                    if cfg.education_packs {
                        texture_packs.extend(EDUCATION_PACKS.iter().map(|&(id, version)| {
                            StackResourcePack {
                                uuid: id.into(),
                                version: version.into(),
                                ..Default::default()
                            }
                        }));
                    }
                    self.write_packet(&ResourcePackStack {
                        texture_packs,
                        base_game_version: CURRENT_VERSION.into(),
                        experiments: vec![ExperimentData {
                            name: "cameras".into(),
                            enabled: true,
                        }],
                        ..Default::default()
                    })
                    .await?;
                    stacked = true;
                }
                3 if stacked => return Ok(()),
                _ => bail!("refused or unexpected pack response"),
            }
        }
    }
}
#[derive(Clone)]
pub struct Dialer {
    pub nethernet: nethernet::Dialer,
    pub identity_domain: String,
    pub identity: IdentityData,
    pub client_data: Option<Value>,
    pub key: SecretKey,
    pub chain: Vec<String>,
    pub token: Option<String>,
    pub legacy: bool,
    pub cache_enabled: bool,
    pub cached_packs: Vec<Pack>,
    pub pack_cache: Option<Arc<dyn PackCache>>,
    pub pack_limit: u64,
    pub timeout: Duration,
}
impl Default for Dialer {
    fn default() -> Self {
        Self::offline("Steve")
    }
}
impl Dialer {
    pub fn offline(name: impl Into<String>) -> Self {
        Self {
            identity: IdentityData::offline(name),
            nethernet: Default::default(),
            identity_domain: "https://authorization.franchise.minecraft-services.net/".into(),
            key: login::generate_key(),
            client_data: None,
            chain: Vec::new(),
            token: None,
            legacy: false,
            cache_enabled: false,
            cached_packs: Vec::new(),
            pack_cache: None,
            pack_limit: 512 << 20,
            timeout: Duration::from_secs(30),
        }
    }
    pub async fn dial(&self, address: &str) -> Result<Conn> {
        self.dial_with(address, Arc::new(Client::default())).await
    }
    pub async fn dial_with(&self, address: &str, signaling: Arc<dyn Signaling>) -> Result<Conn> {
        timeout(self.timeout, async {
            let private_key = p384::ecdsa::SigningKey::from(&self.key);
            let domain = self.identity_domain.as_str();
            let identity = match &self.token {
                Some(token) if !token.is_empty() => nethernet::Identity {
                    private_key,
                    token: token.clone(),
                    domain: domain.into(),
                },
                _ => nethernet::Identity::self_signed(private_key, domain)?,
            };
            let socket = nethernet::Dialer {
                identity: self.nethernet.identity.clone().or(Some(identity)),
                ..self.nethernet.clone()
            }
            .dial(address, signaling)
            .await?;
            self.connect(socket, address).await
        })
        .await?
    }
    pub async fn connect(&self, t: impl Transport, address: &str) -> Result<Conn> {
        let mut conn = Conn::new(t, Phase::Client);
        conn.identity = self.identity.clone();
        conn.cache_enabled = self.cache_enabled;
        conn.client_data = self
            .client_data
            .clone()
            .unwrap_or_else(|| login::client_data(address, &self.identity.display_name));
        conn.write_packet(&RequestNetworkSettings {
            client_protocol: CURRENT_PROTOCOL,
        })
        .await?;
        let settings = conn.expect::<NetworkSettings>().await?;
        conn.compression(&settings)?;
        let request = if let Some(token) = &self.token {
            login::encode_online(
                &self.chain,
                token,
                &conn.client_data,
                &self.key,
                self.legacy,
            )?
        } else {
            login::encode_offline(&self.identity, &conn.client_data, &self.key, self.legacy)?
        };
        conn.write_packet(&Login {
            client_protocol: CURRENT_PROTOCOL,
            connection_request: request,
        })
        .await?;
        let mut status = conn.next().await?;
        if status.header.id == ServerToClientHandshake::ID {
            let key = login::accept_handshake(
                &self.key,
                &status.parse::<ServerToClientHandshake>()?.jwt,
            )?;
            conn.encrypt(key);
            conn.write_packet(&ClientToServerHandshake::default())
                .await?;
            status = conn.next().await?;
        }
        let status = status.parse::<PlayStatus>()?.status;
        ensure!(status == 0, "login failure {status}");
        conn.write_packet(&ClientCacheStatus {
            enabled: self.cache_enabled,
        })
        .await?;
        let info = conn.expect::<ResourcePacksInfo>().await?;
        conn.receive_packs(info, self).await?;
        conn.authenticated = self.token.is_some();
        Ok(conn)
    }
}
pub type Admission = Arc<dyn Fn(&login::Profile) -> std::result::Result<(), String> + Send + Sync>;
pub type PackProvider = Arc<dyn Fn(&login::Profile, &[Pack]) -> Vec<Pack> + Send + Sync>;

#[derive(Clone)]
pub struct ListenConfig {
    pub nethernet: nethernet::ListenConfig,
    pub allow: Option<Admission>,
    pub pack_provider: Option<PackProvider>,
    pub verifier: Option<Arc<TokenVerifier>>,
    pub compression: Compression,
    pub threshold: u16,
    pub packs: Vec<Pack>,
    pub chunk_size: u32,
    pub require_packs: bool,
    pub education_packs: bool,
    pub motd: String,
    pub timeout: Duration,
}
impl ListenConfig {
    pub fn offline() -> Self {
        Self {
            nethernet: Default::default(),
            allow: None,
            pack_provider: None,
            verifier: None,
            compression: Compression::Deflate,
            threshold: 256,
            packs: Vec::new(),
            chunk_size: 256 << 10,
            require_packs: false,
            education_packs: true,
            motd: "Rustytunnel".into(),
            timeout: Duration::from_secs(30),
        }
    }
    pub fn online(verifier: TokenVerifier) -> Self {
        Self {
            verifier: Some(Arc::new(verifier)),
            ..Self::offline()
        }
    }
    pub fn listen(self, addr: SocketAddr) -> Result<Listener> {
        let handler = HandlerConfig::default().serve(addr)?;
        handler.status(Status {
            server_name: self.motd.clone(),
            protocol: CURRENT_PROTOCOL.into(),
            version: CURRENT_VERSION.into(),
            level_name: "World".into(),
            max_player_count: 20,
            ..Default::default()
        });
        match self.listen_with(handler.clone()) {
            Ok(mut listener) => {
                listener.handler = Some(handler);
                Ok(listener)
            }
            Err(e) => {
                handler.close();
                Err(e)
            }
        }
    }
    pub fn listen_with(self, signaling: Arc<dyn Signaling>) -> Result<Listener> {
        let inner = self.nethernet.clone().listen(signaling)?;
        Ok(Listener {
            inner,
            handler: None,
            config: self,
        })
    }
    pub async fn accept(&self, t: impl Transport) -> Result<Conn> {
        let mut conn = Conn::new(t, Phase::Server);
        let protocol = conn
            .expect::<RequestNetworkSettings>()
            .await?
            .client_protocol;
        if protocol != CURRENT_PROTOCOL {
            conn.write_packet(&PlayStatus {
                status: if protocol > CURRENT_PROTOCOL { 2 } else { 1 },
            })
            .await?;
            bail!("unsupported protocol {protocol}");
        }
        let settings = NetworkSettings {
            compression_threshold: self.threshold,
            compression_algorithm: self.compression as u16,
            sctp_recovery_profile: 1,
            ..Default::default()
        };
        conn.write_packet(&settings).await?;
        conn.compression(&settings)?;
        let login = conn.expect::<Login>().await?;
        ensure!(
            login.client_protocol == protocol,
            "protocol changed during login"
        );
        let profile = login::parse(&login.connection_request, self.verifier.as_deref())?;
        if let Some(peer) = conn.transport.peer_key() {
            ensure!(peer == profile.key, "transport identity mismatch");
        }
        if let Some(allow) = &self.allow
            && let Err(reason) = allow(&profile)
        {
            conn.write_packet(&Disconnect {
                message: reason.clone(),
                ..Default::default()
            })
            .await?;
            bail!("login rejected: {reason}");
        }
        conn.packs = match &self.pack_provider {
            Some(select) => select(&profile, &self.packs),
            None => self.packs.clone(),
        };
        conn.identity = profile.identity;
        conn.authenticated = profile.authenticated;
        conn.client_data = profile.client;
        if !conn.transport.encrypted() {
            let (jwt, key) = login::handshake(&login::generate_key(), &profile.key)?;
            conn.write_packet(&ServerToClientHandshake { jwt }).await?;
            conn.encrypt(key);
            conn.expect::<ClientToServerHandshake>().await?;
        }
        conn.serve_packs(self).await?;
        Ok(conn)
    }
}

pub struct Listener {
    inner: nethernet::Listener,
    handler: Option<Arc<Handler>>,
    config: ListenConfig,
}
impl Listener {
    pub fn local_addr(&self) -> Option<SocketAddr> {
        self.inner.addr()
    }
    pub fn network_id(&self) -> String {
        self.inner.network_id()
    }
    pub fn set_status(&self, status: Status) -> Result<()> {
        self.handler
            .as_ref()
            .context("external signaling controls status")?
            .status(status);
        Ok(())
    }
    pub async fn accept(&self) -> Result<Conn> {
        let socket = self.inner.accept().await?;
        timeout(self.config.timeout, self.config.accept(socket)).await?
    }
    pub fn close(&self) {
        self.inner.close();
        if let Some(h) = &self.handler {
            h.close();
        }
    }
}
impl Drop for Listener {
    fn drop(&mut self) {
        self.close();
    }
}
pub async fn dial(address: &str) -> Result<Conn> {
    Dialer::default().dial(address).await
}
pub async fn ping(address: &str) -> Result<Status> {
    Client::default().status(address).await
}
