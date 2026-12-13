use super::*;
use crate::nbt::Encoding;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bitset(pub [u8; 17]);
impl Wire for Bitset {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        ensure!(self.0[16] & 0xe0 == 0, "actor flag overflow");
        let mut end = 0;
        for group in 0..19 {
            let mut b = 0;
            for j in 0..7 {
                let i = group * 7 + j;
                b |= ((self.0[i / 8] >> (i % 8)) & 1) << j;
            }
            if b != 0 {
                end = group;
            }
        }
        if io.reading() {
            self.0.fill(0);
        }
        for group in 0..19 {
            let mut b = if group < end { 128 } else { 0 };
            for j in 0..7 {
                let i = group * 7 + j;
                b |= ((self.0[i / 8] >> (i % 8)) & 1) << j;
            }
            io.u8(&mut b)?;
            for j in 0..7 {
                let i = group * 7 + j;
                self.0[i / 8] |= ((b >> j) & 1) << (i % 8);
            }
            if b < 128 {
                return Ok(());
            }
        }
        bail!("unterminated bitset")
    }
}
impl Wire for SubChunkOffset {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.iter_mut().try_for_each(|b| io.i8(b))
    }
}
impl Wire for HeightMap {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        for row in self {
            let mut n = 16;
            io.var_u32(&mut n)?;
            ensure!(n == 16, "invalid height map");
            for x in row {
                io.i8(x)?;
            }
        }
        Ok(())
    }
}
impl Io<'_> {
    pub(super) fn event_type(&mut self, v: &mut EventData) -> Result<()> {
        let mut k = v.kind() as i32;
        self.var_i32(&mut k)?;
        if self.reading() {
            *v = EventData::from_kind(k as u32)?;
        }
        Ok(())
    }
    pub(super) fn event_ordinal(&mut self, v: &mut EventData) -> Result<()> {
        let mut k = v.ordinal()?;
        self.var_u32(&mut k)
    }
    pub(super) fn ability_value(&mut self, v: &mut Value) -> Result<()> {
        let (mut k, mut b, mut f) = match v {
            Value::Bool(b) => (1, *b, 0.),
            Value::Float(f) => (2, false, *f),
            _ if self.reading() => (0, false, 0.),
            _ => bail!("invalid ability"),
        };
        self.u8(&mut k)?;
        self.bool(&mut b)?;
        self.f32(&mut f)?;
        *v = match k {
            1 => Value::Bool(b),
            2 => Value::Float(f),
            _ => bail!("invalid ability"),
        };
        Ok(())
    }
    pub(super) fn stack_request_item_descriptor_count(
        &mut self,
        x: &mut ItemDescriptorCount,
    ) -> Result<()> {
        let mut k = x.descriptor.kind();
        let mut legacy = k as u8;
        self.var_u32(&mut k)?;
        self.u8(&mut legacy)?;
        if self.reading() {
            x.descriptor = ItemDescriptor::from_kind(k)?;
        }
        x.descriptor.marshal(self)?;
        let mut count = x.count as u16;
        self.u16(&mut count)?;
        x.count = count.into();
        Ok(())
    }
}
impl Wire for ItemDescriptorCount {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut k = self.descriptor.kind();
        let mut tag = k.min(1);
        io.var_u32(&mut tag)?;
        ensure!(tag <= 1, "invalid descriptor");
        if tag == 1 {
            k = io.enum_name(k as usize, &["", "name", "tags", "item_tag"])? as u32;
        } else {
            k = 0;
        }
        if io.reading() {
            self.descriptor = ItemDescriptor::from_kind(k)?;
        }
        if let ItemDescriptor::MoLangItemDescriptor(d) = &mut self.descriptor {
            io.string(&mut d.expression)?;
        } else {
            self.descriptor.marshal(io)?;
        }
        if k != 1 {
            io.var_i32(&mut 32767)?;
        }
        io.var_i32(&mut self.count)
    }
}
impl Wire for MaterialReducer {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let x = &mut self.input_item;
        let mut id = (x.network_id << 16) | (x.metadata_value & 65535) as i32;
        io.var_i32(&mut id)?;
        x.network_id = id >> 16;
        x.metadata_value = id as u32 & 65535;
        io.slice(&mut self.outputs, Wire::marshal)
    }
}
impl Wire for GameRule {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.bool(&mut self.can_be_modified_by_player)?;
        let mut k = match self.value {
            Value::End => 0,
            Value::Bool(_) => 1,
            Value::Uint(_) => 2,
            Value::Float(_) => 3,
            _ => bail!("invalid rule"),
        };
        io.var_u32(&mut k)?;
        if io.reading() {
            self.value = match k {
                0 => Value::End,
                1 => Value::Bool(false),
                2 => Value::Uint(0),
                3 => Value::Float(0.),
                _ => bail!("invalid rule"),
            };
        }
        match &mut self.value {
            Value::End => Ok(()),
            Value::Bool(v) => io.bool(v),
            Value::Uint(v) => io.u32(v),
            Value::Float(v) => io.f32(v),
            _ => bail!("invalid rule"),
        }
    }
}
impl Wire for PackSetting {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        let mut k = match self.value {
            Value::End | Value::Float(_) => 0,
            Value::Bool(_) => 1,
            Value::String(_) => 2,
            Value::Strings(_) => 3,
            _ => bail!("invalid setting"),
        };
        io.var_u32(&mut k)?;
        if io.reading() {
            self.value = match k {
                0 => Value::Float(0.),
                1 => Value::Bool(false),
                2 => Value::String(String::new()),
                3 => Value::Strings(vec![]),
                _ => bail!("invalid setting"),
            };
        }
        match &mut self.value {
            Value::Float(v) => io.f32(v),
            Value::Bool(v) => io.bool(v),
            Value::String(v) => io.string(v),
            Value::Strings(v) => io.slice(v, |v, io| io.string(v)),
            _ => bail!("invalid setting"),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Metadata {
    Byte(u8),
    Short(i16),
    Int(i32),
    Float(f32),
    String(String),
    Compound(Compound),
    BlockPos(BlockPos),
    Long(i64),
    Vec3(Vec3),
}
impl Default for Metadata {
    fn default() -> Self {
        Self::Byte(0)
    }
}
impl Wire for Metadata {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut k = match self {
            Self::Byte(_) => 0,
            Self::Short(_) => 1,
            Self::Int(_) => 2,
            Self::Float(_) => 3,
            Self::String(_) => 4,
            Self::Compound(_) => 5,
            Self::BlockPos(_) => 6,
            Self::Long(_) => 7,
            Self::Vec3(_) => 8,
        };
        io.var_u32(&mut k)?;
        io.u8(&mut (k as u8))?;
        if io.reading() {
            *self = match k {
                0 => Self::Byte(0),
                1 => Self::Short(0),
                2 => Self::Int(0),
                3 => Self::Float(0.),
                4 => Self::String(String::new()),
                5 => Self::Compound(Compound::new()),
                6 => Self::BlockPos([0; 3]),
                7 => Self::Long(0),
                8 => Self::Vec3([0.; 3]),
                _ => bail!("unknown metadata type"),
            };
        }
        match self {
            Self::Byte(v) => io.u8(v),
            Self::Short(v) => io.i16(v),
            Self::Int(v) => io.var_i32(v),
            Self::Float(v) => io.f32(v),
            Self::String(v) => io.string(v),
            Self::Compound(v) => io.nbt(v),
            Self::BlockPos(v) => io.block_pos(v),
            Self::Long(v) => io.var_i64(v),
            Self::Vec3(v) => io.vec3(v),
        }
    }
}
impl Wire for EntityMetadata {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut n = self.len().try_into()?;
        io.var_u32(&mut n)?;
        ensure!(n as usize <= io.slice_limit, "metadata limit");
        if io.reading() {
            self.clear();
            for _ in 0..n {
                let mut key = 0;
                io.var_u32(&mut key)?;
                let mut v = Metadata::default();
                v.marshal(io)?;
                self.insert(key, v);
            }
        } else {
            for (&mut_key, v) in self {
                let mut key = mut_key;
                io.var_u32(&mut key)?;
                v.marshal(io)?;
            }
        }
        Ok(())
    }
}
struct UserData<'a> {
    nbt: &'a mut Compound,
    placed: &'a mut Vec<String>,
    broken: &'a mut Vec<String>,
    tick: &'a mut i64,
}
impl UserData<'_> {
    fn marshal(&mut self, io: &mut Io, present: bool, shield: bool) -> Result<()> {
        let mut blob = Vec::new();
        if io.reading() {
            io.byte_slice(&mut blob)?;
        }
        if !present {
            if !io.reading() {
                io.byte_slice(&mut blob)?;
            }
            return Ok(());
        }
        let mut inner = if io.reading() {
            Io::reader(&blob)
        } else {
            Io::writer()
        };
        let mut len = if self.nbt.is_empty() { 0 } else { -1 };
        inner.i16(&mut len)?;
        if len == -1 {
            let mut version = 1;
            inner.u8(&mut version)?;
            ensure!(version == 1, "unknown item NBT version");
        }
        if len != 0 {
            inner.compound(self.nbt, Encoding::LittleEndian)?;
        }
        inner.slice_u32(self.placed, |v, io| io.string_utf(v))?;
        inner.slice_u32(self.broken, |v, io| io.string_utf(v))?;
        if shield {
            inner.i64(self.tick)?;
        }
        if !io.reading() {
            io.byte_slice(&mut inner.finish())?;
        }
        Ok(())
    }
}
impl ItemStack {
    fn user_data(&mut self, io: &mut Io) -> Result<()> {
        UserData {
            nbt: &mut self.nbt_data,
            placed: &mut self.can_be_placed_on,
            broken: &mut self.can_break,
            tick: &mut self.blocking_tick,
        }
        .marshal(
            io,
            self.item_type.network_id != 0,
            self.item_type.network_id == io.shield_id,
        )
    }
}
impl Wire for ItemStack {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.item_type.network_id)?;
        io.u16(&mut self.count)?;
        io.var_u32(&mut self.item_type.metadata_value)?;
        io.var_i32(&mut self.block_runtime_id)?;
        self.user_data(io)
    }
}
impl Wire for ItemInstance {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let s = &mut self.stack;
        let mut id = s.item_type.network_id as i16;
        io.i16(&mut id)?;
        s.item_type.network_id = id.into();
        io.u16(&mut s.count)?;
        io.var_u32(&mut s.item_type.metadata_value)?;
        let mut present = self.stack_network_id != 0;
        io.bool(&mut present)?;
        if present {
            io.var_i32(&mut self.stack_network_id)?;
        }
        let mut block = s.block_runtime_id as u32;
        io.var_u32(&mut block)?;
        s.block_runtime_id = block as i32;
        s.user_data(io)
    }
}
impl Wire for StackRequestItem {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut kind = u32::from(!self.identifier.is_empty());
        io.var_u32(&mut kind)?;
        io.u8(&mut (kind as u8))?;
        ensure!(kind <= 1, "invalid item kind");
        if kind != 0 {
            io.string(&mut self.identifier)?;
            let mut meta = self.metadata_value as i32;
            io.var_i32(&mut meta)?;
            self.metadata_value = meta as u32;
        }
        io.u16(&mut self.count)?;
        let mut block = self.block_runtime_id as u32;
        io.var_u32(&mut block)?;
        self.block_runtime_id = block as i32;
        UserData {
            nbt: &mut self.nbt_data,
            placed: &mut self.can_be_placed_on,
            broken: &mut self.can_break,
            tick: &mut self.blocking_tick,
        }
        .marshal(io, kind != 0, self.identifier == "minecraft:shield")
    }
}
