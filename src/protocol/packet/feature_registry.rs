use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FeatureRegistry {
    pub features: Vec<GenerationFeature>,
}

impl Packet for FeatureRegistry {
    const ID: u32 = 191;
}

impl Wire for FeatureRegistry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.slice(&mut self.features, Wire::marshal)?;
        Ok(())
    }
}
