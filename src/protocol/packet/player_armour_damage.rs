use crate::protocol::*;

pub mod constants {
    pub const PLAYER_ARMOUR_DAMAGE_FLAG_HELMET: i32 = 0;
    pub const PLAYER_ARMOUR_DAMAGE_FLAG_CHESTPLATE: i32 = 1;
    pub const PLAYER_ARMOUR_DAMAGE_FLAG_LEGGINGS: i32 = 2;
    pub const PLAYER_ARMOUR_DAMAGE_FLAG_BOOTS: i32 = 3;
    pub const PLAYER_ARMOUR_DAMAGE_FLAG_BODY: i32 = 4;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerArmourDamage {
    pub list: Vec<PlayerArmourDamageEntry>,
}

impl Packet for PlayerArmourDamage {
    const ID: u32 = 149;
}

impl Wire for PlayerArmourDamage {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.list, Wire::marshal)?;
        Ok(())
    }
}
