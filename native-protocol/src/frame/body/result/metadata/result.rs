use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::body::result::metadata::flags::MetadataFlags;
use crate::frame::body::result::metadata::{ColumnSpec, TableSpec};
use crate::frame::utils::{deserialization, serialization, types};

#[derive(Debug, PartialEq, Default)]
pub struct ResultMetadata {
    pub flags: MetadataFlags,
    pub columns_count: i32,
    pub paging_state: Option<types::Bytes>,
    pub new_metadata_id: Option<types::ShortBytes>,
    pub global_table_spec: Option<TableSpec>,
    pub col_specs: Vec<ColumnSpec>,
}

impl ResultMetadata {
    pub fn new() -> Self {
        ResultMetadata {
            flags: MetadataFlags::new(0),
            columns_count: 0,
            paging_state: None,
            new_metadata_id: None,
            global_table_spec: None,
            col_specs: Vec::new(),
        }
    }

    /// Deserializa un ResultMetadata de un vector de bytes, segun el layout de CQL.                                    
    /// `<flags><columns_count>[<paging_state>][<new_metadata_id>][<global_table_spec>?<col_spec_1>...<col_spec_n>]`                        
    /// `<flags>`: `[int]` que representa los flags.                                                        
    /// `<columns_count>`: `[int]` que representa la cantidad de columnas.                                                      
    /// Y el resto de los campos son opcionales segun los flags.                                        
    ///
    /// # Errores
    /// Devuelve error en los siguientes casos:
    /// - Si falla al deserializar los flags.
    /// - Si falla al deserilizar el numero de columnas.
    /// - Si falla al deserializar el paging state si esta activado.
    /// - Si falla al deserializar el new metadata id si esta activado.
    /// - Si falla al deserializar el global table spec si esta activado.
    /// - Si falla al deserializar las columnas.
    ///
    pub fn deserialize(body: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let flags = MetadataFlags::deserialize(body)?;
        let columns_count = deserialization::int(body)?;
        let paging_state = if flags.get_has_more_pages() {
            Some(deserialization::bytes(body)?)
        } else {
            None
        };
        let new_metadata_id = if flags.get_new_metadata() {
            Some(deserialization::short_bytes(body)?)
        } else {
            None
        };
        let global_table_spec = if flags.get_global_table_spec() {
            Some(TableSpec::deserialize(body)?)
        } else {
            None
        };
        let mut col_specs = Vec::new();
        for _ in 0..columns_count {
            col_specs.push(ColumnSpec::deserialize(
                body,
                !flags.get_global_table_spec(),
            )?);
        }

        Ok(ResultMetadata {
            flags,
            columns_count,
            new_metadata_id,
            global_table_spec,
            paging_state,
            col_specs,
        })
    }

    /// Serializa un ResultMetadata a un vector de bytes, segun el layout de CQL.
    /// `<flags><columns_count>[<paging_state>][<new_metadata_id>][<global_table_spec>?<col_spec_1>...<col_spec_n>]`
    ///
    /// # Errores
    /// Devuelve error en los siguientes casos:
    /// - Si has_more_pages esta activado y no tiene valor de paging state.
    /// - Si new_metadata esta activado y no tiene valor de new_metadata_id.
    /// - Si global_table_spec esta activado y no tiene valor de global_table_spec.
    /// - Si falla al serializar las columnas.
    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        s.append(&mut self.flags.serialize());
        s.append(&mut serialization::int(self.columns_count as usize));
        if self.flags.get_has_more_pages() {
            let Some(paging_state) = &self.paging_state else {
                return Err(ErrorBody::new(
                    ErrorCode::Protocol,
                    "Serialize metadata result , flag has more pages set with no value",
                ));
            };
            s.append(&mut serialization::bytes(paging_state));
        }

        if self.flags.get_no_metadata() {
            if self.flags.get_new_metadata() {
                return Err(ErrorBody::new(
                    ErrorCode::Protocol,
                    "Serialize metadata result , flag metadata and no metadata set",
                ));
            }
            return Ok(s);
        }

        if self.flags.get_new_metadata() {
            let Some(new_metadata_id) = &self.new_metadata_id else {
                return Err(ErrorBody::new(
                    ErrorCode::Protocol,
                    "Serialize metadata result , flag new metadata set with no id",
                ));
            };
            s.append(&mut serialization::short_bytes(new_metadata_id)?);
        }

        if self.flags.get_global_table_spec() {
            let Some(global_table_spec) = &self.global_table_spec else {
                return Err(ErrorBody::new(
                    ErrorCode::Protocol,
                    "Serialize metadata result , flag global table spec set with no value",
                ));
            };
            s.append(&mut global_table_spec.serialize());
        }

        for col in &self.col_specs {
            s.append(&mut col.serialize(!self.flags.get_global_table_spec())?);
        }

        Ok(s)
    }

    pub fn get_column_count(&self) -> i32 {
        self.columns_count
    }
}

