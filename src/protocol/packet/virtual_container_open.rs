use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VirtualContainerOpen {
    pub window_id: u8,
    pub session_id: u64,
    pub title: String,
    pub content: Vec<ItemInstance>,
}

impl Packet for VirtualContainerOpen {
    const ID: u32 = 366;
}

impl Wire for VirtualContainerOpen {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.window_id)?;
        io.var_u64(&mut self.session_id)?;
        io.string(&mut self.title)?;
        io.slice(&mut self.content, |v, io| v.marshal(io))?;
        Ok(())
    }
}
