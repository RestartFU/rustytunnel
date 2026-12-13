use crate::protocol::*;

pub mod constants {
    pub const PACK_SETTING_TYPE_FLOAT: i32 = 0;
    pub const PACK_SETTING_TYPE_BOOL: i32 = 1;
    pub const PACK_SETTING_TYPE_STRING: i32 = 2;
    pub const PACK_SETTING_TYPE_STRING_LIST: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TexturePackInfo {
    pub uuid: Uuid,
    pub version: String,
    pub size: u64,
    pub content_key: String,
    pub sub_pack_name: String,
    pub content_identity: String,
    pub has_scripts: bool,
    pub addon_pack: bool,
    pub rtx_enabled: bool,
    pub download_url: String,
}

impl Wire for TexturePackInfo {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.uuid(&mut self.uuid)?;
        io.string(&mut self.version)?;
        io.u64(&mut self.size)?;
        io.string(&mut self.content_key)?;
        io.string(&mut self.sub_pack_name)?;
        io.string(&mut self.content_identity)?;
        io.bool(&mut self.has_scripts)?;
        io.bool(&mut self.addon_pack)?;
        io.bool(&mut self.rtx_enabled)?;
        io.string(&mut self.download_url)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StackResourcePack {
    pub uuid: String,
    pub version: String,
    pub sub_pack_name: String,
}

impl Wire for StackResourcePack {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.uuid)?;
        io.string(&mut self.version)?;
        io.string(&mut self.sub_pack_name)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackURL {
    pub uuid_version: String,
    pub url: String,
}

impl Wire for PackURL {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.uuid_version)?;
        io.string(&mut self.url)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackSetting {
    pub name: String,
    pub value: Value,
}

impl Wire for PackSetting {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        let mut k = match self.value {
            Value::End | Value::Float(_) => 0,
            Value::Bool(_) => 1,
            Value::String(_) => 2,
            Value::Strings(_) => 3,
            _ => bail!("invalid setting"),
        };
        io.var_u32(&mut k)?;
        if io.reading() {
            self.value = match k {
                0 => Value::Float(0.),
                1 => Value::Bool(false),
                2 => Value::String(String::new()),
                3 => Value::Strings(vec![]),
                _ => bail!("invalid setting"),
            };
        }
        match &mut self.value {
            Value::Float(v) => io.f32(v),
            Value::Bool(v) => io.bool(v),
            Value::String(v) => io.string(v),
            Value::Strings(v) => io.slice(v, |v, io| io.string(v)),
            _ => bail!("invalid setting"),
        }
    }
}
