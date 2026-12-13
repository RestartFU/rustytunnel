use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DebugInfo {
    pub player_unique_id: i64,
    pub data: Vec<u8>,
}

impl Packet for DebugInfo {
    const ID: u32 = 155;
}

impl Wire for DebugInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.player_unique_id)?;
        io.byte_slice(&mut self.data)?;
        Ok(())
    }
}
