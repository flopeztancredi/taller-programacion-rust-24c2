use crate::{
    errors::{ErrorBody, ErrorCode},
    frame::utils::{deserialization, serialization},
};

use super::{ColumnSpec, TableSpec};

#[derive(Debug, Default, PartialEq)]

pub struct PreparedFlags {
    global_table_spec: bool,
}

impl PreparedFlags {
    pub fn new() -> Self {
        Self {
            global_table_spec: false,
        }
    }

    pub fn set_global_table_spec(mut self, global_table_spec: bool) -> Self {
        self.global_table_spec = global_table_spec;
        self
    }

    pub fn get_global_table_spec(&self) -> bool {
        self.global_table_spec
    }

    pub fn deserialize(buf: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let flags = deserialization::int(buf)?;
        let global_table_spec = flags & 0x01 == 0x01;
        Ok(Self { global_table_spec })
    }

    pub fn serialize(&self) -> Vec<u8> {
        let mut flags = 0;
        if self.global_table_spec {
            flags |= 0x01;
        }
        serialization::int(flags)
    }
}
#[derive(Debug, Default, PartialEq)]

pub struct MetadataPrepared {
    flags: PreparedFlags,
    columns_count: u32,
    pk_count: u32,
    pk_index: Vec<u16>,
    global_table_spec: Option<TableSpec>,
    col_specs: Vec<ColumnSpec>,
}

impl MetadataPrepared {
    pub fn new() -> Self {
        Self {
            flags: PreparedFlags::new(),
            columns_count: 0,
            pk_count: 0,
            pk_index: Vec::new(),
            global_table_spec: None,
            col_specs: Vec::new(),
        }
    }

    pub fn set_flags(mut self, flags: PreparedFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn set_columns_count(mut self, columns_count: u32) -> Self {
        self.columns_count = columns_count;
        self
    }
    pub fn set_pk_count(mut self, pk_count: u32) -> Self {
        self.pk_count = pk_count;
        self
    }
    pub fn set_pk_index(mut self, pk_index: Vec<u16>) -> Self {
        self.pk_index = pk_index;
        self
    }
    pub fn set_global_table_spec(mut self, global_table_spec: Option<TableSpec>) -> Self {
        self.global_table_spec = global_table_spec;
        self
    }

    pub fn set_col_specs(mut self, col_specs: Vec<ColumnSpec>) -> Self {
        self.col_specs = col_specs;
        self
    }

    pub fn get_flags(&self) -> &PreparedFlags {
        &self.flags
    }

    pub fn get_columns_count(&self) -> u32 {
        self.columns_count
    }

    pub fn get_pk_count(&self) -> u32 {
        self.pk_count
    }

    pub fn get_pk_index(&self) -> &Vec<u16> {
        &self.pk_index
    }

    pub fn get_global_table_spec(&self) -> &Option<TableSpec> {
        &self.global_table_spec
    }

    pub fn get_col_specs(&self) -> &Vec<ColumnSpec> {
        &self.col_specs
    }

    pub fn deserialize(buf: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let flags = PreparedFlags::deserialize(buf)?;
        let columns_count = deserialization::int(buf)? as u32;
        let pk_count = deserialization::int(buf)? as u32;
        let mut pk_index = Vec::new();
        for _ in 0..pk_count {
            pk_index.push(deserialization::short(buf)?);
        }

        let global_table_spec = if flags.get_global_table_spec() {
            Some(TableSpec::deserialize(buf)?)
        } else {
            None
        };

        let mut col_specs = Vec::new();
        for _ in 0..columns_count {
            col_specs.push(ColumnSpec::deserialize(
                buf,
                !flags.get_global_table_spec(),
            )?);
        }
        Ok(Self {
            flags,
            columns_count,
            pk_count,
            pk_index,
            global_table_spec,
            col_specs,
        })
    }
    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        s.append(&mut self.flags.serialize());
        s.append(&mut serialization::int(self.columns_count as usize));
        s.append(&mut serialization::int(self.pk_count as usize));
        for pk in &self.pk_index {
            s.append(&mut serialization::short(*pk as usize));
        }
        if self.flags.get_global_table_spec() {
            let Some(global_table_spec) = &self.global_table_spec else {
                return Err(ErrorBody::new(
                    ErrorCode::Protocol,
                    "Serialize ,Global table spec flag set with no value",
                ));
            };
            s.append(&mut global_table_spec.serialize());
        }
        for col in &self.col_specs {
            s.append(&mut col.serialize(!self.flags.get_global_table_spec())?);
        }
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        builder::CQLType,
        frame::body::result::metadata::{ColumnSpec, TableSpec},
    };

    use super::{MetadataPrepared, PreparedFlags};

