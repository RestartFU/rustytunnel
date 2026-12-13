use crate::protocol::*;

pub mod constants {
    pub const TEXT_TYPE_RAW: i32 = 0;
    pub const TEXT_TYPE_CHAT: i32 = 1;
    pub const TEXT_TYPE_TRANSLATION: i32 = 2;
    pub const TEXT_TYPE_POPUP: i32 = 3;
    pub const TEXT_TYPE_JUKEBOX_POPUP: i32 = 4;
    pub const TEXT_TYPE_TIP: i32 = 5;
    pub const TEXT_TYPE_SYSTEM: i32 = 6;
    pub const TEXT_TYPE_WHISPER: i32 = 7;
    pub const TEXT_TYPE_ANNOUNCEMENT: i32 = 8;
    pub const TEXT_TYPE_OBJECT_WHISPER: i32 = 9;
    pub const TEXT_TYPE_OBJECT: i32 = 10;
    pub const TEXT_TYPE_OBJECT_ANNOUNCEMENT: i32 = 11;
    pub const TEXT_CATEGORY_MESSAGE_ONLY: i32 = 0;
    pub const TEXT_CATEGORY_AUTHORED_MESSAGE: i32 = 1;
    pub const TEXT_CATEGORY_MESSAGE_WITH_PARAMETERS: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Text {
    pub text_type: u8,
    pub needs_translation: bool,
    pub source_name: String,
    pub message: String,
    pub parameters: Vec<String>,
    pub queue: bool,
    pub xuid: String,
    pub platform_chat_id: String,
    pub filtered_message: Option<String>,
}

impl Packet for Text {
    const ID: u32 = 9;
}

impl Wire for Text {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.needs_translation)?;
        let mut category = match self.text_type {
            1 | 7 | 8 => 1,
            2..=4 => 2,
            _ => 0,
        };
        io.u8(&mut category)?;
        io.u8(&mut self.text_type)?;
        ensure!(self.text_type <= 11, "invalid text type");
        if matches!(self.text_type, 1 | 7 | 8) {
            io.string(&mut self.source_name)?;
            ensure!(self.source_name.len() <= 256, "source name too long");
        }
        io.string(&mut self.message)?;
        ensure!(
            (1..=65536).contains(&self.message.len()),
            "invalid message length"
        );
        if matches!(self.text_type, 2..=4) {
            io.slice(&mut self.parameters, |v, io| io.string(v))?;
            ensure!(self.parameters.len() <= 4, "too many parameters");
            io.bool(&mut self.queue)?;
        }
        io.string(&mut self.xuid)?;
        io.string(&mut self.platform_chat_id)?;
        io.optional(&mut self.filtered_message, |v, io| io.string(v))?;
        ensure!(
            self.xuid.len() <= 64
                && self.platform_chat_id.len() <= 256
                && self
                    .filtered_message
                    .as_ref()
                    .is_none_or(|m| m.len() <= 65536),
            "text field too long"
        );
        Ok(())
    }
}
