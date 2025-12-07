use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::body::Body;
use crate::frame::utils::types::{ConsistencyLvl, ValueList, Values};
use crate::frame::utils::{deserialization, serialization};
use params::QueryParams;
use std::cmp::PartialEq;
use std::vec;

pub(crate) mod flags;
pub mod params;

#[derive(Debug, PartialEq, Default)]
pub struct QueryBody {
    pub query: String,
    pub query_params: QueryParams,
}

impl QueryBody {
    /// Deserializa de la tira de bytes y crea un nuevo QueryBody segun el layout de CQL                                    
    /// `<query><query_parameters>` donde la query es un `[long string]` y query_parameters es un `QueryParams`
    ///
    /// # Errores
    /// Devuelve un error si:
    /// * No se puede deserializar la query
    /// * No se puede deserializar los parametros de la query
    pub fn deserialize(body: &mut Vec<u8>) -> Result<Body, ErrorBody> {
        let query_body = QueryBody {
            query: deserialization::long_string(body)?,
            query_params: QueryParams::deserialize(body)?,
        };
        Ok(Body::Query(query_body))
    }

    /// Serializa el QueryBody en una tira de bytes segun el layout de CQL                          
    /// `<query><query_parameters>` donde la query es un `[long string]` y query_parameters es un `QueryParams`
    ///
    /// # Errores
    /// Devuelve un error si:
    /// * No se puede serializar los parametros de la query
    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        s.append(&mut serialization::string(&self.query, serialization::int));
        s.append(&mut self.query_params.serialize()?);
        Ok(s)
    }
}

// Setters
impl QueryBody {
    pub fn set_query(mut self, query: &str) -> Self {
        self.query = query.to_string();
        self
    }

    pub fn set_consistency(mut self, consistency: ConsistencyLvl) -> Self {
        self.query_params.set_consistency(consistency);
        self
    }

    pub fn set_flag(mut self, flag: i32) -> Result<Self, ErrorBody> {
        self.query_params.set_flag(flag, true);
        Ok(self)
    }

    pub fn set_name_values(
        mut self,
        names: Vec<String>,
        values: Vec<String>,
    ) -> Result<Self, ErrorBody> {
        if names.len() != values.len() {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Names and values must have the same length",
            ));
        }

        let mut value_list: ValueList = Vec::new();
        value_list.push(Values::Value(Vec::from(names.len().to_be_bytes())));

        for i in 0..names.len() {
            value_list.push(Values::Value(serialization::string(
                &names[i],
                serialization::short,
            )));
            value_list.push(Values::Value(serialization::string(
                &values[i],
                serialization::short,
            )));
        }

        self.query_params.set_values(value_list);
        Ok(self)
    }

    pub fn set_values(mut self, values: Vec<String>) -> Self {
        let mut value_list: ValueList = Vec::new();
        value_list.push(Values::Value(Vec::from(values.len().to_be_bytes())));
        for value in values {
            value_list.push(Values::Value(serialization::string(
                &value,
                serialization::short,
            )));
        }
        self.query_params.set_values(value_list);
        self
    }

    pub fn set_result_page_size(mut self, result_page_size: i32) -> Self {
        self.query_params.set_result_page_size(result_page_size);
        self
    }

    pub fn set_serial_consistency(
        mut self,
        serial_consistency: ConsistencyLvl,
    ) -> Result<Self, ErrorBody> {
        self.query_params
            .set_serial_consistency(serial_consistency)?;
        Ok(self)
    }

    pub fn set_timestamp(mut self, timestamp: i64) -> Self {
        self.query_params.set_timestamp(timestamp);
        self
    }

    pub fn set_keyspace(mut self, keyspace: &str) -> Self {
        self.query_params.set_keyspace(keyspace.to_string());
        self
    }

    pub fn set_now_in_seconds(mut self, now_in_seconds: i32) -> Self {
        self.query_params.set_now_in_seconds(now_in_seconds);
        self
    }

    pub fn set_paging_state(mut self, paging_state: Vec<u8>) -> Self {
        self.query_params.set_paging_state(Some(paging_state));
        self
    }
}

// Getters
impl QueryBody {
    pub fn get_query(&self) -> &str {
        &self.query
    }

    pub fn get_consistency(&self) -> &ConsistencyLvl {
        self.query_params.get_consistency()
    }

    pub fn get_w_keyspace(&self) -> bool {
        self.query_params.get_w_keyspace()
    }

    pub fn get_keyspace(&self) -> &Option<String> {
        &self.query_params.keyspace
    }

    pub fn get_timestamp(&self) -> Option<i64> {
        self.query_params.timestamp
    }
}

