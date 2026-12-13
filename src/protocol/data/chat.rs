use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignedChat {
    pub key_id: String,
    pub sender_id: String,
    pub message_id: String,
    pub scan_text: String,
    pub redacted_text: String,
    pub author_name: String,
    pub signature: String,
}

impl Wire for SignedChat {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.key_id)?;
        io.string(&mut self.sender_id)?;
        io.string(&mut self.message_id)?;
        io.string(&mut self.scan_text)?;
        io.string(&mut self.redacted_text)?;
        io.string(&mut self.author_name)?;
        io.string(&mut self.signature)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatFormatting {
    pub name_prefix: Option<String>,
    pub name_postfix: Option<String>,
    pub message_prefix: Option<String>,
    pub message_postfix: Option<String>,
}

impl Wire for ChatFormatting {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.name_prefix, |v, io| io.string(v))?;
        io.optional(&mut self.name_postfix, |v, io| io.string(v))?;
        io.optional(&mut self.message_prefix, |v, io| io.string(v))?;
        io.optional(&mut self.message_postfix, |v, io| io.string(v))?;
        Ok(())
    }
}
