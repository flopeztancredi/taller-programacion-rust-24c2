use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::utils::{deserialization, serialization, types};

pub(crate) mod flags;
pub mod prepared;
pub mod result;

#[derive(Debug, PartialEq)]
pub struct TableSpec {
    keyspace: String,
    table: String,
}

impl TableSpec {
    pub fn new(keyspace: String, table: String) -> Self {
        TableSpec { keyspace, table }
    }

    /// Deserializa un TableSpec de un vector de bytes, segun el layout de CQL.
    /// que son dos [string] que representan el keyspace y la tabla.
    ///
    /// # Errores
    /// Devuelve error si no se puede deserializar el string del keyspace o la tabla.
    pub fn deserialize(body: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let keyspace = deserialization::string(body)?;
        let table = deserialization::string(body)?;
        Ok(TableSpec::new(keyspace, table))
    }

    /// Serializa un TableSpec a un vector de bytes, segun el layout de CQL.
    /// que son dos [string] que representan el keyspace y la tabla.
    pub fn serialize(&self) -> Vec<u8> {
        let mut s = vec![];
        s.append(&mut serialization::string(
            &self.keyspace,
            serialization::short,
        ));
        s.append(&mut serialization::string(
            &self.table,
            serialization::short,
        ));
        s
    }

    pub fn get_keyspace(&self) -> &str {
        &self.keyspace
    }

    pub fn get_table(&self) -> &str {
        &self.table
    }
}

#[derive(Debug, PartialEq)]
pub struct ColumnSpec {
    table_spec: Option<TableSpec>,
    name: String,
    cql_type: types::CQLType,
}

impl ColumnSpec {
    pub fn new(
        name: String,
        cql_type: types::CQLType,
        keyspace: Option<&str>,
        table: Option<&str>,
    ) -> Result<Self, ErrorBody> {
        if keyspace.is_none() && table.is_some() {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Error while creating ColumnSpec: cannot specify table without keyspace",
            ));
        }
        let table_spec = if keyspace.is_some() {
            let (Some(ks), Some(tb)) = (keyspace, table) else {
                return Err(ErrorBody::new(
                    ErrorCode::Protocol,
                    "Error while creating ColumnSpec: cannot specify keyspace without table",
                ));
            };
            Some(TableSpec::new(ks.to_string(), tb.to_string()))
        } else {
            None
        };
        Ok(ColumnSpec {
            table_spec,
            name,
            cql_type,
        })
    }

    /// Deserializa un ColumnSpec de un vector de bytes, segun el layout de CQL.
    /// que son un [string] que representa el nombre de la columna y un [option] que representa el tipo de dato.
    ///
    /// # Errores
    /// Devuelve error si no se puede deserializar el string del nombre de la columna o el tipo de dato.
    pub fn deserialize(body: &mut Vec<u8>, ks_and_table: bool) -> Result<Self, ErrorBody> {
        Ok(ColumnSpec {
            table_spec: if ks_and_table {
                Some(TableSpec::deserialize(body)?)
            } else {
                None
            },
            name: deserialization::string(body)?,
            cql_type: deserialization::option(body)?,
        })
    }

    /// Serializa un ColumnSpec a un vector de bytes, segun el layout de CQL.
    /// que son un [string] que representa el nombre de la columna y un [option] que representa el tipo de dato.
    ///
    /// # Errores
    /// Devuelve error si no se puede serializar el tipo de dato.
    pub fn serialize(&self, ks_and_table: bool) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        if ks_and_table {
            let Some(global_table_spec) = &self.table_spec else {
                return Err(ErrorBody::new(
                    ErrorCode::Protocol,
                    "Serialize column spec, global table spec no value",
                ));
            };
            s.append(&mut global_table_spec.serialize());
        }
        s.append(&mut serialization::string(&self.name, serialization::short));
        s.append(&mut serialization::option_cql_type(&self.cql_type)?);
        Ok(s)
    }

    pub fn get_table_spec(&self) -> Option<&TableSpec> {
        self.table_spec.as_ref()
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_cql_type(&self) -> &types::CQLType {
        &self.cql_type
    }

    pub fn get_keyspace(&self) -> Option<&str> {
        self.table_spec.as_ref().map(|ts| ts.get_keyspace())
    }

    pub fn get_table(&self) -> Option<&str> {
        self.table_spec.as_ref().map(|ts| ts.get_table())
    }
}

#[cfg(test)]
mod tests {
    use super::TableSpec;

    #[test]
    fn test_deserialize_global_table_spec() {
        let vec = [
            &("test".len() as u16).to_be_bytes()[..],
            b"test",
            &("test2".len() as u16).to_be_bytes()[..],
            b"test2",
        ];
        let expected = TableSpec {
            keyspace: "test".to_string(),
            table: "test2".to_string(),
        };

        assert_eq!(
            expected,
            TableSpec::deserialize(&mut vec.concat().to_vec()).unwrap()
        );
    }
}
