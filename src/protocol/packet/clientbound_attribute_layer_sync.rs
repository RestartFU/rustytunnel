use crate::protocol::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientBoundAttributeLayerSync {
    pub payload_type: u32,
    pub layers: Vec<AttributeLayerData>,
    pub layer_name: String,
    pub dimension_id: i32,
    pub settings: AttributeLayerSettings,
    pub environment_attributes: Vec<EnvironmentAttributeData>,
    pub remove_attribute_names: Vec<String>,
}

impl Packet for ClientBoundAttributeLayerSync {
    const ID: u32 = 345;
}

impl Wire for ClientBoundAttributeLayerSync {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.payload_type)?;
        match self.payload_type {
            0 => {
                io.slice(&mut self.layers, Wire::marshal)?;
            }
            1 => {
                io.string(&mut self.layer_name)?;
                io.var_i32(&mut self.dimension_id)?;
                self.settings.marshal(io)?;
            }
            2 => {
                io.string(&mut self.layer_name)?;
                io.var_i32(&mut self.dimension_id)?;
                io.slice(&mut self.environment_attributes, Wire::marshal)?;
            }
            3 => {
                io.string(&mut self.layer_name)?;
                io.var_i32(&mut self.dimension_id)?;
                io.slice(&mut self.remove_attribute_names, |v, io| io.string(v))?;
            }
            _ => bail!("invalid ClientBoundAttributeLayerSync variant"),
        }
        Ok(())
    }
}
