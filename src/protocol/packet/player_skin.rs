use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerSkin {
    pub uuid: Uuid,
    pub skin: Skin,
    pub new_skin_name: String,
    pub old_skin_name: String,
}

impl Packet for PlayerSkin {
    const ID: u32 = 93;
}

impl Wire for PlayerSkin {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.uuid)?;
        self.skin.marshal(io)?;
        io.string(&mut self.new_skin_name)?;
        io.string(&mut self.old_skin_name)?;
        Ok(())
    }
}
