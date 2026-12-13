use crate::protocol::*;

pub mod constants {
    pub const TEXTURE_SHIFT_ACTION_INVALID: i32 = 0;
    pub const TEXTURE_SHIFT_ACTION_INITIALIZE: i32 = 1;
    pub const TEXTURE_SHIFT_ACTION_START: i32 = 2;
    pub const TEXTURE_SHIFT_ACTION_SET_ENABLED: i32 = 3;
    pub const TEXTURE_SHIFT_ACTION_SYNC: i32 = 4;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundTextureShift {
    pub action_id: u8,
    pub collection_name: String,
    pub from_step: String,
    pub to_step: String,
    pub all_steps: Vec<String>,
    pub current_length_ticks: u64,
    pub total_length_ticks: u64,
    pub enabled: bool,
}

impl Packet for ClientBoundTextureShift {
    const ID: u32 = 336;
}

impl Wire for ClientBoundTextureShift {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.action_id)?;
        io.string(&mut self.collection_name)?;
        io.string(&mut self.from_step)?;
        io.string(&mut self.to_step)?;
        io.slice(&mut self.all_steps, |v, io| io.string(v))?;
        io.var_u64(&mut self.current_length_ticks)?;
        io.var_u64(&mut self.total_length_ticks)?;
        io.bool(&mut self.enabled)?;
        Ok(())
    }
}
