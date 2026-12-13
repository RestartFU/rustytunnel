use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EducationResourceURI {
    pub resource: EducationSharedResourceURI,
}

impl Packet for EducationResourceURI {
    const ID: u32 = 170;
}

impl Wire for EducationResourceURI {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        self.resource.marshal(io)?;
        Ok(())
    }
}
