use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Transfer {
    pub address: String,
    pub port: u16,
    pub reload_world: bool,
    pub gathering_join_info: Option<GatheringJoinInfo>,
    pub ui_options: Option<TransferUIOptions>,
}

impl Packet for Transfer {
    const ID: u32 = 85;
}

impl Wire for Transfer {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.address)?;
        io.u16(&mut self.port)?;
        io.bool(&mut self.reload_world)?;
        io.optional(&mut self.gathering_join_info, Wire::marshal)?;
        io.optional(&mut self.ui_options, Wire::marshal)?;
        Ok(())
    }
}
