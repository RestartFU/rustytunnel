use crate::protocol::*;

pub mod constants {
    pub const EMOTE_FLAG_SERVER_SIDE: i32 = 1;
    pub const EMOTE_FLAG_MUTE_CHAT: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Emote {
    pub entity_runtime_id: u64,
    pub emote_length: u32,
    pub emote_id: String,
    pub xuid: String,
    pub platform_id: String,
    pub flags: u8,
}

impl Packet for Emote {
    const ID: u32 = 138;
}

impl Wire for Emote {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u64(&mut self.entity_runtime_id)?;
        io.string(&mut self.emote_id)?;
        io.var_u32(&mut self.emote_length)?;
        io.string(&mut self.xuid)?;
        io.string(&mut self.platform_id)?;
        io.u8(&mut self.flags)?;
        Ok(())
    }
}
