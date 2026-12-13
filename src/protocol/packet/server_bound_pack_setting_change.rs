use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerBoundPackSettingChange {
    pub pack_id: Uuid,
    pub pack_setting: PackSetting,
}

impl Packet for ServerBoundPackSettingChange {
    const ID: u32 = 329;
}

impl Wire for ServerBoundPackSettingChange {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.pack_id)?;
        self.pack_setting.marshal(io)?;
        Ok(())
    }
}
