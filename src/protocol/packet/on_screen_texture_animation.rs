use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OnScreenTextureAnimation {
    pub animation_type: u32,
}

impl Packet for OnScreenTextureAnimation {
    const ID: u32 = 130;
}

impl Wire for OnScreenTextureAnimation {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.animation_type)?;
        Ok(())
    }
}
