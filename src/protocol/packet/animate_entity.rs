use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimateEntity {
    pub animation: String,
    pub next_state: String,
    pub stop_condition: String,
    pub stop_condition_version: i32,
    pub controller: String,
    pub blend_out_time: f32,
    pub entity_runtime_i_ds: Vec<u64>,
}

impl Packet for AnimateEntity {
    const ID: u32 = 158;
}

impl Wire for AnimateEntity {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.animation)?;
        io.string(&mut self.next_state)?;
        io.string(&mut self.stop_condition)?;
        io.i32(&mut self.stop_condition_version)?;
        io.string(&mut self.controller)?;
        io.f32(&mut self.blend_out_time)?;
        io.slice(&mut self.entity_runtime_i_ds, |v, io| io.var_u64(v))?;
        Ok(())
    }
}
