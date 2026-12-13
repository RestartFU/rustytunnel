use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EducationSettings {
    pub code_builder_default_uri: String,
    pub code_builder_title: String,
    pub can_resize_code_builder: bool,
    pub disable_legacy_title_bar: bool,
    pub post_process_filter: String,
    pub screenshot_border_path: String,
    pub agent_capabilities: Option<EducationAgentCapabilities>,
    pub override_uri: Option<String>,
    pub has_quiz: bool,
    pub external_link_settings: Option<EducationExternalLinkSettings>,
}

impl Packet for EducationSettings {
    const ID: u32 = 137;
}

impl Wire for EducationSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.code_builder_default_uri)?;
        io.string(&mut self.code_builder_title)?;
        io.bool(&mut self.can_resize_code_builder)?;
        io.bool(&mut self.disable_legacy_title_bar)?;
        io.string(&mut self.post_process_filter)?;
        io.string(&mut self.screenshot_border_path)?;
        io.optional(&mut self.agent_capabilities, Wire::marshal)?;
        io.optional(&mut self.override_uri, |v, io| io.string(v))?;
        io.bool(&mut self.has_quiz)?;
        io.optional(&mut self.external_link_settings, Wire::marshal)?;
        Ok(())
    }
}
