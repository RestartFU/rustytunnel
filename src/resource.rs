use crate::protocol::*;
use anyhow::{Context, Result, ensure};
use bytes::Bytes;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    io::{Cursor, Read},
    path::Path,
};
use uuid::Uuid;
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};
#[derive(Clone)]
pub struct Pack {
    data: Bytes,
    manifest: Value,
    id: Uuid,
    version: String,
    checksum: [u8; 32],
    pub content_key: String,
    pub download_url: String,
}
fn file(data: &[u8], name: &str, max: usize) -> Result<Vec<u8>> {
    let mut archive = ZipArchive::new(Cursor::new(data))?;
    let key = archive
        .file_names()
        .find(|f| {
            f.eq_ignore_ascii_case(name)
                || f.rsplit_once('/')
                    .is_some_and(|(_, n)| n.eq_ignore_ascii_case(name))
        })
        .context("missing pack file")?
        .to_owned();
    let f = archive.by_name(&key)?;
    ensure!(f.size() <= max as u64, "large pack entry");
    let mut buf = Vec::new();
    f.take(max as u64 + 1).read_to_end(&mut buf)?;
    ensure!(buf.len() <= max, "pack file limit");
    Ok(buf)
}
fn zip_directory(dir: &Path, root: &Path, w: &mut ZipWriter<Cursor<Vec<u8>>>) -> Result<()> {
    let mut entries = std::fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(|x| x.file_name());
    for e in entries {
        let path = e.path();
        let ty = e.file_type()?;
        if ty.is_dir() {
            zip_directory(&path, root, w)?;
        } else if ty.is_file() {
            w.start_file(
                path.strip_prefix(root)?
                    .to_string_lossy()
                    .replace('\\', "/"),
                SimpleFileOptions::default(),
            )?;
            std::io::copy(&mut std::fs::File::open(path)?, w)?;
        }
    }
    Ok(())
}
impl Pack {
    pub fn read(data: impl Into<Bytes>) -> Result<Self> {
        let data = data.into();
        let raw = file(&data, "manifest.json", 1 << 20)?;
        let manifest: Value =
            serde_json::from_slice(raw.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&raw))?;
        let header = &manifest["header"];
        let id = header["uuid"]
            .as_str()
            .context("missing pack UUID")?
            .parse()?;
        let version = match &header["version"] {
            Value::String(v) => v.clone(),
            Value::Array(v) if v.len() == 3 => {
                v.iter().map(Value::to_string).collect::<Vec<_>>().join(".")
            }
            _ => anyhow::bail!("invalid version"),
        };
        let checksum = Sha256::digest(&data).into();
        Ok(Self {
            data,
            manifest,
            id,
            version,
            checksum,
            content_key: String::new(),
            download_url: String::new(),
        })
    }
    pub fn read_path(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if path.is_file() {
            return Self::read(std::fs::read(path)?);
        }
        let mut w = ZipWriter::new(Cursor::new(Vec::new()));
        zip_directory(path, path, &mut w)?;
        Self::read(w.finish()?.into_inner())
    }
    pub async fn read_url(client: &reqwest::Client, url: &str, max: usize) -> Result<Self> {
        let mut r = client.get(url).send().await?.error_for_status()?;
        let mut data = Vec::new();
        while let Some(chunk) = r.chunk().await? {
            ensure!(
                chunk.len() <= max - data.len(),
                "download exceeds pack size limit"
            );
            data.extend(chunk);
        }
        let mut p = Self::read(data)?;
        p.download_url = url.into();
        Ok(p)
    }
    pub fn uuid(&self) -> Uuid {
        self.id
    }
    pub fn version(&self) -> &str {
        &self.version
    }
    pub fn name(&self) -> &str {
        self.manifest["header"]["name"].as_str().unwrap_or_default()
    }
    pub fn description(&self) -> &str {
        self.manifest["header"]["description"]
            .as_str()
            .unwrap_or_default()
    }
    pub fn manifest(&self) -> &Value {
        &self.manifest
    }
    pub fn checksum(&self) -> [u8; 32] {
        self.checksum
    }
    pub fn bytes(&self) -> &[u8] {
        &self.data
    }
    pub fn read_file(&self, name: &str, max: usize) -> Result<Vec<u8>> {
        file(&self.data, name, max)
    }
    pub fn has_module(&self, kind: &str) -> bool {
        self.manifest["modules"]
            .as_array()
            .is_some_and(|v| v.iter().any(|m| m["type"] == kind))
    }
    pub fn info(&self) -> TexturePackInfo {
        TexturePackInfo {
            uuid: self.id,
            version: self.version.clone(),
            size: self.data.len() as u64,
            content_key: self.content_key.clone(),
            content_identity: if self.content_key.is_empty() {
                String::new()
            } else {
                self.id.to_string()
            },
            download_url: self.download_url.clone(),
            has_scripts: self.has_module("script"),
            ..Default::default()
        }
    }
    pub fn stack_entry(&self) -> StackResourcePack {
        StackResourcePack {
            uuid: self.id.to_string(),
            version: self.version.clone(),
            ..Default::default()
        }
    }
    pub fn identifier(&self) -> String {
        format!("{}_{}", self.id, self.version)
    }
    pub fn data_info(&self, chunk_size: u32) -> Result<ResourcePackDataInfo> {
        ensure!(chunk_size != 0, "zero chunk size");
        let pack_type = if self.has_module("world_template") {
            8
        } else if self.has_module("data") {
            if self.has_module("resources") { 1 } else { 4 }
        } else if self.has_module("resources") {
            6
        } else {
            7
        };
        Ok(ResourcePackDataInfo {
            uuid: self.identifier(),
            data_chunk_size: chunk_size,
            chunk_count: self.data.len().div_ceil(chunk_size as usize).try_into()?,
            size: self.data.len() as u64,
            hash: self.checksum.to_vec(),
            pack_type,
            ..Default::default()
        })
    }
}
pub const EDUCATION_PACKS: &[(&str, &str)] = &[
    ("d34cfa4b-2ad1-453d-a0db-668b429a3ea0", "1.26.40"),
    ("b41c2785-c512-4a49-af56-3a87afd47c57", "1.21.30"),
    ("a4df0cb3-17be-4163-88d7-fcf7002b935d", "1.21.20"),
    ("d19adffe-a2e1-4b02-8436-ca4583368c89", "1.21.10"),
    ("85d5603d-2824-4b21-8044-34f441f4fce1", "1.21.0"),
    ("e977cd13-0a11-4618-96fb-03dfe9c43608", "1.20.60"),
    ("0674721c-a0aa-41a1-9ba8-1ed33ea3e7ed", "1.20.50"),
    ("0fba4063-dba1-4281-9b89-ff9390653530", "1.0.0"),
    ("44244b83-63dd-44f1-8371-f3afdec4807f", "0.0.1"),
];

