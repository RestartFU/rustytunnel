use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GatheringJoinInfo {
    pub experience_id: Uuid,
    pub experience_name: String,
    pub experience_world_id: Option<Uuid>,
    pub experience_world_name: Option<String>,
    pub creator_id: String,
    pub target_id: Option<Uuid>,
    pub scenario_id: Option<String>,
    pub server_id: Option<String>,
}

impl Wire for GatheringJoinInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.experience_id)?;
        io.string(&mut self.experience_name)?;
        io.optional(&mut self.experience_world_id, |v, io| io.uuid(v))?;
        io.optional(&mut self.experience_world_name, |v, io| io.string(v))?;
        io.string(&mut self.creator_id)?;
        io.optional(&mut self.target_id, |v, io| io.uuid(v))?;
        io.optional(&mut self.scenario_id, |v, io| io.string(v))?;
        io.optional(&mut self.server_id, |v, io| io.string(v))?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoreEntryPointInfo {
    pub store_id: String,
    pub store_name: String,
}

impl Wire for StoreEntryPointInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.store_id)?;
        io.string(&mut self.store_name)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PresenceInfo {
    pub rich_presence_id: Option<String>,
}

impl Wire for PresenceInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.rich_presence_id, |v, io| io.string(v))?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ManagedChatJoinInfo {
    pub enabled: bool,
}

impl Wire for ManagedChatJoinInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.enabled)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServerJoinInformation {
    pub gathering_join_info: Option<GatheringJoinInfo>,
    pub store_entry_point_info: Option<StoreEntryPointInfo>,
    pub presence_info: Option<PresenceInfo>,
    pub managed_chat_join_info: Option<ManagedChatJoinInfo>,
}

impl Wire for ServerJoinInformation {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.gathering_join_info, Wire::marshal)?;
        io.optional(&mut self.store_entry_point_info, Wire::marshal)?;
        io.optional(&mut self.presence_info, Wire::marshal)?;
        io.optional(&mut self.managed_chat_join_info, Wire::marshal)?;
        Ok(())
    }
}
