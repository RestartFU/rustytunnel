use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockEntry {
    pub name: String,
    pub properties: Compound,
}

impl Wire for BlockEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.nbt(&mut self.properties)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockChangeEntry {
    pub block_pos: BlockPos,
    pub block_runtime_id: u32,
    pub flags: u32,
    pub synced_update_entity_unique_id: u64,
    pub synced_update_type: u32,
}

impl Wire for BlockChangeEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.block_pos(&mut self.block_pos)?;
        io.var_u32(&mut self.block_runtime_id)?;
        io.var_u32(&mut self.flags)?;
        io.var_u64(&mut self.synced_update_entity_unique_id)?;
        io.var_u32(&mut self.synced_update_type)?;
        Ok(())
    }
}