#[async_trait::async_trait]
pub trait PackCache: Send + Sync {
    async fn load(&self, info: &TexturePackInfo) -> Result<Option<Pack>>;
    async fn store(&self, pack: &Pack) -> Result<()>;
}
#[derive(Clone, Debug)]
pub struct DirectoryCache(pub std::path::PathBuf);
impl DirectoryCache {
    fn path(&self, id: Uuid, version: &str) -> std::path::PathBuf {
        let version = hex::encode(Sha256::digest(version.as_bytes()));
        self.0.join(format!("{id}_{version}.mcpack"))
    }
}
#[async_trait::async_trait]
impl PackCache for DirectoryCache {
    async fn load(&self, info: &TexturePackInfo) -> Result<Option<Pack>> {
        use tokio::io::AsyncReadExt;
        let f = match tokio::fs::File::open(self.path(info.uuid, &info.version)).await {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        if f.metadata().await?.len() != info.size {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        f.take(info.size.saturating_add(1))
            .read_to_end(&mut bytes)
            .await?;
        let pack = tokio::task::spawn_blocking(move || Pack::read(bytes)).await??;
        Ok(pack.matches(info).then_some(pack))
    }
    async fn store(&self, pack: &Pack) -> Result<()> {
        use tokio::io::AsyncWriteExt;
        tokio::fs::create_dir_all(&self.0).await?;
        let dest = self.path(pack.uuid(), pack.version());
        let tmp = self.0.join(format!("{}.tmp", Uuid::new_v4()));
        let mut f = tokio::fs::File::create_new(&tmp).await?;
        let result = async {
            f.write_all(pack.bytes()).await?;
            f.flush().await?;
            drop(f);
            tokio::fs::rename(&tmp, dest).await
        }
        .await;
        if result.is_err() {
            let _ = tokio::fs::remove_file(tmp).await;
        }
        Ok(result?)
    }
}
impl Pack {
    pub fn matches(&self, info: &TexturePackInfo) -> bool {
        self.id == info.uuid && self.version == info.version && self.data.len() as u64 == info.size
    }
}
