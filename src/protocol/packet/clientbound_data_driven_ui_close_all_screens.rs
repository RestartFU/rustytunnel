use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundDataDrivenUICloseScreen {
    pub form_id: Option<u32>,
}

impl Packet for ClientBoundDataDrivenUICloseScreen {
    const ID: u32 = 334;
}

impl Wire for ClientBoundDataDrivenUICloseScreen {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.form_id, |v, io| io.u32(v))?;
        Ok(())
    }
}
