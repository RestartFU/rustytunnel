use crate::protocol::*;

pub mod constants {
    pub const COMMAND_BLOCK_IMPULSE: i32 = 0;
    pub const COMMAND_BLOCK_REPEATING: i32 = 1;
    pub const COMMAND_BLOCK_CHAIN: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandBlockUpdate {
    pub block: bool,
    pub position: BlockPos,
    pub mode: u32,
    pub needs_redstone: bool,
    pub conditional: bool,
    pub minecart_entity_runtime_id: u64,
    pub command: String,
    pub last_output: String,
    pub name: String,
    pub filtered_name: String,
    pub should_track_output: bool,
    pub tick_delay: u32,
    pub execute_on_first_tick: bool,
    pub last_output_is_raw_message: bool,
}

impl Packet for CommandBlockUpdate {
    const ID: u32 = 78;
}

impl Wire for CommandBlockUpdate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.block)?;
        if self.block {
            io.block_pos(&mut self.position)?;
            io.var_u32(&mut self.mode)?;
            io.bool(&mut self.needs_redstone)?;
            io.bool(&mut self.conditional)?;
        } else {
            io.var_u64(&mut self.minecart_entity_runtime_id)?;
        }
        io.string(&mut self.command)?;
        io.string(&mut self.last_output)?;
        io.string(&mut self.name)?;
        io.string(&mut self.filtered_name)?;
        io.bool(&mut self.should_track_output)?;
        io.u32(&mut self.tick_delay)?;
        io.bool(&mut self.execute_on_first_tick)?;
        io.bool(&mut self.last_output_is_raw_message)?;
        Ok(())
    }
}
