use crate::protocol::*;

pub mod constants {
    pub const SCOREBOARD_SLOT_LIST: &str = "list";
    pub const SCOREBOARD_SLOT_SIDEBAR: &str = "sidebar";
    pub const SCOREBOARD_SLOT_BELOW_NAME: &str = "belowname";

    pub const SCOREBOARD_SORT_ORDER_ASCENDING: i32 = 0;
    pub const SCOREBOARD_SORT_ORDER_DESCENDING: i32 = 1;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetDisplayObjective {
    pub display_slot: String,
    pub objective_name: String,
    pub display_name: String,
    pub criteria_name: String,
    pub sort_order: i32,
}

impl Packet for SetDisplayObjective {
    const ID: u32 = 107;
}

impl Wire for SetDisplayObjective {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.display_slot)?;
        io.string(&mut self.objective_name)?;
        io.string(&mut self.display_name)?;
        io.string(&mut self.criteria_name)?;
        io.var_i32(&mut self.sort_order)?;
        Ok(())
    }
}
