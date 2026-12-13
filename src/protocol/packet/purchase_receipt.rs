use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PurchaseReceipt {
    pub receipts: Vec<String>,
}

impl Packet for PurchaseReceipt {
    const ID: u32 = 92;
}

impl Wire for PurchaseReceipt {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.receipts, |v, io| io.string(v))?;
        Ok(())
    }
}
