use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToastRequest {
    pub title: String,
    pub message: String,
}

impl Packet for ToastRequest {
    const ID: u32 = 186;
}

impl Wire for ToastRequest {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.title)?;
        io.string(&mut self.message)?;
        Ok(())
    }
}
