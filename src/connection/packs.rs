use super::*;
use std::collections::HashMap;

fn pack_id(identifier: &str) -> Result<Uuid> {
    Ok(identifier.split('_').next().unwrap_or_default().parse()?)
}

struct Download {
    info: TexturePackInfo,
    data: ResourcePackDataInfo,
    index: u32,
    bytes: Vec<u8>,
}

impl Download {
    fn new(info: TexturePackInfo, data: ResourcePackDataInfo) -> Result<Self> {
        ensure!(
            data.size == info.size
                && data.size > 0
                && data.data_chunk_size != 0
                && data.size.div_ceil(data.data_chunk_size.into()) == u64::from(data.chunk_count),
            "invalid chunk metadata"
        );
        ensure!(
            data.uuid.len() <= 128 && (data.hash.is_empty() || data.hash.len() == 32),
            "invalid pack announcement"
        );
        Ok(Self {
            info,
            data,
            index: 0,
            bytes: Vec::new(),
        })
    }
    fn request(&self) -> Result<ResourcePackChunkRequest> {
        Ok(ResourcePackChunkRequest {
            uuid: self.data.uuid.clone(),
            chunk_index: self.index.try_into()?,
        })
    }
    fn append(&mut self, chunk: ResourcePackChunkData) -> Result<()> {
        let offset = self.bytes.len() as u64;
        ensure!(
            chunk.uuid == self.data.uuid
                && chunk.chunk_index == self.index
                && chunk.data_offset == offset
                && chunk.data.len() as u64
                    == (self.data.size - offset).min(self.data.data_chunk_size.into()),
            "invalid pack chunk"
        );
        self.bytes.extend(chunk.data);
        self.index += 1;
        Ok(())
    }
    fn complete(&self) -> bool {
        self.index == self.data.chunk_count
    }
    fn finish(self) -> Result<Pack> {
        let mut pack = Pack::read(self.bytes)?;
        ensure!(
            self.data.hash.is_empty() || self.data.hash == pack.checksum(),
            "pack checksum mismatch"
        );
        ensure!(pack.matches(&self.info), "pack manifest mismatch");
        pack.content_key = self.info.content_key;
        Ok(pack)
    }
}

impl Conn {
    pub(super) async fn receive_packs(
        &mut self,
        info: ResourcePacksInfo,
        dialer: &Dialer,
    ) -> Result<()> {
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
            let mut active = HashMap::new();
            while !missing.is_empty() || !active.is_empty() {
                let packet = self.next().await?;
                match packet.header.id {
                    ResourcePackDataInfo::ID => {
                        let data = packet.parse::<ResourcePackDataInfo>()?;
                        let id = pack_id(&data.uuid)?;
                        let info = missing.remove(&id).context("unexpected pack ID")?;
                        let download = Download::new(info, data)?;
                        self.write_packet(&download.request()?).await?;
                        active.insert(id, download);
                    }
                    ResourcePackChunkData::ID => {
                        let chunk = packet.parse::<ResourcePackChunkData>()?;
                        let id = pack_id(&chunk.uuid)?;
                        let mut download = active.remove(&id).context("unexpected pack chunk")?;
                        download.append(chunk)?;
                        if download.complete() {
                            let pack =
                                tokio::task::spawn_blocking(move || download.finish()).await??;
                            if let Some(cache) = &dialer.pack_cache {
                                let _ = cache.store(&pack).await;
                            }
                            self.packs.push(pack);
                        } else {
                            self.write_packet(&download.request()?).await?;
                            active.insert(id, download);
                        }
                    }
                    id => bail!("unexpected packet {id} during pack download"),
                }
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
    pub(super) async fn serve_packs(&mut self, cfg: &ListenConfig) -> Result<()> {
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

#[cfg(test)]
mod tests;
