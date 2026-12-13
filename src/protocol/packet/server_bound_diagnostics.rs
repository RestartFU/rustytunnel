use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerBoundDiagnostics {
    pub average_frames_per_second: f32,
    pub average_server_sim_tick_time: f32,
    pub average_client_sim_tick_time: f32,
    pub average_begin_frame_time: f32,
    pub average_input_time: f32,
    pub average_render_time: f32,
    pub average_end_frame_time: f32,
    pub average_remainder_time_percent: f32,
    pub average_unaccounted_time_percent: f32,
    pub memory_category_values: Vec<MemoryCategoryCounter>,
    pub entity_diagnostics: Vec<EntityDiagnosticTimingInfo>,
    pub system_diagnostics: Vec<SystemDiagnosticTimingInfo>,
    pub system_categories: Option<Vec<SystemCategory>>,
    pub whisker_scopes: Vec<WhiskerScopeDataSummary>,
}

impl Packet for ServerBoundDiagnostics {
    const ID: u32 = 315;
}

impl Wire for ServerBoundDiagnostics {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.f32(&mut self.average_frames_per_second)?;
        io.f32(&mut self.average_server_sim_tick_time)?;
        io.f32(&mut self.average_client_sim_tick_time)?;
        io.f32(&mut self.average_begin_frame_time)?;
        io.f32(&mut self.average_input_time)?;
        io.f32(&mut self.average_render_time)?;
        io.f32(&mut self.average_end_frame_time)?;
        io.f32(&mut self.average_remainder_time_percent)?;
        io.f32(&mut self.average_unaccounted_time_percent)?;
        io.slice(&mut self.memory_category_values, Wire::marshal)?;
        io.slice(&mut self.entity_diagnostics, Wire::marshal)?;
        io.slice(&mut self.system_diagnostics, Wire::marshal)?;
        io.optional(&mut self.system_categories, |v, io| {
            io.slice(v, Wire::marshal)
        })?;
        io.slice(&mut self.whisker_scopes, Wire::marshal)?;
        Ok(())
    }
}
