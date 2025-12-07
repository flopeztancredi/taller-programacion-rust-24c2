use super::metadata::ColumnSpec;
use crate::errors::ErrorCode;
use crate::frame::body::result::metadata::result::ResultMetadata;
use crate::frame::utils::types;
use crate::{
    errors::ErrorBody,
    frame::utils::{deserialization, serialization},
};

#[derive(Debug, Default, PartialEq)]
pub struct ResultRows {
    pub metadata: ResultMetadata,
    pub rows_count: i32,
    pub rows_content: Vec<Row>,
}

impl ResultRows {
    /// Deserializa un ResultRows de un vector de bytes, segun el layout de CQL.                            
    /// `<metadata><rows_count><rows_content>`
    /// donde:
    /// - `<metadata>` es un `ResultMetadata`
    /// - `<rows_count>` es un `[int]` que representa la cantidad de filas.
    /// - `<rows_content>` es un `[Row]` que representa las filas.
    ///
    pub fn deserialize(body: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let metadata = ResultMetadata::deserialize(body)?;
        let rows_count = deserialization::int(body)?;
        let mut rows_content = Vec::with_capacity(rows_count as usize);
        for _ in 0..rows_count {
            rows_content.push(Row::deserialize(
                body,
                metadata.get_column_count() as usize,
                &metadata.col_specs,
            )?);
        }

        Ok(ResultRows {
            metadata,
            rows_count,
            rows_content,
        })
    }

    /// Serializa un ResultRows a un vector de bytes, segun el layout de CQL.
    /// `<metadata><rows_count><rows_content>`
    /// donde:
    /// - `<metadata>` es un `ResultMetadata`
    /// - `<rows_count>` es un `[int]` que representa la cantidad de filas.
    /// - `<rows_content>` es un `[Rows]` que representa las filas.
    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        s.append(&mut self.metadata.serialize()?);
        s.append(&mut serialization::int(self.rows_count as usize));
        for row in &self.rows_content {
            s.append(&mut row.serialize()?);
        }
        Ok(s)
    }
}

// Setters
impl ResultRows {
    pub fn set_global_table_spec(mut self, keyspace: &str, table: &str) -> Self {
        self.metadata.set_global_table_spec(keyspace, table);
        self
    }

    pub fn set_flag(mut self, flag: i32) -> Result<Self, ErrorBody> {
        self.metadata = self.metadata.set_flag(flag)?;
        Ok(self)
    }

    pub fn set_paging_state(mut self, paging_state: Vec<u8>) -> Self {
        self.metadata = self.metadata.set_paging_state(paging_state);
        self
    }

    pub fn set_new_metadata(mut self, id: i32) -> Self {
        self.metadata = self.metadata.set_new_metadata(id);
        self
    }

    pub fn add_col(
        mut self,
        name: &str,
        cql_type: types::CQLType,
        keyspace: Option<&str>,
        table: Option<&str>,
    ) -> Result<Self, ErrorBody> {
        self.metadata = self.metadata.add_col(name, cql_type, keyspace, table)?;
        Ok(self)
    }

    pub fn add_row(mut self, row: Row) -> Self {
        if !self.rows_content.contains(&row) {
            self.rows_content.push(row);
            self.rows_count += 1;
        }
        self
    }

    pub fn add_rows(mut self, rows: Vec<Row>) -> Self {
        for r in rows {
            self = self.add_row(r);
        }
        self
    }
}

// Getters
impl ResultRows {
    pub fn get_rows(&self) -> &Vec<Row> {
        &self.rows_content
    }

    pub fn get_columns(&self) -> &Vec<ColumnSpec> {
        &self.metadata.col_specs
    }
}

#[derive(Debug, PartialEq)]
pub struct Row {
    pub values: Vec<types::CQLValue>,
}

impl From<Vec<types::CQLValue>> for Row {
    fn from(values: Vec<types::CQLValue>) -> Self {
        Row { values }
    }
}

impl Row {
    pub fn new(values: Vec<types::CQLValue>) -> Self {
        Row { values }
    }

