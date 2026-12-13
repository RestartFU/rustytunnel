use crate::protocol::*;

pub mod constants {
    pub const CURSOR_ITEM_DRAG_START: i32 = 0;
    pub const CURSOR_ITEM_DRAG_STOP: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerboundCursorItemDrag {
    pub state: u8,
}

impl Packet for ServerboundCursorItemDrag {
    const ID: u32 = 358;
}

impl Wire for ServerboundCursorItemDrag {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.state)?;
        Ok(())
    }
}
