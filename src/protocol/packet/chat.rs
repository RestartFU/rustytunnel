use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chat {
    pub signed_chat: SignedChat,
    pub room_id: Option<String>,
    pub formatting: Option<ChatFormatting>,
}

impl Packet for Chat {
    const ID: u32 = 361;
}

impl Wire for Chat {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.signed_chat.marshal(io)?;
        io.optional(&mut self.room_id, |v, io| io.string(v))?;
        io.optional(&mut self.formatting, Wire::marshal)?;
        Ok(())
    }
}
