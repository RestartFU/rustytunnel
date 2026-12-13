use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransferUIOptions {
    pub title_text: Option<String>,
    pub body_text: Option<String>,
    pub title_visible: Option<bool>,
    pub body_visible: Option<bool>,
    pub cancel_button_text: Option<String>,
    pub cancel_button_visible: Option<bool>,
    pub cancel_button_delay_seconds: Option<f32>,
}

impl Wire for TransferUIOptions {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.title_text, |v, io| io.string(v))?;
        io.optional(&mut self.body_text, |v, io| io.string(v))?;
        io.optional(&mut self.title_visible, |v, io| io.bool(v))?;
        io.optional(&mut self.body_visible, |v, io| io.bool(v))?;
        io.optional(&mut self.cancel_button_text, |v, io| io.string(v))?;
        io.optional(&mut self.cancel_button_visible, |v, io| io.bool(v))?;
        io.optional(&mut self.cancel_button_delay_seconds, |v, io| io.f32(v))?;
        Ok(())
    }
}