    pub fn deserialize(
        body: &mut Vec<u8>,
        column_count: usize,
        column_types: &[ColumnSpec],
    ) -> Result<Self, ErrorBody> {
        let mut values = Vec::with_capacity(column_count);
        for i in 0..column_count {
            let Some(column_spec) = column_types.get(i) else {
                return Err(ErrorBody::new(ErrorCode::Protocol, "Invalid column type"));
            };
            let value = deserialization::bytes(body)?;
            let Some(bytes) = value else {
                values.push(types::CQLValue::Null);
                continue;
            };
            values.push(deserialization::cql_value(
                bytes,
                column_spec.get_cql_type(),
            )?);
        }
        Ok(Row { values })
    }

    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        for value in &self.values {
            s.append(&mut serialization::cql_value(value)?);
        }
        Ok(s)
    }

    pub fn get_values(&self) -> &Vec<types::CQLValue> {
        &self.values
    }
}

#[cfg(test)]
mod tests {

    use super::{ResultRows, Row};
    use crate::frame::body::result::metadata::flags::MetadataFlags;
    use crate::frame::body::result::metadata::result::ResultMetadata;
    use crate::frame::{
        body::result::metadata::{ColumnSpec, TableSpec},
        utils::types::{CQLType, CQLValue},
    };

    #[test]
    fn test_serialization_result_rows() {
        let result_row = ResultRows {
            rows_count: 2,
            rows_content: vec![
                Row {
                    values: vec![CQLValue::Ascii("hola".to_string()), CQLValue::Int(5)],
                },
                Row {
                    values: vec![CQLValue::Ascii("chao".to_string()), CQLValue::Int(-5)],
                },
            ],
            metadata: ResultMetadata {
                flags: MetadataFlags::new(0b0000_1011),
                columns_count: 2,
                new_metadata_id: Some(Some(vec![0xAA])),
                global_table_spec: Some(TableSpec::new(
                    "test".to_string(),
                    "test_table".to_string(),
                )),
                paging_state: Some(Some(vec![0x01, 0x02, 0x03])),
                col_specs: vec![
                    ColumnSpec::new("test_col1".to_string(), CQLType::Ascii, None, None).unwrap(),
                    ColumnSpec::new("test_col2".to_string(), CQLType::Int, None, None).unwrap(),
                ],
            },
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
                0x01, // [short bytes] n bytes
                0xAA,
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
            &[0x00, 0x09],             //option cql_ints col1
            &[0x00, 0x00, 0x00, 0x02], //Rows count [int]
            &("hola".len() as u32).to_be_bytes(),
            b"hola",
            &[0x00, 0x00, 0x00, 0x04], //n bytes int
            &5_i32.to_be_bytes(),
            &("chao".len() as u32).to_be_bytes(),
            b"chao",
            &[0x00, 0x00, 0x00, 0x04], //n bytes int
            &(-5 as i32).to_be_bytes(),
        ];

        assert_eq!(result.concat(), result_row.serialize().unwrap());
    }

    #[test]
    fn test_deserialize_result_rows() {
        let buffer = [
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
                0x01, // [short bytes] n bytes
                0xAA,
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
            &[0x00, 0x09],             //option cql_ints col1
            &[0x00, 0x00, 0x00, 0x02], //Rows count [int]
            &("hola".len() as u32).to_be_bytes(),
            b"hola",
            &[0x00, 0x00, 0x00, 0x04], //n bytes int
            &5_i32.to_be_bytes(),
            &("chao".len() as u32).to_be_bytes(),
            b"chao",
            &[0x00, 0x00, 0x00, 0x04], //n bytes int
            &(-5 as i32).to_be_bytes(),
        ];

        let expected = ResultRows {
            rows_count: 2,
            rows_content: vec![
                Row {
                    values: vec![CQLValue::Ascii("hola".to_string()), CQLValue::Int(5)],
                },
                Row {
                    values: vec![CQLValue::Ascii("chao".to_string()), CQLValue::Int(-5)],
                },
            ],
            metadata: ResultMetadata {
                flags: MetadataFlags::new(0b0000_1011),
                columns_count: 2,
                new_metadata_id: Some(Some(vec![0xAA])),
                global_table_spec: Some(TableSpec::new(
                    "test".to_string(),
                    "test_table".to_string(),
                )),
                paging_state: Some(Some(vec![0x01, 0x02, 0x03])),
                col_specs: vec![
                    ColumnSpec::new("test_col1".to_string(), CQLType::Ascii, None, None).unwrap(),
                    ColumnSpec::new("test_col2".to_string(), CQLType::Int, None, None).unwrap(),
                ],
            },
        };
        assert_eq!(
            ResultRows::deserialize(&mut buffer.concat().to_vec()).unwrap(),
            expected
        );
    }
}
