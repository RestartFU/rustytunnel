use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TickingAreasLoadStatus {
    pub preload: bool,
}

impl Packet for TickingAreasLoadStatus {
    const ID: u32 = 179;
}

impl Wire for TickingAreasLoadStatus {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.preload)?;
        Ok(())
    }
}
