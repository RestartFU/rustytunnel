use crate::protocol::*;

pub mod constants {
    pub const BOOK_ACTION_REPLACE_PAGE: i32 = 0;
    pub const BOOK_ACTION_ADD_PAGE: i32 = 1;
    pub const BOOK_ACTION_DELETE_PAGE: i32 = 2;
    pub const BOOK_ACTION_SWAP_PAGES: i32 = 3;
    pub const BOOK_ACTION_SIGN: i32 = 4;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BookEdit {
    pub inventory_slot: i32,
    pub action_type: u32,
    pub page_number: i32,
    pub secondary_page_number: i32,
    pub text: String,
    pub photo_name: String,
    pub title: String,
    pub author: String,
    pub xuid: String,
}

impl Packet for BookEdit {
    const ID: u32 = 97;
}

impl Wire for BookEdit {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_i32(&mut self.inventory_slot)?;
        io.var_u32(&mut self.action_type)?;
        match self.action_type {
            0 | 1 => {
                io.var_i32(&mut self.page_number)?;
                io.string(&mut self.text)?;
                io.string(&mut self.photo_name)?;
            }
            2 => {
                io.var_i32(&mut self.page_number)?;
            }
            3 => {
                io.var_i32(&mut self.page_number)?;
                io.var_i32(&mut self.secondary_page_number)?;
            }
            4 => {
                io.string(&mut self.title)?;
                io.string(&mut self.author)?;
                io.string(&mut self.xuid)?;
            }
            _ => bail!("invalid BookEdit variant"),
        }
        Ok(())
    }
}
