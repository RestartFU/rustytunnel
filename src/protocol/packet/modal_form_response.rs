use crate::protocol::*;

pub mod constants {
    pub const MODAL_FORM_CANCEL_REASON_USER_CLOSED: i32 = 0;
    pub const MODAL_FORM_CANCEL_REASON_USER_BUSY: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModalFormResponse {
    pub form_id: u32,
    pub response_data: Option<Vec<u8>>,
    pub cancel_reason: Option<u8>,
}

impl Packet for ModalFormResponse {
    const ID: u32 = 101;
}

impl Wire for ModalFormResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.form_id)?;
        io.optional(&mut self.response_data, |v, io| io.byte_slice(v))?;
        io.optional(&mut self.cancel_reason, |v, io| io.u8(v))?;
        Ok(())
    }
}
