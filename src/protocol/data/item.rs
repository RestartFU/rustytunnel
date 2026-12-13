use crate::nbt::Encoding;
use crate::protocol::*;

pub mod constants {
    pub const ITEM_ENTRY_VERSION_LEGACY: i32 = 0;
    pub const ITEM_ENTRY_VERSION_DATA_DRIVEN: i32 = 1;
    pub const ITEM_ENTRY_VERSION_NONE: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemInstance {
    pub stack_network_id: i32,
    pub stack: ItemStack,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemStack {
    pub item_type: ItemType,
    pub block_runtime_id: i32,
    pub count: u16,
    pub nbt_data: Compound,
    pub can_be_placed_on: Vec<String>,
    pub can_break: Vec<String>,
    pub blocking_tick: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StackRequestItem {
    pub identifier: String,
    pub metadata_value: u32,
    pub block_runtime_id: i32,
    pub count: u16,
    pub nbt_data: Compound,
    pub can_be_placed_on: Vec<String>,
    pub can_break: Vec<String>,
    pub blocking_tick: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemType {
    pub network_id: i32,
    pub metadata_value: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemEntry {
    pub name: String,
    pub runtime_id: i16,
    pub component_based: bool,
    pub version: i32,
    pub data: Compound,
}

impl Wire for ItemEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.i16(&mut self.runtime_id)?;
        io.bool(&mut self.component_based)?;
        io.var_i32(&mut self.version)?;
        io.nbt(&mut self.data)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaterialReducerOutput {
    pub network_id: i32,
    pub count: i32,
}

impl Wire for MaterialReducerOutput {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.network_id)?;
        io.var_i32(&mut self.count)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaterialReducer {
    pub input_item: ItemType,
    pub outputs: Vec<MaterialReducerOutput>,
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
