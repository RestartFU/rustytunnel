use crate::protocol::*;

pub mod constants {
    pub const BOSS_EVENT_SHOW: i32 = 0;
    pub const BOSS_EVENT_REGISTER_PLAYER: i32 = 1;
    pub const BOSS_EVENT_HIDE: i32 = 2;
    pub const BOSS_EVENT_UNREGISTER_PLAYER: i32 = 3;
    pub const BOSS_EVENT_HEALTH_PERCENTAGE: i32 = 4;
    pub const BOSS_EVENT_TITLE: i32 = 5;
    pub const BOSS_EVENT_APPEARANCE_PROPERTIES: i32 = 6;
    pub const BOSS_EVENT_TEXTURE: i32 = 7;
    pub const BOSS_EVENT_REQUEST: i32 = 8;
    pub const BOSS_EVENT_COLOUR_PINK: i32 = 0;
    pub const BOSS_EVENT_COLOUR_BLUE: i32 = 1;
    pub const BOSS_EVENT_COLOUR_RED: i32 = 2;
    pub const BOSS_EVENT_COLOUR_GREEN: i32 = 3;
    pub const BOSS_EVENT_COLOUR_YELLOW: i32 = 4;
    pub const BOSS_EVENT_COLOUR_PURPLE: i32 = 5;
    pub const BOSS_EVENT_COLOUR_REBECCA_PURPLE: i32 = 6;
    pub const BOSS_EVENT_COLOUR_WHITE: i32 = 7;
    pub const BOSS_EVENT_OVERLAY_PROGRESS: i32 = 0;
    pub const BOSS_EVENT_OVERLAY_NOTCHED6: i32 = 1;
    pub const BOSS_EVENT_OVERLAY_NOTCHED10: i32 = 2;
    pub const BOSS_EVENT_OVERLAY_NOTCHED12: i32 = 3;
    pub const BOSS_EVENT_OVERLAY_NOTCHED20: i32 = 4;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BossEvent {
    pub boss_entity_unique_id: i64,
    pub event_type: u8,
    pub boss_bar_title: String,
    pub filtered_boss_bar_title: String,
    pub health_percentage: f32,
    pub colour: u8,
    pub overlay: u8,
}

impl Packet for BossEvent {
    const ID: u32 = 74;
}

impl Wire for BossEvent {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i64(&mut self.boss_entity_unique_id)?;
        io.u8(&mut self.event_type)?;
        io.string(&mut self.boss_bar_title)?;
        io.string(&mut self.filtered_boss_bar_title)?;
        io.f32(&mut self.health_percentage)?;
        io.u8(&mut self.colour)?;
        io.u8(&mut self.overlay)?;
        Ok(())
    }
}