#[cfg(test)]
mod tests {
    use crate::frame::body::query::flags::QueryFlags;
    use crate::frame::utils::types::{ConsistencyLvl, Values};

    use super::*;

    #[test]
    fn test_serialization_query_all_params() {
        let mut query = QueryBody {
            query: "SELECT * FROM table;".to_string(),
            query_params: QueryParams::default(),
        };
        query.query_params.set_flags(0b1_1111_1111);
        query.query_params.set_consistency(ConsistencyLvl::Quorum);
        query
            .query_params
            .set_values(vec![Values::Value(vec![0x01, 0x02]), Values::Null]);
        query.query_params.set_result_page_size(4);
        query
            .query_params
            .set_paging_state(Some(vec![0x04, 0x02, 0xA0, 0xBA]));
        let _ = query
            .query_params
            .set_serial_consistency(ConsistencyLvl::Serial);
        query.query_params.set_timestamp(0xABCDE123);
        query.query_params.set_keyspace("hola".to_string());
        query.query_params.set_now_in_seconds(5);

        let n_bytes_query = ("SELECT * FROM table;".to_string().len() as u32).to_be_bytes();
        let result = [
            &n_bytes_query,
            "SELECT * FROM table;".as_bytes(),
            &[
                0x00,
                0x04, //Quorum default
                0x00,
                0x00,
                0x01,
                0b1111_1111, // todas las flags
                0x00,
                0x02, // n values              habra que
                0x00,
                0x00,
                0x00,
                0x02, // n bytes next value
                0x01,
                0x02, // bytes value
                0xFF,
                0xFF,
                0xFF,
                0xFF, // n bytes, null value
                0x00,
                0x00,
                0x00,
                0x04, // int page_size
                0x00,
                0x00,
                0x00,
                0x04, // int next n bytes
                0x04,
                0x02,
                0xA0,
                0xBA, //bytes paging state
                0x00,
                0x08, //Conistency Serial
                0x00,
                0x00,
                0x00,
                0x00,
                0xAB,
                0xCD,
                0xE1,
                0x23, //timestamp
                0x00,
                0x04, //n bytes next string
                0x68,
                0x6F,
                0x6C,
                0x61, // hola a bytes
                0x00,
                0x00,
                0x00,
                0x05,
            ],
        ];

        assert_eq!(result.concat(), query.serialize().unwrap());
    }

    #[test]
    fn test_serialization_query_some_params() {
        let mut query = QueryBody {
            query: "SELECT * FROM table;".to_string(),
            query_params: QueryParams::default(),
        };
        query.query_params.set_flags(0b1001_0111);
        query.query_params.set_consistency(ConsistencyLvl::Quorum);
        query.query_params.set_values(vec![
            Values::NotSet,
            Values::Value(vec![0x01, 0x02]),
            Values::Null,
        ]);
        query.query_params.set_result_page_size(4);
        let _ = query
            .query_params
            .set_serial_consistency(ConsistencyLvl::Serial);
        query.query_params.set_keyspace("hola".to_string());

        let n_bytes_query = ("SELECT * FROM table;".to_string().len() as u32).to_be_bytes();
        let result = [
            &n_bytes_query,
            "SELECT * FROM table;".as_bytes(),
            &[
                0x00,
                0x04, //Quorum default
                0x00,
                0x00,
                0x00,
                0b1001_0111, // todas las flags
                0x00,
                0x03, // n values              habra que ver como es lo de los names
                0xFF,
                0xFF,
                0xFF,
                0xFE, // n bytes, not set value
                0x00,
                0x00,
                0x00,
                0x02, // n bytes next value
                0x01,
                0x02, // bytes value
                0xFF,
                0xFF,
                0xFF,
                0xFF, // n bytes, null value
                0x00,
                0x00,
                0x00,
                0x04, // int page_size
                0x00,
                0x08, //Conistency Serial
                0x00,
                0x04, //n bytes next string
                0x68,
                0x6F,
                0x6C,
                0x61,
            ],
        ];

        assert_eq!(result.concat(), query.serialize().unwrap());
    }

    #[test]
    fn test_serialization_query_without_params() {
        let mut query = QueryBody {
            query: "SELECT * FROM table;".to_string(),
            query_params: QueryParams::default(),
        };
        query.query_params.set_consistency(ConsistencyLvl::All);

        let n_bytes_query = ("SELECT * FROM table;".to_string().len() as u32).to_be_bytes();
        let result = [
            &n_bytes_query,
            "SELECT * FROM table;".as_bytes(),
            &[
                0x00,
                0x05, //All consistency
                0x00,
                0x00,
                0x00,
                0b0000_0000, // todas las flags
            ],
        ];

        assert_eq!(result.concat(), query.serialize().unwrap());
    }

