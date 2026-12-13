use crate::protocol::{Io, RawPacket, Wire};
use anyhow::{Context, Result, bail, ensure};
use ctr::cipher::{KeyIvInit, StreamCipher};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u16)]
pub enum Compression {
    #[default]
    Deflate = 0,
    Snappy = 1,
    None = 0xffff,
}
impl TryFrom<u16> for Compression {
    type Error = anyhow::Error;
    fn try_from(n: u16) -> Result<Self> {
        match n {
            0 => Ok(Self::Deflate),
            1 => Ok(Self::Snappy),
            65535 => Ok(Self::None),
            _ => bail!("unknown compression {n}"),
        }
    }
}
struct Encryption {
    key: [u8; 32],
    counter: u64,
    stream: ctr::Ctr128BE<aes::Aes256>,
}
impl Encryption {
    fn new(key: [u8; 32]) -> Self {
        let mut iv = [0; 16];
        iv[..12].copy_from_slice(&key[..12]);
        iv[15] = 2;
        Self {
            key,
            counter: 0,
            stream: ctr::Ctr128BE::new(&key.into(), &iv.into()),
        }
    }
    fn checksum(&mut self, b: &[u8]) -> [u8; 8] {
        let hash = Sha256::new()
            .chain_update(self.counter.to_le_bytes())
            .chain_update(b)
            .chain_update(self.key)
            .finalize();
        self.counter = self.counter.wrapping_add(1);
        hash[..8].try_into().unwrap()
    }
}
pub struct BatchCodec {
    pub header: Vec<u8>,
    pub compression: Option<(Compression, usize)>,
    pub max_size: usize,
    pub max_packets: usize,
    send: Option<Encryption>,
    recv: Option<Encryption>,
}
impl Default for BatchCodec {
    fn default() -> Self {
        Self {
            header: Vec::new(),
            compression: None,
            max_size: 16 << 20,
            max_packets: 812,
            send: None,
            recv: None,
        }
    }
}
impl BatchCodec {
    pub fn enable_encryption(&mut self, key: [u8; 32]) {
        self.send = Some(Encryption::new(key));
        self.recv = Some(Encryption::new(key));
    }
    pub fn encode(&mut self, packets: &[RawPacket]) -> Result<Vec<u8>> {
        let mut io = Io::writer();
        for packet in packets {
            let header = packet.header.encode()?;
            io.var_u32(&mut (header.len() + packet.payload.len()).try_into()?)?;
            io.write(&header);
            io.write(&packet.payload);
        }
        let data = io.finish();
        let mut out = self.header.clone();
        if let Some((alg, threshold)) = self.compression {
            let mode = if data.len() < threshold {
                Compression::None
            } else {
                alg
            };
            out.push(mode as u8);
            match mode {
                Compression::None => out.extend(data),
                Compression::Deflate => {
                    let mut encoder =
                        flate2::write::DeflateEncoder::new(&mut out, flate2::Compression::fast());
                    encoder.write_all(&data)?;
                    encoder.finish()?;
                }
                Compression::Snappy => out.extend(snap::raw::Encoder::new().compress_vec(&data)?),
            }
        } else {
            out.extend(data)
        }
        if let Some(cipher) = self.send.as_mut() {
            let start = self.header.len();
            let digest = cipher.checksum(&out[start..]);
            out.extend(digest);
            cipher.stream.apply_keystream(&mut out[start..]);
        }
        Ok(out)
    }
    pub fn decode(&mut self, frame: &[u8]) -> Result<Vec<RawPacket>> {
        let mut data = frame
            .strip_prefix(&self.header[..])
            .context("unexpected batch header")?
            .to_vec();
        if let Some(cipher) = self.recv.as_mut() {
            ensure!(data.len() >= 8, "missing batch checksum");
            cipher.stream.apply_keystream(&mut data);
            let n = data.len() - 8;
            ensure!(
                cipher.checksum(&data[..n]) == data[n..],
                "incorrect batch checksum"
            );
            data.truncate(n);
        }
        if let Some((alg, _)) = self.compression {
            let (&tag, content) = data.split_first().context("missing compression tag")?;
            ensure!(
                tag == 255 || tag == alg as u8,
                "unexpected compression tag {tag}"
            );
            data = match tag {
                0 => {
                    let mut out = Vec::new();
                    flate2::read::DeflateDecoder::new(content)
                        .take(self.max_size.saturating_add(1) as u64)
                        .read_to_end(&mut out)?;
                    out
                }
                1 => {
                    ensure!(
                        snap::raw::decompress_len(content)? <= self.max_size,
                        "snappy batch too large"
                    );
                    snap::raw::Decoder::new().decompress_vec(content)?
                }
                _ => content.to_owned(),
            };
        }
        ensure!(data.len() <= self.max_size, "batch too large");
        let mut io = Io::reader(&data);
        let mut packets = Vec::new();
        while io.remaining() != 0 {
            ensure!(
                packets.len() < self.max_packets,
                "too many packets in batch"
            );
            let mut size = 0;
            io.var_u32(&mut size)?;
            packets.push(RawPacket::decode(io.take(size as usize)?)?);
        }
        Ok(packets)
    }
}
