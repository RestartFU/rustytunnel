use crate::protocol::*;

pub mod constants {
    pub const GRAPHICS_MODE_SIMPLE: i32 = 0;
    pub const GRAPHICS_MODE_FANCY: i32 = 1;
    pub const GRAPHICS_MODE_ADVANCED: i32 = 2;
    pub const GRAPHICS_MODE_RAY_TRACED: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateClientOptions {
    pub graphics_mode: Option<u8>,
    pub filter_profanity: Option<bool>,
}

impl Packet for UpdateClientOptions {
    const ID: u32 = 323;
}

impl Wire for UpdateClientOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.graphics_mode, |v, io| io.u8(v))?;
        io.optional(&mut self.filter_profanity, |v, io| io.bool(v))?;
        Ok(())
    }
}
