use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourcePacksInfo {
    pub texture_pack_required: bool,
    pub has_addons: bool,
    pub has_scripts: bool,
    pub force_disable_vibrant_visuals: bool,
    pub world_template_uuid: Uuid,
    pub world_template_version: String,
    pub texture_packs: Vec<TexturePackInfo>,
}

impl Packet for ResourcePacksInfo {
    const ID: u32 = 6;
}

impl Wire for ResourcePacksInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.bool(&mut self.texture_pack_required)?;
        io.bool(&mut self.has_addons)?;
        io.bool(&mut self.has_scripts)?;
        io.bool(&mut self.force_disable_vibrant_visuals)?;
        io.uuid(&mut self.world_template_uuid)?;
        io.string(&mut self.world_template_version)?;
        io.slice(&mut self.texture_packs, Wire::marshal)?;
        Ok(())
    }
}