    #[test]
    fn test_deserialization_query_all_params() {
        use crate::frame::body::Body;
        let buffer = vec![
            0x00, 0x00, 0x00, 20, // query string length (20 bytes)
            0x53, 0x45, 0x4C, 0x45, 0x43, 0x54, 0x20, 0x2A, 0x20, 0x46, 0x52, 0x4F, 0x4D, 0x20,
            0x74, 0x61, 0x62, 0x6C, 0x65, 0x3B, // query (SELECT * FROM table;)
            0x00, 0x04, // consistency level (QUORUM)
            0x00, 0x00, 0x01, 0xFF, // flags
            0x00, 0x02, // number of values (2)
            0x00, 0x00, 0x00, 0x02, // values length (2)
            0x01, 0x02, // values (1, 2)
            0xFF, 0xFF, 0xFF, 0xFF, // values length (NULL)
            0x00, 0x00, 0x00, 0x04, // page size (4 rows)
            0x00, 0x00, 0x00, 0x04, // paging state length (4 bytes)
            0x04, 0x02, 0xA0, 0xBA, // paging state
            0x00, 0x08, // serial consistency (SERIAL)
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // timestamp
            0x00, 0x04, // keyspace length (4 bytes)
            0x68, 0x6F, 0x6C, 0x61, // keyspace
            0x00, 0x00, 0x00, 0x05, // now in seconds
        ];

        let body = QueryBody::deserialize(&mut buffer.clone()).unwrap();
        if let Body::Query(query_body) = body {
            assert_eq!(query_body.query, "SELECT * FROM table;");
            assert_eq!(query_body.query_params.consistency, ConsistencyLvl::Quorum);
            assert_eq!(query_body.query_params.flags, QueryFlags::from(0x01FF));
            assert_eq!(
                query_body.query_params.values,
                vec![Values::Value(vec![0x01, 0x02]), Values::Null].into()
            );
            assert_eq!(query_body.query_params.result_page_size.unwrap(), 4);
            assert_eq!(
                query_body.query_params.paging_state.unwrap(),
                vec![0x04, 0x02, 0xA0, 0xBA]
            );
            assert_eq!(
                query_body.query_params.serial_consistency,
                ConsistencyLvl::Serial
            );
            assert_eq!(query_body.query_params.timestamp.unwrap(), 0);
            assert_eq!(query_body.query_params.keyspace.unwrap(), "hola");
            assert_eq!(query_body.query_params.now_in_seconds.unwrap(), 5);
        } else {
            panic!("Expected QueryBody");
        }
    }

    #[test]
    fn test_deserialization_query_no_params() {
        use crate::frame::body::Body;
        let buffer = vec![
            0x00, 0x00, 0x00, 20, // query string length (20 bytes)
            0x53, 0x45, 0x4C, 0x45, 0x43, 0x54, 0x20, 0x2A, 0x20, 0x46, 0x52, 0x4F, 0x4D, 0x20,
            0x74, 0x61, 0x62, 0x6C, 0x65, 0x3B, // query (SELECT * FROM table;)
            0x00, 0x05, // consistency level (ALL)
            0x00, 0x00, 0x00, 0x00, // flags
        ];

        let body = QueryBody::deserialize(&mut buffer.clone()).unwrap();
        if let Body::Query(query_body) = body {
            assert_eq!(query_body.query, "SELECT * FROM table;");
            assert_eq!(query_body.query_params.consistency, ConsistencyLvl::All);
            assert_eq!(query_body.query_params.flags, QueryFlags::from(0x00));
        } else {
            panic!("Expected QueryBody");
        }
    }

    #[test]
    fn test_set_get_query() {
        let query = QueryBody::default();
        let query = query.set_query("SELECT * FROM table;");
        assert_eq!(query.get_query(), "SELECT * FROM table;");
    }

    #[test]
    fn test_set_get_consistency() {
        let query = QueryBody::default();
        let query = query.set_consistency(ConsistencyLvl::Quorum);
        assert_eq!(query.get_consistency(), &ConsistencyLvl::Quorum);
    }

    #[test]
    fn test_set_get_keyspace() {
        let query = QueryBody::default();
        let query = query.set_keyspace("hola");
        assert_eq!(query.get_keyspace(), &Some("hola".to_string()));
    }

    #[test]
    fn test_set_get_w_keyspace() {
        let query = QueryBody::default();
        let query = query.set_keyspace("hola");
        assert_eq!(query.get_w_keyspace(), true);
    }
}
