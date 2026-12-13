use crate::protocol::*;

pub mod constants {
    pub const DATA_DRIVEN_SCREEN_CLOSE_REASON_PROGRAMMATIC_CLOSE: &str = "programmaticclose";
    pub const DATA_DRIVEN_SCREEN_CLOSE_REASON_PROGRAMMATIC_CLOSE_ALL: &str = "programmaticcloseall";
    pub const DATA_DRIVEN_SCREEN_CLOSE_REASON_CLIENT_CANCELED: &str = "clientcanceled";
    pub const DATA_DRIVEN_SCREEN_CLOSE_REASON_USER_BUSY: &str = "userbusy";
    pub const DATA_DRIVEN_SCREEN_CLOSE_REASON_INVALID_FORM: &str = "invalidform";
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerBoundDataDrivenScreenClosed {
    pub form_id: u32,
    pub close_reason: String,
}

impl Packet for ServerBoundDataDrivenScreenClosed {
    const ID: u32 = 343;
}

impl Wire for ServerBoundDataDrivenScreenClosed {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u32(&mut self.form_id)?;
        io.string(&mut self.close_reason)?;
        Ok(())
    }
}
