use crate::protocol::*;

pub mod constants {
    pub const HUD_ELEMENT_PAPER_DOLL: i32 = 0;
    pub const HUD_ELEMENT_ARMOUR: i32 = 1;
    pub const HUD_ELEMENT_TOOL_TIPS: i32 = 2;
    pub const HUD_ELEMENT_TOUCH_CONTROLS: i32 = 3;
    pub const HUD_ELEMENT_CROSSHAIR: i32 = 4;
    pub const HUD_ELEMENT_HOT_BAR: i32 = 5;
    pub const HUD_ELEMENT_HEALTH: i32 = 6;
    pub const HUD_ELEMENT_PROGRESS_BAR: i32 = 7;
    pub const HUD_ELEMENT_HUNGER: i32 = 8;
    pub const HUD_ELEMENT_AIR_BUBBLES: i32 = 9;
    pub const HUD_ELEMENT_HORSE_HEALTH: i32 = 10;
    pub const HUD_ELEMENT_STATUS_EFFECTS: i32 = 11;
    pub const HUD_ELEMENT_ITEM_TEXT: i32 = 12;
    pub const HUD_VISIBILITY_HIDE: i32 = 0;
    pub const HUD_VISIBILITY_RESET: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetHud {
    pub elements: Vec<i32>,
    pub visibility: i32,
}

impl Packet for SetHud {
    const ID: u32 = 308;
}

impl Wire for SetHud {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.elements, |v, io| io.var_i32(v))?;
        io.var_i32(&mut self.visibility)?;
        Ok(())
    }
}
