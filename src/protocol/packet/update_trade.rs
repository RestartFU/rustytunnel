use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateTrade {
    pub window_id: u8,
    pub window_type: u8,
    pub size: i32,
    pub trade_tier: i32,
    pub villager_unique_id: i64,
    pub entity_unique_id: i64,
    pub display_name: String,
    pub new_trade_ui: bool,
    pub demand_based_prices: bool,
    pub serialised_offers: Vec<u8>,
}

impl Packet for UpdateTrade {
    const ID: u32 = 80;
}

impl Wire for UpdateTrade {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.u8(&mut self.window_id)?;
        io.u8(&mut self.window_type)?;
        io.var_i32(&mut self.size)?;
        io.var_i32(&mut self.trade_tier)?;
        io.var_i64(&mut self.villager_unique_id)?;
        io.var_i64(&mut self.entity_unique_id)?;
        io.string(&mut self.display_name)?;
        io.bool(&mut self.new_trade_ui)?;
        io.bool(&mut self.demand_based_prices)?;
        io.bytes(&mut self.serialised_offers)?;
        Ok(())
    }
}
