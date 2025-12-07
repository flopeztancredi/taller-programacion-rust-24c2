use super::event::SchemaChangeBody;
use super::Body;
use crate::builder::CQLValue;
use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::body::result::metadata::ColumnSpec;
use crate::frame::utils::{deserialization, serialization, types};
use keyspace::ResultSetKeyspace;
use prepared::ResultPrepared;
use rows::ResultRows;

mod keyspace;
pub mod metadata;
pub mod prepared;
pub mod rows;
mod schema;
mod void;

/// Valida que la tira de bytes este vacia
fn validate_empty(body: &mut [u8]) -> Result<(), ErrorBody> {
    if !body.is_empty() {
        return Err(ErrorBody::new(ErrorCode::Protocol, "Invalid result body"));
    }
    Ok(())
}

#[derive(Debug, PartialEq)]
pub enum ResultBody {
    Void,
    Rows(ResultRows),
    SetKeyspace(ResultSetKeyspace),
    Prepared(ResultPrepared),
    SchemaChange(SchemaChangeBody),
}

impl ResultBody {
    /// Deserializa de una tira de bytes y convierte en un `ResultBody` segun el tipo de `result`, siendo el codigo un `[int]` y el cuerpo
    /// variable segun el tipo de result.
    ///                                 
    /// Void: 0x0001                                                            
    /// Rows: 0x0002                                                                        
    /// SetKeyspace: 0x0003                                                                 
    /// Prepared: 0x0004                                                    
    /// SchemaChange: 0x0005                                                
    ///
    /// #Errores
    /// Devuelve error en los siguientes casos:
    /// - Si el tipo de `result` no es valido
    /// - Si la tira de bytes no esta vacia al terminar de deserializar
    /// - Si la deserialización por parte de `ResultRows`, `ResultSetKeyspace`, `ResultPrepared` o `SchemaChangeBody` falla
    pub fn deserialize(buf: &mut Vec<u8>) -> Result<Body, ErrorBody> {
        let kind = deserialization::int(buf)?;
        match kind {
            0x0001 => {
                validate_empty(buf)?;
                Ok(Body::Result(ResultBody::Void))
            }
            0x0002 => {
                let rows = ResultRows::deserialize(buf)?;
                validate_empty(buf)?;
                Ok(Body::Result(ResultBody::Rows(rows)))
            }
            0x0003 => {
                let keyspace = ResultSetKeyspace::deserialize(buf)?;
                validate_empty(buf)?;
                Ok(Body::Result(ResultBody::SetKeyspace(keyspace)))
            }
            0x0004 => {
                let prepared = ResultPrepared::deserialize(buf)?;
                validate_empty(buf)?;
                Ok(Body::Result(ResultBody::Prepared(prepared)))
            }
            0x0005 => {
                let schema_change = SchemaChangeBody::deserialize(buf)?;
                validate_empty(buf)?;
                Ok(Body::Result(ResultBody::SchemaChange(schema_change)))
            }
            _ => Err(ErrorBody::new(ErrorCode::Protocol, "Invalid result kind")),
        }
    }

    /// Serializa un `ResultBody` en una tira de bytes
    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = Vec::new();
        match self {
            ResultBody::Void => {
                s.append(&mut serialization::int(0x0001));
            }
            ResultBody::Rows(rows) => {
                s.append(&mut serialization::int(0x0002));
                s.append(&mut rows.serialize()?);
            }
            ResultBody::SetKeyspace(keyspace) => {
                s.append(&mut serialization::int(0x0003));
                s.append(&mut keyspace.serialize());
            }
            ResultBody::Prepared(prepared) => {
                s.append(&mut serialization::int(0x0004));
                s.append(&mut prepared.serialize()?);
            }
            ResultBody::SchemaChange(schema) => {
                s.append(&mut serialization::int(0x0005));
                s.append(&mut schema.serialize());
            }
        }
        Ok(s)
    }
}

