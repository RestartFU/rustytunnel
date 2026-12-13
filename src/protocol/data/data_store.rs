use crate::protocol::*;

pub mod constants {
    pub const DATA_STORE_CHANGE_TYPE_UPDATE: i32 = 0;
    pub const DATA_STORE_CHANGE_TYPE_CHANGE: i32 = 1;
    pub const DATA_STORE_CHANGE_TYPE_REMOVAL: i32 = 2;
    pub const DATA_STORE_CONTROL_DOUBLE: i32 = 0;
    pub const DATA_STORE_CONTROL_BOOLEAN: i32 = 1;
    pub const DATA_STORE_CONTROL_STRING: i32 = 2;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataStoreChangeEntry {
    pub change_type: u32,
    pub update: DataStoreUpdate,
    pub change: DataStoreChange,
    pub removal: DataStoreRemoval,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataStoreValue {
    pub control_type: u32,
    pub double_value: f64,
    pub bool_value: bool,
    pub string_value: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataStoreUpdate {
    pub variable_name: String,
    pub value: DataStoreValue,
    pub update_count: u32,
}

impl Wire for DataStoreUpdate {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.variable_name)?;
        self.value.marshal(io)?;
        io.u32(&mut self.update_count)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataStoreChange {
    pub variable_name: String,
    pub update_count: u32,
    pub new_value: DataStoreValue,
}

impl Wire for DataStoreChange {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.variable_name)?;
        io.u32(&mut self.update_count)?;
        self.new_value.marshal(io)?;
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataStoreRemoval {
    pub variable_name: String,
}

impl Wire for DataStoreRemoval {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.string(&mut self.variable_name)?;
        Ok(())
    }
}

impl Wire for DataStoreChangeEntry {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.change_type)?;
        match self.change_type {
            0 => {
                self.update.marshal(io)?;
            }
            1 => {
                self.change.marshal(io)?;
            }
            2 => {
                self.removal.marshal(io)?;
            }
            _ => bail!("invalid DataStoreChangeEntry variant"),
        }
        Ok(())
    }
}

impl Wire for DataStoreValue {
    fn marshal(&mut self, io: &mut Io) -> Result<()> {
        io.var_u32(&mut self.control_type)?;
        match self.control_type {
            0 => {
                io.f64(&mut self.double_value)?;
            }
            1 => {
                io.bool(&mut self.bool_value)?;
            }
            2 => {
                io.string(&mut self.string_value)?;
            }
            _ => bail!("invalid DataStoreValue variant"),
        }
        Ok(())
    }
}
