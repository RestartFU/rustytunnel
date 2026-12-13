use super::*;
use std::io::{Cursor, Write};
use zip::{ZipWriter, write::SimpleFileOptions};

struct Scripted;

#[async_trait::async_trait]
impl Transport for Scripted {
    async fn send(&self, _: &[u8]) -> Result<()> {
        Ok(())
    }
    async fn receive(&self) -> Result<Vec<u8>> {
        bail!("unexpected read")
    }
    async fn close(&self) -> Result<()> {
        Ok(())
    }
}

fn make_pack() -> Result<Pack> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    archive.start_file("manifest.json", SimpleFileOptions::default())?;
    let manifest = serde_json::json!({"header":{"uuid":Uuid::new_v4(),"version":[1,0,0]}});
    archive.write_all(manifest.to_string().as_bytes())?;
    Pack::read(archive.finish()?.into_inner())
}

#[tokio::test]
async fn interleaved_pack_downloads() -> Result<()> {
    let mut client = Conn::new(Scripted, Phase::Client);
    let packets = &mut client.reader.get_mut().pending;
    let packs = [make_pack()?, make_pack()?];
    let info = ResourcePacksInfo {
        texture_packs: packs.iter().map(Pack::info).collect(),
        ..Default::default()
    };
    for pack in &packs {
        packets.push_back(pack.data_info(64)?.to_packet()?);
    }
    for index in 0..packs
        .iter()
        .map(|p| p.bytes().len().div_ceil(64))
        .max()
        .unwrap()
    {
        for pack in packs.iter().rev() {
            if let Some(chunk) = pack.bytes().chunks(64).nth(index) {
                packets.push_back(
                    ResourcePackChunkData {
                        uuid: pack.identifier(),
                        chunk_index: index as u32,
                        data_offset: (index * 64) as u64,
                        data: chunk.to_vec(),
                    }
                    .to_packet()?,
                );
            }
        }
    }
    packets.push_back(
        ResourcePackStack {
            texture_packs: packs.iter().map(Pack::stack_entry).collect(),
            ..Default::default()
        }
        .to_packet()?,
    );
    client.receive_packs(info, &Dialer::default()).await?;
    assert_eq!(client.packs.len(), 2);
    for pack in packs {
        assert!(client.packs.iter().any(|p| p.checksum() == pack.checksum()));
    }
    Ok(())
}