// Setters
impl ResultBody {
    pub fn set_keyspace(self, keyspace: &str) -> Result<Self, ErrorBody> {
        let ResultBody::SetKeyspace(ks) = self else {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid ResultBody, expected Set Keyspace",
            ));
        };
        Ok(ResultBody::SetKeyspace(ks.set_keyspace(keyspace)))
    }

    pub fn set_global_table_spec(self, keyspace: &str, table: &str) -> Result<Self, ErrorBody> {
        let ResultBody::Rows(rows) = self else {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid ResultBody, expected SchemaChange.",
            ));
        };
        Ok(ResultBody::Rows(
            rows.set_global_table_spec(keyspace, table),
        ))
    }

    pub fn set_flag(self, flag: i32) -> Result<Self, ErrorBody> {
        match self {
            ResultBody::Rows(rows) => Ok(ResultBody::Rows(rows.set_flag(flag)?)),
            //ResultBody::Prepared(prepared) => Ok(ResultBody::Prepared(prepared.set_flag(flag)?)),
            _ => Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid ResultBody, expected Rows.",
            )),
        }
    }

    pub fn set_paging_state(self, paging_state: Vec<u8>) -> Result<Self, ErrorBody> {
        let ResultBody::Rows(rows) = self else {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid ResultBody, expected Rows.",
            ));
        };
        Ok(ResultBody::Rows(rows.set_paging_state(paging_state)))
    }

    pub fn set_new_metadata(self, id: i32) -> Result<Self, ErrorBody> {
        let ResultBody::Rows(rows) = self else {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid ResultBody, expected Rows.",
            ));
        };
        Ok(ResultBody::Rows(rows.set_new_metadata(id)))
    }

    pub fn add_col(
        self,
        name: &str,
        cql_type: types::CQLType,
        keyspace: Option<&str>,
        table: Option<&str>,
    ) -> Result<Self, ErrorBody> {
        let ResultBody::Rows(rows) = self else {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid ResultBody, expected Rows.",
            ));
        };
        Ok(ResultBody::Rows(
            rows.add_col(name, cql_type, keyspace, table)?,
        ))
    }

    pub fn add_row(self, row: Vec<CQLValue>) -> Result<Self, ErrorBody> {
        let ResultBody::Rows(rows) = self else {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid ResultBody, expected Rows.",
            ));
        };
        Ok(ResultBody::Rows(rows.add_row(row.into())))
    }

    pub fn add_rows(self, rows: Vec<Vec<CQLValue>>) -> Result<Self, ErrorBody> {
        let ResultBody::Rows(resultrow) = self else {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid ResultBody, expected Rows.",
            ));
        };
        let mut new_rows = Vec::new();
        for row in rows {
            new_rows.push(row.to_vec().into());
        }
        Ok(ResultBody::Rows(resultrow.add_rows(new_rows)))
    }

    pub fn set_schema_change(
        self,
        change: &str,
        target: &str,
        options: Vec<String>,
    ) -> Result<Self, ErrorBody> {
        if ![1, 2].contains(&options.len()) {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Expected keyspace and object for SchemaChange",
            ));
        }

        let ResultBody::SchemaChange(mut schema) = self else {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid ResultBody, expected SchemaChange.",
            ));
        };
        schema = schema
            .set_type_of_change(change.to_string())
            .set_target(target.to_string())
            .set_option_from_vec(options)?;

        Ok(ResultBody::SchemaChange(schema))
    }
}

// Getters
impl ResultBody {
    pub fn get_rows(&self) -> Result<Vec<Vec<CQLValue>>, ErrorBody> {
        let ResultBody::Rows(ref rows) = self else {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid ResultBody, expected Rows.",
            ));
        };
        let mut res = Vec::new();
        for row in rows.get_rows() {
            res.push(row.get_values().to_vec());
        }
        Ok(res)
    }

    pub fn get_columns(&self) -> Result<&Vec<ColumnSpec>, ErrorBody> {
        let ResultBody::Rows(ref rows) = self else {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid ResultBody, expected Rows.",
            ));
        };
        Ok(rows.get_columns())
    }
}

#[cfg(test)]
mod tests {

    use crate::frame::body::{
        event::{schema_change::OptionTarget, SchemaChangeBody},
        result::{keyspace::ResultSetKeyspace, rows::ResultRows},
        Body, ResultBody,
    };

    use super::metadata::result::ResultMetadata;

    #[test]
    fn deserialize_void() {
        let mut buffer: Vec<u8> = Vec::from([0x00, 0x00, 0x00, 0x01]);
        let result = Body::Result(ResultBody::Void);
        assert_eq!(ResultBody::deserialize(&mut buffer).unwrap(), result);
    }

    #[test]
    fn deserialize_rows() {
        let metadata = ResultMetadata::new().set_flag(0x0004).unwrap();
        let result_rows = Body::Result(ResultBody::Rows(ResultRows {
            rows_count: 0,
            rows_content: Vec::new(),
            metadata,
        }));
        let mut buffer: Vec<u8> = Vec::from([
            0x00, 0x00, 0x00, 0x02, // [int] code Row (0x0002)
            0x00, 0x00, 0x00, 0x04, // flag no metadata
            0x00, 0x00, 0x00, 0x00, // 0 column count
            0x00, 0x00, 0x00, 0x00, // 0 row count
        ]);
        assert_eq!(ResultBody::deserialize(&mut buffer).unwrap(), result_rows);
    }

    #[test]
    fn deserialize_set_keyspace() {
        let result = Body::Result(ResultBody::SetKeyspace(ResultSetKeyspace::new("keyspace")));
        let buffer = [
            &[0x00, 0x00, 0x00, 0x03][..], // [int] code SetKeyspace (0x0003)
            &[0x00, 0x08],                 // [string]  keyspace  [short] length
            b"keyspace",                   // keyspace
        ];
        assert_eq!(
            ResultBody::deserialize(&mut buffer.concat().to_vec()).unwrap(),
            result
        );
    }

    #[test]
    fn test_deserialize_schema_change() {
        let result = Body::Result(ResultBody::SchemaChange(
            SchemaChangeBody::default()
                .set_type_of_change("CREATED".to_string())
                .set_target("KEYSPACE".to_string())
                .set_option(OptionTarget::Single("keyspace".to_string())),
        ));
        let buffer = [
            &[0x00, 0x00, 0x00, 0x05][..], // [int] code SchemaChange (0x0005)
            &[0x00, 0x07],                 // [string]  CREATED  [short] length
            b"CREATED",                    // type of change
            &[0x00, 0x08],                 // [string]  KEYSPACE  [short] length
            b"KEYSPACE",                   // target
            &[0x00, 0x08],                 // [string]  keyspace  [short] length
            b"keyspace",                   // keyspace
        ];
        assert_eq!(
            ResultBody::deserialize(&mut buffer.concat().to_vec()).unwrap(),
            result
        );
    }
}
