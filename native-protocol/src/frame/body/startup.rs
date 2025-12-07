use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::body::Body;
use crate::frame::utils::{deserialization, serialization};

const CQL_VERSION: &str = "3.0.0";
const COMPRESSORS: [&str; 2] = ["lz4", "snappy"];

#[derive(Debug, Default, PartialEq)]
pub struct StartupBody {
    cql_version: String,
    compression: Option<String>,
}

impl StartupBody {
    pub fn new() -> StartupBody {
        StartupBody {
            cql_version: String::new(),
            compression: None,
        }
    }

    pub fn default() -> StartupBody {
        StartupBody {
            cql_version: CQL_VERSION.to_string(),
            compression: None,
        }
    }

    pub fn get_cql_version(&self) -> &str {
        &self.cql_version
    }

    pub fn get_compression(&self) -> Option<&String> {
        self.compression.as_ref()
    }

    pub fn set_cql_version(&mut self, cql_version: String) -> Result<(), ErrorBody> {
        if cql_version != CQL_VERSION {
            return Err(ErrorBody::new(ErrorCode::Protocol, "Invalid CQL version"));
        }
        self.cql_version = cql_version;
        Ok(())
    }

    pub fn set_compression(&mut self, compression: String) -> Result<(), ErrorBody> {
        if !COMPRESSORS.contains(&compression.as_str()) {
            return Err(ErrorBody::new(ErrorCode::Protocol, "Invalid compression"));
        }
        self.compression = Some(compression);
        Ok(())
    }

    pub fn deserialize(body: &mut Vec<u8>) -> Result<Body, ErrorBody> {
        if body.is_empty() {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid startup option, body empty",
            ));
        }

        let mut startup_body = StartupBody::new();
        let map = deserialization::string_map(body)?;
        for (key, value) in map {
            match key.as_str() {
                "CQL_VERSION" => startup_body.set_cql_version(value)?,
                "COMPRESSION" => startup_body.set_compression(value)?,
                "DRIVER_VERSION" => {}
                "DRIVER_NAME" => {}
                _ => {
                    return Err(ErrorBody::new(
                        ErrorCode::Protocol,
                        "Invalid startup option",
                    ));
                }
            }
        }
        Ok(Body::Startup(startup_body))
    }

    /// Serializa el cuerpo del startup, siendo este un [string map]
    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s: Vec<u8> = match &self.compression {
            Some(_) => vec![0x00, 0x02],
            _ => vec![0x00, 0x01],
        };

        s.append(&mut serialization::string(
            &String::from("CQL_VERSION"),
            serialization::short,
        ));

        s.append(&mut serialization::string(
            &self.cql_version,
            serialization::short,
        ));

        if let Some(compression) = &self.compression {
            s.append(&mut serialization::string(
                &String::from("COMPRESSION"),
                serialization::short,
            ));

            s.append(&mut serialization::string(
                compression,
                serialization::short,
            ));
        }

        Ok(s)
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_serialization_startup_body() {
        let startup = StartupBody {
            cql_version: "3.0.0".to_string(),
            compression: Some("abc".to_string()),
        };

        let expected = [
            &[0x00, 0x02],
            &("CQL_VERSION".to_string().len() as u16).to_be_bytes(),
            "CQL_VERSION".as_bytes(),
            &("3.0.0".to_string().len() as u16).to_be_bytes(),
            "3.0.0".as_bytes(),
            &("COMPRESSION".to_string().len() as u16).to_be_bytes(),
            "COMPRESSION".as_bytes(),
            &("abc".to_string().len() as u16).to_be_bytes(),
            "abc".as_bytes(),
        ];

        assert_eq!(startup.serialize().unwrap(), expected.concat());
    }

    #[test]
    fn test_serialization_startup_body_no_compression() {
        let startup = StartupBody {
            cql_version: "3.0.0".to_string(),
            compression: None,
        };

        let expected = [
            &[0x00, 0x01],
            &("CQL_VERSION".to_string().len() as u16).to_be_bytes(),
            "CQL_VERSION".as_bytes(),
            &("3.0.0".to_string().len() as u16).to_be_bytes(),
            "3.0.0".as_bytes(),
        ];

        assert_eq!(startup.serialize().unwrap(), expected.concat());
    }

    #[test]
    fn test_deserialization_startup_body() {
        let mut buffer = vec![
            0x00, 0x02, // map size
            0x00, 0x0B, // key length
            b'C', b'Q', b'L', b'_', b'V', b'E', b'R', b'S', b'I', b'O', b'N', // key
            0x00, 0x05, // value length
            b'3', b'.', b'0', b'.', b'0', // value
            0x00, 0x0B, // key length
            b'C', b'O', b'M', b'P', b'R', b'E', b'S', b'S', b'I', b'O', b'N', // key
            0x00, 0x03, // value length
            b'l', b'z', b'4', // value
        ];
        let body = StartupBody::deserialize(&mut buffer).unwrap();
        if let Body::Startup(_) = body {
        } else {
            panic!("Expected StartupBody");
        }
    }

    #[test]
    fn test_deserialization_startup_body_invalid_option() {
        let mut buffer = vec![
            0x00, 0x03, // map size
            0x00, 0x0B, // key length
            b'C', b'Q', b'L', b'_', b'V', b'E', b'R', b'S', b'I', b'O', b'N', // key
            0x00, 0x05, // value length
            b'3', b'.', b'0', b'.', b'0', // value
            0x00, 0x0B, // key length
            b'C', b'O', b'M', b'P', b'R', b'E', b'S', b'S', b'I', b'O', b'N', // key
            0x00, 0x06, // value length
            b's', b'n', b'a', b'p', b'p', b'y', // value
            0x00, 0x0A, // key length
            b'U', b'N', b'K', b'N', b'O', b'W', b'N', b'K', b'E', b'Y', // key
            0x00, 0x03, // value length
            b'a', b'b', b'c', // value
        ];
        let body = StartupBody::deserialize(&mut buffer);
        let Err(err_body) = body else {
            panic!("Expected ErrorBody");
        };

        assert_eq!(err_body.error_code(), &ErrorCode::Protocol);
        assert_eq!(err_body.error_message(), "Invalid startup option");
    }

    #[test]
    fn test_deserialization_startup_body_empty() {
        let mut buffer = vec![];
        let body = StartupBody::deserialize(&mut buffer);
        let Err(err_body) = body else {
            panic!("Expected ErrorBody");
        };

        assert_eq!(err_body.error_code(), &ErrorCode::Protocol);
        assert_eq!(
            err_body.error_message(),
            "Invalid startup option, body empty"
        );
    }
}
