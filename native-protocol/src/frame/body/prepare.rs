use std::vec;

use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::body::Body;
use crate::frame::utils::{deserialization, serialization};

#[derive(Debug, Default, PartialEq)]
pub struct PrepareBody {
    query: String,
    flags: i32,
    keyspace: Option<String>,
}

impl PrepareBody {
    pub fn deserialize(buffer: &mut Vec<u8>) -> Result<Body, ErrorBody> {
        let query = deserialization::long_string(buffer)?;
        let flags = deserialization::int(buffer)?;
        let keyspace = match flags {
            0x01 => Some(deserialization::string(buffer)?),
            _ => None,
        };

        Ok(Body::Prepare(PrepareBody {
            query,
            flags,
            keyspace,
        }))
    }

    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        s.append(&mut serialization::string(&self.query, serialization::int));

        s.append(&mut serialization::int(self.flags as usize));
        if self.flags & 0x01 != 0 {
            let Some(key_space) = &self.keyspace else {
                return Err(ErrorBody::new(
                    ErrorCode::Protocol,
                    "Serialize prepare, flag key space set with no value",
                ));
            };
            s.append(&mut serialization::string(key_space, serialization::short));
        }

        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialization_prepare_body() {
        let body = PrepareBody {
            query: String::from("SELECT * FROM test"),
            flags: 0x01,
            keyspace: Some(String::from("keyspace")),
        };

        let serialized = body.serialize().unwrap();
        let expected: Vec<u8> = vec![
            0, 0, 0, 18, // query
            83, 69, 76, 69, 67, 84, 32, 42, 32, 70, 82, 79, 77, 32, 116, 101, 115,
            116, // SELECT * FROM test
            0, 0, 0, 1, // flags
            0, 8, // keyspace
            107, 101, 121, 115, 112, 97, 99, 101, // keyspace
        ];

        assert_eq!(serialized, expected);
    }

    #[test]
    fn test_deserialization_prepare_body() {
        let mut buffer = vec![
            0, 0, 0, 18, // query
            83, 69, 76, 69, 67, 84, 32, 42, 32, 70, 82, 79, 77, 32, 116, 101, 115,
            116, // SELECT * FROM test
            0, 0, 0, 1, // flags
            0, 8, // keyspace
            107, 101, 121, 115, 112, 97, 99, 101, // keyspace
        ];

        let body = PrepareBody::deserialize(&mut buffer).unwrap();
        if let Body::Prepare(body) = body {
            assert_eq!(body.query, String::from("SELECT * FROM test"));
            assert_eq!(body.flags, 0x01);
            assert_eq!(body.keyspace.unwrap(), String::from("keyspace"));
        } else {
            panic!("Expected PrepareBody");
        }
    }
}