// Setters
impl ResultMetadata {
    pub fn set_global_table_spec(&mut self, keyspace: &str, table: &str) {
        self.global_table_spec = Some(TableSpec::new(keyspace.to_string(), table.to_string()));
    }

    pub fn set_flag(mut self, flag: i32) -> Result<Self, ErrorBody> {
        self.flags = self.flags.set_flag(flag)?;
        Ok(self)
    }

    pub fn set_paging_state(mut self, paging_state: Vec<u8>) -> Self {
        self.paging_state = Some(types::Bytes::from(paging_state));
        self
    }

    pub fn set_column_count(mut self, count: i32) -> Self {
        self.columns_count = count;
        self
    }

    pub fn set_new_metadata(mut self, id: i32) -> Self {
        self.new_metadata_id = Some(types::ShortBytes::from(Vec::from(id.to_be_bytes())));
        self
    }

    pub fn add_col(
        mut self,
        name: &str,
        cql_type: types::CQLType,
        keyspace: Option<&str>,
        table: Option<&str>,
    ) -> Result<Self, ErrorBody> {
        if self.global_table_spec.is_some() && (keyspace.is_some() || table.is_some()) {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid ResultMetadata, global table spec already set",
            ));
        }
        self.col_specs.push(ColumnSpec::new(
            name.to_string(),
            cql_type,
            keyspace,
            table,
        )?);
        self.columns_count += 1;
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use crate::frame::body::result::metadata::flags::MetadataFlags;
    use crate::frame::body::result::metadata::result::ResultMetadata;
    use crate::frame::body::result::metadata::{ColumnSpec, TableSpec};
    use crate::frame::utils::types::CQLType;

    #[test]
    fn test_deserialize_metadataflags() {
        let flags = MetadataFlags::new(0b0000_1011);
        let mut expected = vec![0x00, 0x00, 0x00, 0b0000_1011];
        assert_eq!(MetadataFlags::deserialize(&mut expected).unwrap(), flags);
    }
    #[test]
    fn test_serialization_metadata_flags_all() {
        let flags = MetadataFlags::new(0b0000_1111);
        let expected = vec![0x00, 0x00, 0x00, 0x0F];
        assert_eq!(expected, flags.serialize())
    }

    #[test]
    fn test_serialization_metadata_flags_some() {
        let flags = MetadataFlags::new(0b0000_0101);
        let result = vec![0x00, 0x00, 0x00, 0b0000_0101];
        assert_eq!(result, flags.serialize())
    }

    #[test]
    fn test_serialization_metadata_flags_none() {
        let flags = MetadataFlags::new(0b0000_0000);
        let result = vec![0x00, 0x00, 0x00, 0b0000_0000];
        assert_eq!(result, flags.serialize())
    }

    #[test]
    fn test_deserialize_result_metadata() {
        let metadata = ResultMetadata {
            flags: MetadataFlags::new(0b0000_1011),
            columns_count: 2,
            new_metadata_id: Some(Some(vec![0x0A, 0x0B, 0x0C])),
            global_table_spec: Some(TableSpec {
                keyspace: "test".to_string(),
                table: "test_table".to_string(),
            }),
            paging_state: Some(Some(vec![0x01, 0x02, 0x03])),
            col_specs: vec![
                ColumnSpec {
                    table_spec: None,
                    name: "test_col1".to_string(),
                    cql_type: CQLType::Ascii,
                },
                ColumnSpec {
                    table_spec: None,
                    name: "test_col2".to_string(),
                    cql_type: CQLType::Int,
                },
            ],
        };

        let result = [
            &[
                0x00,
                0x00,
                0x00,
                0b0000_1011, //flags todas set
                0x00,
                0x00,
                0x00,
                0x02, //columns count
                0x00,
                0x00,
                0x00,
                0x03, //n bytes paging state
                0x01,
                0x02,
                0x03, // bytes paging state
                0x00,
                0x03, // [short bytes] n bytes
                0x0A,
                0x0B,
                0x0C,
            ][..], // bytes new_metadata_id
            &("test".len() as u16).to_be_bytes(), //global table spec 2 [string]
            b"test",
            &("test_table".len() as u16).to_be_bytes(),
            b"test_table",
            &("test_col1".len() as u16).to_be_bytes(),
            b"test_col1",
            &[0x00, 0x01], //option cql_ascii col1
            &("test_col2".len() as u16).to_be_bytes(),
            b"test_col2",
            &[0x00, 0x09], //option cql_ints col1
        ];
        assert_eq!(
            ResultMetadata::deserialize(&mut result.concat().to_vec()).unwrap(),
            metadata
        );
    }
    #[test]
    fn test_serialization_metadata() {
        let metadata = ResultMetadata {
            flags: MetadataFlags::new(0b0000_1011),
            columns_count: 2,
            new_metadata_id: Some(Some(vec![0x0A, 0x0B, 0x0C])),
            global_table_spec: Some(TableSpec {
                keyspace: "test".to_string(),
                table: "test_table".to_string(),
            }),
            paging_state: Some(Some(vec![0x01, 0x02, 0x03])),
            col_specs: vec![
                ColumnSpec {
                    table_spec: None,
                    name: "test_col1".to_string(),
                    cql_type: CQLType::Ascii,
                },
                ColumnSpec {
                    table_spec: None,
                    name: "test_col2".to_string(),
                    cql_type: CQLType::Int,
                },
            ],
        };

        let result = [
            &[
                0x00,
                0x00,
                0x00,
                0b0000_1011, //flags todas set
                0x00,
                0x00,
                0x00,
                0x02, //columns count
                0x00,
                0x00,
                0x00,
                0x03, //n bytes paging state
                0x01,
                0x02,
                0x03, // bytes paging state
                0x00,
                0x03, // [short bytes] n bytes
                0x0A,
                0x0B,
                0x0C,
            ][..], // bytes new_metadata_id
            &("test".len() as u16).to_be_bytes(), //global table spec 2 [string]
            b"test",
            &("test_table".len() as u16).to_be_bytes(),
            b"test_table",
            &("test_col1".len() as u16).to_be_bytes(),
            b"test_col1",
            &[0x00, 0x01], //option cql_ascii col1
            &("test_col2".len() as u16).to_be_bytes(),
            b"test_col2",
            &[0x00, 0x09], //option cql_ints col1
        ];

        assert_eq!(result.concat(), metadata.serialize().unwrap())
    }

    #[test]
    fn test_serialize_error_no_paging_state() {
        let metadata = ResultMetadata {
            flags: MetadataFlags::new(0b0000_1011),
            columns_count: 2,
            new_metadata_id: Some(Some(vec![0x0A, 0x0B, 0x0C])),
            global_table_spec: Some(TableSpec {
                keyspace: "test".to_string(),
                table: "test_table".to_string(),
            }),
            paging_state: None,
            col_specs: vec![
                ColumnSpec {
                    table_spec: None,
                    name: "test_col1".to_string(),
                    cql_type: CQLType::Ascii,
                },
                ColumnSpec {
                    table_spec: None,
                    name: "test_col2".to_string(),
                    cql_type: CQLType::Int,
                },
            ],
        };

        assert_eq!(metadata.serialize().is_err(), true);
    }

    #[test]
    fn test_serialize_error_no_new_metadata_id() {
        let metadata = ResultMetadata {
            flags: MetadataFlags::new(0b0000_1011),
            columns_count: 2,
            new_metadata_id: None,
            global_table_spec: Some(TableSpec {
                keyspace: "test".to_string(),
                table: "test_table".to_string(),
            }),
            paging_state: Some(Some(vec![0x01, 0x02, 0x03])),
            col_specs: vec![
                ColumnSpec {
                    table_spec: None,
                    name: "test_col1".to_string(),
                    cql_type: CQLType::Ascii,
                },
                ColumnSpec {
                    table_spec: None,
                    name: "test_col2".to_string(),
                    cql_type: CQLType::Int,
                },
            ],
        };

        assert_eq!(metadata.serialize().is_err(), true);
    }

    #[test]
    fn test_serialize_error_no_global_table_spec() {
        let metadata = ResultMetadata {
            flags: MetadataFlags::new(0b0000_1011),
            columns_count: 2,
            new_metadata_id: Some(Some(vec![0x0A, 0x0B, 0x0C])),
            global_table_spec: None,
            paging_state: Some(Some(vec![0x01, 0x02, 0x03])),
            col_specs: vec![
                ColumnSpec {
                    table_spec: None,
                    name: "test_col1".to_string(),
                    cql_type: CQLType::Ascii,
                },
                ColumnSpec {
                    table_spec: None,
                    name: "test_col2".to_string(),
                    cql_type: CQLType::Int,
                },
            ],
        };

        assert_eq!(metadata.serialize().is_err(), true);
    }

    #[test]
    fn test_set_column_count() {
        let metadata = ResultMetadata::new();
        let expected = ResultMetadata {
            flags: MetadataFlags::new(0),
            columns_count: 2,
            paging_state: None,
            new_metadata_id: None,
            global_table_spec: None,
            col_specs: Vec::new(),
        };
        assert_eq!(metadata.set_column_count(2), expected);
    }

    #[test]
    fn test_set_page_state() {
        let metadata = ResultMetadata::new();
        let expected = ResultMetadata {
            flags: MetadataFlags::new(0),
            columns_count: 0,
            paging_state: Some(Some(vec![0x01, 0x02, 0x03])),
            new_metadata_id: None,
            global_table_spec: None,
            col_specs: Vec::new(),
        };
        assert_eq!(metadata.set_paging_state(vec![0x01, 0x02, 0x03]), expected);
    }
}
