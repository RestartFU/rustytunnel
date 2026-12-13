use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EducationSharedResourceURI {
    pub button_name: String,
    pub link_uri: String,
}

impl Wire for EducationSharedResourceURI {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.button_name)?;
        io.string(&mut self.link_uri)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EducationAgentCapabilities {
    pub can_modify_blocks: Option<bool>,
}

impl Wire for EducationAgentCapabilities {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.optional(&mut self.can_modify_blocks, |v, io| io.bool(v))?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EducationExternalLinkSettings {
    pub url: String,
    pub display_name: String,
}

impl Wire for EducationExternalLinkSettings {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.url)?;
        io.string(&mut self.display_name)?;
        Ok(())
    }
}
