use crate::protocol::*;

pub mod constants {
    pub const TITLE_ACTION_CLEAR: i32 = 0;
    pub const TITLE_ACTION_RESET: i32 = 1;
    pub const TITLE_ACTION_SET_TITLE: i32 = 2;
    pub const TITLE_ACTION_SET_SUBTITLE: i32 = 3;
    pub const TITLE_ACTION_SET_ACTION_BAR: i32 = 4;
    pub const TITLE_ACTION_SET_DURATIONS: i32 = 5;
    pub const TITLE_ACTION_TITLE_TEXT_OBJECT: i32 = 6;
    pub const TITLE_ACTION_SUBTITLE_TEXT_OBJECT: i32 = 7;
    pub const TITLE_ACTION_ACTIONBAR_TEXT_OBJECT: i32 = 8;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetTitle {
    pub action_type: i32,
    pub text: String,
    pub fade_in_duration: i32,
    pub remain_duration: i32,
    pub fade_out_duration: i32,
    pub xuid: String,
    pub platform_online_id: String,
    pub filtered_message: String,
}

impl Packet for SetTitle {
    const ID: u32 = 88;
}

impl Wire for SetTitle {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.action_type)?;
        io.string(&mut self.text)?;
        io.var_i32(&mut self.fade_in_duration)?;
        io.var_i32(&mut self.remain_duration)?;
        io.var_i32(&mut self.fade_out_duration)?;
        io.string(&mut self.xuid)?;
        io.string(&mut self.platform_online_id)?;
        io.string(&mut self.filtered_message)?;
        Ok(())
    }
}
