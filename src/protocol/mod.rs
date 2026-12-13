use crate::nbt::{Compound, Value};
use anyhow::{Context, Result, bail, ensure};
use std::collections::BTreeMap;
use uuid::Uuid;

mod io;
pub use io::*;
pub mod constants;
mod types;
pub use types::*;
mod special;
mod unions;
pub use unions::*;
mod values;
pub use values::*;
mod registry;
pub use registry::*;
pub const CURRENT_PROTOCOL: i32 = 2259;
pub const CURRENT_VERSION: &str = "1.26.70";

pub type Vec3 = [f32; 3];
pub type Vec2 = [f32; 2];
pub type BlockPos = [i32; 3];
pub type ChunkPos = [i32; 2];
pub type SubChunkPos = [i32; 3];
pub type SubChunkOffset = [i8; 3];
pub type HeightMap = [[i8; 16]; 16];
pub type Rgba = [u8; 4];
pub type InputFlags = Vec<i32>;
pub type EntityMetadata = BTreeMap<u32, Metadata>;

pub trait Wire: Default + Clone {
    fn marshal(&mut self, io: &mut Io) -> Result<()>;
    fn encode(&self) -> Result<Vec<u8>> {
        let mut io = Io::writer();
        self.clone().marshal(&mut io)?;
        Ok(io.finish())
    }
    fn decode(b: &[u8]) -> Result<Self> {
        Self::decode_with_limit(b, 1024)
    }
    fn decode_with_limit(b: &[u8], slice_limit: usize) -> Result<Self> {
        let mut io = Io::reader(b);
        io.slice_limit = slice_limit;
        let mut v = Self::default();
        v.marshal(&mut io)?;
        ensure!(io.remaining() == 0, "trailing bytes");
        Ok(v)
    }
}
pub trait Packet: Wire + Send + Sync + 'static {
    const ID: u32;
    fn to_packet(&self) -> Result<RawPacket> {
        Ok(RawPacket {
            header: Header {
                id: Self::ID,
                ..Default::default()
            },
            payload: self.encode()?,
        })
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Header {
    pub id: u32,
    pub sender: u8,
    pub target: u8,
}
impl Wire for Header {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        ensure!(
            self.id <= 1023 && self.sender < 4 && self.target < 4,
            "invalid packet header"
        );
        let mut word = self.id | (u32::from(self.sender) << 10) | (u32::from(self.target) << 12);
        io.var_u32(&mut word)?;
        self.id = word & 1023;
        self.sender = ((word >> 10) & 3) as u8;
        self.target = ((word >> 12) & 3) as u8;
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawPacket {
    pub header: Header,
    pub payload: Vec<u8>,
}
impl Wire for RawPacket {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.header.marshal(io)?;
        io.bytes(&mut self.payload)
    }
}
impl RawPacket {
    pub fn parse<P: Packet>(&self) -> Result<P> {
        self.parse_with_limit(1024)
    }
    pub fn parse_with_limit<P: Packet>(&self, limit: usize) -> Result<P> {
        ensure!(
            self.header.id == P::ID,
            "unexpected packet ID {}",
            self.header.id
        );
        P::decode_with_limit(&self.payload, limit)
    }
    pub fn typed(&self) -> Result<AnyPacket> {
        AnyPacket::decode(self.header.id, &self.payload)
    }
}
#[derive(Debug, Clone, Copy)]
pub struct PacketInfo {
    pub id: u32,
    pub name: &'static str,
    pub from_client: bool,
    pub from_server: bool,
}
macro_rules! register {
    ($($name:ident = $id:literal, $client:literal, $server:literal;)+) => {
        $(impl Packet for $name {
            const ID: u32 = $id;
        })+

        pub const PACKETS: &[PacketInfo] = &[$(PacketInfo {
            id: $id,
            name: stringify!($name),
            from_client: $client,
            from_server: $server,
        },)+];

        #[derive(Debug, Clone, PartialEq)]
        pub enum AnyPacket {
            $($name(Box<$name>),)+
            Unknown(u32, Vec<u8>),
        }

        impl AnyPacket {
            pub fn decode(id: u32, payload: &[u8]) -> Result<Self> {
                Self::decode_with_shield(id, payload, 0)
            }

            pub fn decode_with_shield(id: u32, payload: &[u8], shield: i32) -> Result<Self> {
                Self::decode_with_limit(id, payload, shield, 1024)
            }

            pub fn decode_with_limit(id: u32, payload: &[u8], shield: i32, limit: usize) -> Result<Self> {
                let mut io = Io::reader(payload);
                io.shield_id = shield;
                io.slice_limit = limit;
                let packet = match id {
                    $($id => {
                        let mut value = Box::<$name>::default();
                        value.marshal(&mut io).context(stringify!($name))?;
                        Self::$name(value)
                    },)+
                    _ => return Ok(Self::Unknown(id, payload.to_vec())),
                };
                ensure!(io.remaining() == 0, "packet {id} has {} trailing bytes", io.remaining());
                Ok(packet)
            }

            pub fn to_packet(&self) -> Result<RawPacket> {
                self.to_packet_with_shield(0)
            }

            pub fn to_packet_with_shield(&self, shield: i32) -> Result<RawPacket> {
                let mut io = Io::writer();
                io.shield_id = shield;
                let id = match self {
                    $(Self::$name(packet) => {
                        packet.clone().marshal(&mut io)?;
                        $id
                    },)+
                    Self::Unknown(id, data) => {
                        io.write(data);
                        *id
                    }
                };
                Ok(RawPacket {
                    header: Header { id, ..Default::default() },
                    payload: io.finish(),
                })
            }
        }
    };
}
pub(crate) use register;
