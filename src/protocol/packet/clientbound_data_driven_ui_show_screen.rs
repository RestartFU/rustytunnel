use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundDataDrivenUIShowScreen {
    pub screen_id: String,
    pub form_id: u32,
    pub data_instance_id: Option<u32>,
}

impl Packet for ClientBoundDataDrivenUIShowScreen {
    const ID: u32 = 333;
}

impl Wire for ClientBoundDataDrivenUIShowScreen {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.screen_id)?;
        io.u32(&mut self.form_id)?;
        io.optional(&mut self.data_instance_id, |v, io| io.u32(v))?;
        Ok(())
    }
}
