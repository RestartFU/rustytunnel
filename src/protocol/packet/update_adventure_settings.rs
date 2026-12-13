use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateAdventureSettings {
    pub no_pv_m: bool,
    pub no_mv_p: bool,
    pub immutable_world: bool,
    pub show_name_tags: bool,
    pub auto_jump: bool,
}

impl Packet for UpdateAdventureSettings {
    const ID: u32 = 188;
}

impl Wire for UpdateAdventureSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.no_pv_m)?;
        io.bool(&mut self.no_mv_p)?;
        io.bool(&mut self.immutable_world)?;
        io.bool(&mut self.show_name_tags)?;
        io.bool(&mut self.auto_jump)?;
        Ok(())
    }
}
