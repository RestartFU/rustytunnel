use crate::protocol::*;

pub mod constants {
    pub const ITEM_DESCRIPTOR_INVALID: i32 = 0;
    pub const ITEM_DESCRIPTOR_DEFAULT: i32 = 1;
    pub const ITEM_DESCRIPTOR_MO_LANG: i32 = 2;
    pub const ITEM_DESCRIPTOR_ITEM_TAG: i32 = 3;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemDescriptorCount {
    pub descriptor: ItemDescriptor,
    pub count: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InvalidItemDescriptor {}

impl Wire for InvalidItemDescriptor {
    fn marshal(&mut self, _: &mut Io) -> Result<()> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DefaultItemDescriptor {
    pub name: String,
    pub metadata_value: i32,
}

impl Wire for DefaultItemDescriptor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.name)?;
        io.var_i32(&mut self.metadata_value)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MoLangItemDescriptor {
    pub expression: String,
    pub version: i16,
}

impl Wire for MoLangItemDescriptor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.expression)?;
        io.i16(&mut self.version)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemTagItemDescriptor {
    pub tag: String,
}

impl Wire for ItemTagItemDescriptor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.tag)?;
        Ok(())
    }
}

impl Wire for ItemDescriptorCount {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        let mut k = self.descriptor.kind();
        let mut tag = k.min(1);
        io.var_u32(&mut tag)?;
        ensure!(tag <= 1, "invalid descriptor");
        if tag == 1 {
            k = io.enum_name(k as usize, &["", "name", "tags", "item_tag"])? as u32;
        } else {
            k = 0;
        }
        if io.reading() {
            self.descriptor = ItemDescriptor::from_kind(k)?;
        }
        if let ItemDescriptor::MoLangItemDescriptor(d) = &mut self.descriptor {
            io.string(&mut d.expression)?;
        } else {
            self.descriptor.marshal(io)?;
        }
        if k != 1 {
            io.var_i32(&mut 32767)?;
        }
        io.var_i32(&mut self.count)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ItemDescriptor {
    InvalidItemDescriptor(Box<InvalidItemDescriptor>),
    DefaultItemDescriptor(Box<DefaultItemDescriptor>),
    MoLangItemDescriptor(Box<MoLangItemDescriptor>),
    ItemTagItemDescriptor(Box<ItemTagItemDescriptor>),
}
impl Default for ItemDescriptor {
    fn default() -> Self {
        Self::InvalidItemDescriptor(Box::default())
    }
}
impl ItemDescriptor {
    pub fn kind(&self) -> u32 {
        match self {
            Self::InvalidItemDescriptor(..) => 0,
            Self::DefaultItemDescriptor(..) => 1,
            Self::MoLangItemDescriptor(..) => 2,
            Self::ItemTagItemDescriptor(..) => 3,
        }
    }
    pub fn from_kind(kind: u32) -> Result<Self> {
        Ok(match kind {
            0 => Self::InvalidItemDescriptor(Box::default()),
            1 => Self::DefaultItemDescriptor(Box::default()),
            2 => Self::MoLangItemDescriptor(Box::default()),
            3 => Self::ItemTagItemDescriptor(Box::default()),
            _ => bail!("unknown ItemDescriptor {kind}"),
        })
    }
}

impl Wire for ItemDescriptor {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        match self {
            Self::InvalidItemDescriptor(x) => x.marshal(io),
            Self::DefaultItemDescriptor(x) => x.marshal(io),
            Self::MoLangItemDescriptor(x) => x.marshal(io),
            Self::ItemTagItemDescriptor(x) => x.marshal(io),
        }
    }
}