    #[test]
    fn test_serialize_prepared_flags_on() {
        let flags = PreparedFlags::new().set_global_table_spec(true);
        let result = [0x00, 0x00, 0x00, 0x01];
        assert_eq!(flags.serialize(), result.to_vec());
    }

    #[test]
    fn test_serialize_prepared_flags_off() {
        let flags = PreparedFlags::new().set_global_table_spec(false);
        let result = [0x00, 0x00, 0x00, 0x00];
        assert_eq!(flags.serialize(), result.to_vec());
    }

    #[test]
    fn test_deserialize_prepared_flags_on() {
        let flags = [0x00, 0x00, 0x00, 0x01];
        let result = PreparedFlags::new().set_global_table_spec(true);
        assert_eq!(
            PreparedFlags::deserialize(&mut flags.to_vec()).unwrap(),
            result
        );
    }

    #[test]
    fn test_deserialize_prepared_flags_off() {
        let flags = [0x00, 0x00, 0x00, 0x00];
        let result = PreparedFlags::new().set_global_table_spec(false);
        assert_eq!(
            PreparedFlags::deserialize(&mut flags.to_vec()).unwrap(),
            result
        );
    }

    #[test]
    fn test_serialize_metadata_prepared() {
        let metada_prepared = MetadataPrepared::new()
            .set_flags(PreparedFlags::new().set_global_table_spec(true))
            .set_columns_count(2)
            .set_pk_count(1)
            .set_pk_index(vec![0])
            .set_global_table_spec(Some(TableSpec::new(
                "test_keyspace".to_string(),
                "test_table".to_string(),
            )))
            .set_col_specs(vec![
                ColumnSpec::new("testcol".to_string(), CQLType::Ascii, None, None).unwrap(),
                ColumnSpec::new("testcol2".to_string(), CQLType::Varchar, None, None).unwrap(),
            ]);
        let result = [
            &[0x00, 0x00, 0x00, 0x01][..],
            &[0x00, 0x00, 0x00, 0x02],
            &[0x00, 0x00, 0x00, 0x01],
            &[0x00, 0x00],
            &("test_keyspace".len() as u16).to_be_bytes(),
            b"test_keyspace",
            &("test_table".len() as u16).to_be_bytes(),
            b"test_table",
            &("testcol".len() as u16).to_be_bytes(),
            b"testcol",
            &[0x00, 0x01],
            &("testcol2".len() as u16).to_be_bytes(),
            b"testcol2",
            &[0x00, 0x0D],
        ];

        assert_eq!(
            metada_prepared.serialize().unwrap(),
            result.concat().to_vec()
        );
    }

    #[test]
    fn test_deserialize_metadata_prepared() {
        let result = MetadataPrepared::new()
            .set_flags(PreparedFlags::new().set_global_table_spec(false))
            .set_columns_count(3)
            .set_pk_count(2)
            .set_pk_index(vec![0, 1])
            .set_col_specs(vec![
                ColumnSpec::new(
                    "testcol".to_string(),
                    CQLType::Ascii,
                    Some("test_keyspace"),
                    Some("test_table"),
                )
                .unwrap(),
                ColumnSpec::new(
                    "testcol2".to_string(),
                    CQLType::Varchar,
                    Some("test_keyspace"),
                    Some("test_table"),
                )
                .unwrap(),
                ColumnSpec::new(
                    "testcol3".to_string(),
                    CQLType::Int,
                    Some("test_keyspace"),
                    Some("test_table"),
                )
                .unwrap(),
            ]);
        let vec = [
            &[0x00, 0x00, 0x00, 0x00][..],
            &[0x00, 0x00, 0x00, 0x03],
            &[0x00, 0x00, 0x00, 0x02],
            &[0x00, 0x00, 0x00, 0x01],
            &("test_keyspace".len() as u16).to_be_bytes(),
            b"test_keyspace",
            &("test_table".len() as u16).to_be_bytes(),
            b"test_table",
            &("testcol".len() as u16).to_be_bytes(),
            b"testcol",
            &[0x00, 0x01],
            &("test_keyspace".len() as u16).to_be_bytes(),
            b"test_keyspace",
            &("test_table".len() as u16).to_be_bytes(),
            b"test_table",
            &("testcol2".len() as u16).to_be_bytes(),
            b"testcol2",
            &[0x00, 0x0D],
            &("test_keyspace".len() as u16).to_be_bytes(),
            b"test_keyspace",
            &("test_table".len() as u16).to_be_bytes(),
            b"test_table",
            &("testcol3".len() as u16).to_be_bytes(),
            b"testcol3",
            &[0x00, 0x09],
        ];
        assert_eq!(
            MetadataPrepared::deserialize(&mut vec.concat().to_vec()).unwrap(),
            result
        );
    }
}
