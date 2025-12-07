use std::vec;

use crate::errors::ErrorBody;
use crate::frame::body::Body;
use crate::frame::utils::{deserialization, serialization, types};

use crate::frame::body::query::params::QueryParams;

#[derive(Debug, Default, PartialEq)]
pub struct ExecuteBody {
    id: types::ShortBytes,
    result_metadata_id: types::ShortBytes,
    query_params: QueryParams,
}

impl ExecuteBody {
    pub fn deserialize(buffer: &mut Vec<u8>) -> Result<Body, ErrorBody> {
        let id = deserialization::short_bytes(buffer)?;
        let result_metadata_id = deserialization::short_bytes(buffer)?;
        let query_params = QueryParams::deserialize(buffer)?;
        Ok(Body::Execute(ExecuteBody {
            id,
            result_metadata_id,
            query_params,
        }))
    }

    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        s.append(&mut serialization::short_bytes(&self.id)?);
        s.append(&mut serialization::short_bytes(&self.result_metadata_id)?);
        s.append(&mut self.query_params.serialize()?);
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::body::query::flags::QueryFlags;
    use crate::frame::utils::types::{ConsistencyLvl, Values};

    #[test]
    fn test_serialization_execute_body() {
        let body = ExecuteBody {
            id: vec![0x09].into(),
            result_metadata_id: vec![0x01, 0x02].into(),
            query_params: QueryParams {
                consistency: ConsistencyLvl::Quorum,
                flags: QueryFlags::from(0x01FF),
                values: vec![Values::Value(vec![0x01, 0x02]), Values::Null].into(),
                result_page_size: Some(4),
                paging_state: Some(vec![0x04, 0x02, 0xA0, 0xBA]),
                serial_consistency: ConsistencyLvl::Serial,
                timestamp: Some(0),
                keyspace: Some("hola".to_string()),
                now_in_seconds: Some(5),
            },
        };

        let serialized = body.serialize().unwrap();
        let expected: Vec<u8> = vec![
            0x00, 0x01, 0x09, // id
            0x00, 0x02, 0x01, 0x02, // result_metadata_id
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

        assert_eq!(serialized, expected);
    }

    #[test]
    fn test_serialization_min_params() {
        let body = ExecuteBody {
            id: vec![0x09].into(),
            result_metadata_id: vec![0x01, 0x02].into(),
            query_params: QueryParams {
                consistency: ConsistencyLvl::Quorum,
                flags: QueryFlags::from(0x00),
                values: None,
                result_page_size: None,
                paging_state: None,
                serial_consistency: ConsistencyLvl::Serial,
                timestamp: None,
                keyspace: None,
                now_in_seconds: None,
            },
        };

        let serialized = body.serialize().unwrap();
        let expected: Vec<u8> = vec![
            0x00, 0x01, 0x09, // id
            0x00, 0x02, 0x01, 0x02, // result_metadata_id
            0x00, 0x04, // consistency level (QUORUM)
            0x00, 0x00, 0x00, 0x00, // flags
        ];

        assert_eq!(serialized, expected);
    }

    #[test]
    fn test_deserialization_execute_body() {
        let mut buffer = vec![
            0x00, 0x01, 0x09, // id
            0x00, 0x02, 0x01, 0x02, // result_metadata_id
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

        let body = ExecuteBody::deserialize(&mut buffer).unwrap();
        if let Body::Execute(body) = body {
            assert_eq!(body.id.unwrap(), vec![0x09]);
            assert_eq!(body.result_metadata_id.unwrap(), vec![0x01, 0x02]);
            assert_eq!(body.query_params.consistency, ConsistencyLvl::Quorum);
            assert_eq!(body.query_params.flags, QueryFlags::from(0x01FF));
            assert_eq!(
                body.query_params.values,
                vec![Values::Value(vec![0x01, 0x02]), Values::Null].into()
            );
            assert_eq!(body.query_params.result_page_size.unwrap(), 4);
            assert_eq!(
                body.query_params.paging_state.unwrap(),
                vec![0x04, 0x02, 0xA0, 0xBA]
            );
            assert_eq!(body.query_params.serial_consistency, ConsistencyLvl::Serial);
            assert_eq!(body.query_params.timestamp.unwrap(), 0);
            assert_eq!(body.query_params.keyspace.unwrap(), "hola");
            assert_eq!(body.query_params.now_in_seconds.unwrap(), 5);
        } else {
            panic!("Expected ExecuteBody");
        }
    }

    #[test]
    fn test_deserialization_execute_body_empty() {
        let mut buffer = vec![];

        let body = ExecuteBody::deserialize(&mut buffer);
        assert!(body.is_err());
    }

    #[test]
    fn test_deserialization_execute_body_incomplete() {
        let mut buffer = vec![
            0x00, 0x01, 0x09, // id
        ];

        let body = ExecuteBody::deserialize(&mut buffer);
        assert!(body.is_err());
    }
}
