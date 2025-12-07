use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::utils::deserialization;
use crate::frame::utils::types::{self, Byte};

const PROTOCOL_VERSION: u8 = 5;

#[derive(Debug, PartialEq)]
pub enum MessageType {
    Request,
    Response,
}

#[derive(Debug, PartialEq)]
pub struct Version {
    pub protocol: u8,
    pub message_type: MessageType,
}

impl Version {
    pub fn new_request() -> Version {
        Version {
            protocol: PROTOCOL_VERSION,
            message_type: MessageType::Request,
        }
    }

    pub fn new_response() -> Version {
        Version {
            protocol: PROTOCOL_VERSION,
            message_type: MessageType::Response,
        }
    }

    pub fn deserialize(buffer: &mut types::SomeBytes) -> Result<Version, ErrorBody> {
        let byte = deserialization::byte(buffer)?;
        let version = byte & 0b0111_1111;
        // If other protocol versions are accepted, change to
        // if version != 0
        if version != PROTOCOL_VERSION {
            return Err(ErrorBody::new(ErrorCode::Protocol, "Invalid version"));
        }

        let message_type = match byte & 0b1000_0000 {
            0 => MessageType::Request,
            _ => MessageType::Response,
        };

        Ok(Version {
            protocol: version,
            message_type,
        })
    }

    /// Serializa la version y el tipo de mensaje `Response` o `Request` siendo
    /// este un byte donde tendrá en el bit mas significativo `1` si es `Response`,
    /// o `0` si es `Request`; devuelve este byte dentro de un vector
    ///
    /// # Errores
    /// Devuelve error en caso de que `Version.version` sea menor o igual a `0`
    ///
    /// # Ejemplos
    /// Devuelve:                       
    /// `[ 0x05 ]` en caso de ser un `Request` en la version de protocolo 5             
    /// `[ 0x85 ]` en caso de ser un `Response` en la version de protocolo 5
    pub fn serialize(&self) -> Result<Byte, ErrorBody> {
        if self.protocol == 0 {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Serialize version header, invalid version ",
            ));
        }
        let mut byte_serialization: u8 = self.protocol;
        if self.message_type == MessageType::Response {
            byte_serialization |= 0x80;
        }
        Ok(byte_serialization)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialization_version_response() {
        let version = Version {
            protocol: 5,
            message_type: MessageType::Response,
        };
        let s = version.serialize().unwrap();
        assert_eq!(0x85, s);
    }

    #[test]
    fn test_serialization_version_request() {
        let version = Version {
            protocol: 3,
            message_type: MessageType::Request,
        };
        let s = version.serialize().unwrap();
        assert_eq!(0x03, s);
    }

    #[test]
    fn test_serialization_version_error() {
        let version = Version {
            protocol: 0,
            message_type: MessageType::Request,
        };
        assert!(version.serialize().is_err());
    }

    #[test]
    fn test_deserialization_version_response() {
        let version = Version::deserialize(&mut vec![0x85]).unwrap();
        assert_eq!(version.protocol, 5);
        assert_eq!(version.message_type, MessageType::Response);
    }

    #[test]
    fn test_deserialization_version_request() {
        let version = Version::deserialize(&mut vec![0x05]).unwrap();
        assert_eq!(version.protocol, 5);
        assert_eq!(version.message_type, MessageType::Request);
    }

    #[test]
    fn test_deserialization_version_invalid() {
        let version = Version::deserialize(&mut vec![0x02]);
        assert!(version.is_err())
    }
}
