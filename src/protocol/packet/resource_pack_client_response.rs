use crate::protocol::*;

pub mod constants {
    pub const PACK_RESPONSE_REFUSED: i32 = 0;
    pub const PACK_RESPONSE_SEND_PACKS: i32 = 1;
    pub const PACK_RESPONSE_ALL_PACKS_DOWNLOADED: i32 = 2;
    pub const PACK_RESPONSE_COMPLETED: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePackClientResponse {
    pub response: u32,
    pub packs_to_download: Vec<String>,
}

impl Packet for ResourcePackClientResponse {
    const ID: u32 = 8;
}

impl Wire for ResourcePackClientResponse {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.response)?;
        io.variant(
            self.response,
            &[
                "cancel",
                "downloading",
                "downloadingfinished",
                "resourcepackstackfinished",
            ],
        )?;
        if self.response == 1 {
            io.slice(&mut self.packs_to_download, |v, io| io.string(v))?;
        }
        Ok(())
    }
}
