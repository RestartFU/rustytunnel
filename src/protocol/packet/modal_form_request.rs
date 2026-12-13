use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModalFormRequest {
    pub form_id: u32,
    pub form_data: Vec<u8>,
}

impl Packet for ModalFormRequest {
    const ID: u32 = 100;
}

impl Wire for ModalFormRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.form_id)?;
        io.byte_slice(&mut self.form_data)?;
        Ok(())
    }
}
