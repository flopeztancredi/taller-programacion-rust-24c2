use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::header::{flags::Flags, opcode::Opcode, version::Version};
use crate::frame::utils::deserialization;

mod flags;
pub mod opcode;
pub mod version;

const HEADER_SIZE: usize = 9;

pub const FLAG_COMPRESSION: u8 = 0x01;
pub const FLAG_TRACING: u8 = 0x02;
pub const FLAG_CUSTOM_PAYLOAD: u8 = 0x04;
pub const FLAG_WARNING: u8 = 0x08;
pub const FLAG_BETA: u8 = 0x10;

#[derive(Debug, PartialEq)]
pub struct Header {
    pub version: Version,
    pub flags: Flags,
    pub stream: u16,
    pub opcode: Opcode,
    pub length: u32,
}

impl Header {
    pub fn new(version: Version, flags: Flags, stream: u16, opcode: Opcode, length: u32) -> Header {
        Header {
            version,
            flags,
            stream,
            opcode,
            length,
        }
    }

    pub fn deserialize(buffer: &mut Vec<u8>) -> Result<Header, ErrorBody> {
        if buffer.len() < HEADER_SIZE {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Not enough bytes to parse header",
            ));
        }

        let version = Version::deserialize(buffer)?;
        let flags = Flags::deserialize(buffer)?;
        let stream = deserialization::short(buffer)?;
        let opcode = Opcode::deserialize(buffer)?;
        let length = deserialization::uint(buffer)?;
        Ok(Header {
            version,
            flags,
            stream,
            opcode,
            length,
        })
    }

    /// Serializa el header del frame el cual esta dividido en:                 
    /// version: `1 byte`                     
    /// flags:   `1 byte`                 
    /// stream:  `2 bytes`                    
    /// opcode:  `1 byte`                   
    /// length:  `4 bytes`              
    ///
    /// Devuelve un` Vec<u8>` con esta informacion en ese respectivo orden
    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s: Vec<u8> = vec![];
        s.push(self.version.serialize()?);
        s.push(self.flags.serialize()?);
        s.append(&mut self.serialize_stream()?);
        s.push(self.opcode.serialize()?);
        s.append(&mut self.serialize_length()?);
        Ok(s)
    }

    fn serialize_stream(&self) -> Result<Vec<u8>, ErrorBody> {
        Ok(Vec::from(self.stream.to_be_bytes()))
    }

    fn serialize_length(&self) -> Result<Vec<u8>, ErrorBody> {
        Ok(Vec::from(self.length.to_be_bytes()))
    }
}

// Extra methods for constructing and manipulating the header
impl Header {
    pub fn default(request: bool, opcode: Opcode) -> Self {
        Header {
            version: if request {
                Version::new_request()
            } else {
                Version::new_response()
            },
            flags: Flags::default(),
            stream: 0x0000,
            opcode,
            length: 0x00000000,
        }
    }

    pub fn set_flag(mut self, flag: u8, value: bool) -> Self {
        self.flags.set_flag(flag, value);
        self
    }

    pub fn set_stream(mut self, s: u16) -> Self {
        self.stream = s;
        self
    }

    pub fn set_opcode(mut self, op: Opcode) -> Self {
        self.opcode = op;
        self
    }

    pub fn set_length(mut self, l: u32) -> Self {
        self.length = l;
        self
    }

    pub fn get_length(&self) -> usize {
        self.length as usize
    }

    pub fn get_opcode(&self) -> &Opcode {
        &self.opcode
    }

    pub fn get_stream(&self) -> u16 {
        self.stream
    }
}

#[cfg(test)]
mod tests {
    use super::version::MessageType;
    use super::*;

    #[test]
    fn test_serialization_header_response() {
        let header = Header {
            version: Version {
                protocol: 5,
                message_type: MessageType::Response,
            },
            flags: Flags {
                compression: false,
                tracing: true,
                custom_payload: true,
                warning: true,
                beta: false,
            },
            stream: 1,
            opcode: Opcode::Execute,
            length: 2695938256,
        };
        let result = Vec::from([
            0x85,               //version 5 and Response
            0x02 | 0x04 | 0x08, // flags
            0x00,
            0x01, //stream 1
            0x0A, //code execute
            0xA0,
            0xB0,
            0xC0,
            0xD0, //length
        ]);
        assert_eq!(result, header.serialize().unwrap());
    }

    #[test]
    fn test_serialization_header_request() {
        let header = Header {
            version: Version {
                protocol: 3,
                message_type: MessageType::Request,
            },
            flags: Flags {
                compression: true,
                tracing: false,
                custom_payload: true,
                warning: true,
                beta: true,
            },
            stream: 55,
            opcode: Opcode::Supported,
            length: 1010101010,
        };
        let result = Vec::from([
            0x03,                      //version 3 and Request
            0x01 | 0x04 | 0x08 | 0x10, // flags
            0x00,
            0x37, //stream 55
            0x06, //code execute
            0x3C,
            0x34,
            0xEB,
            0x12, //length
        ]);
        assert_eq!(result, header.serialize().unwrap());
    }
    #[test]
    fn test_deserialization_header_response() {
        let mut buffer = vec![
            0x85, // Response, Version 5
            0x03, // Compression, tracing
            0x00, 0x00, // Stream 0
            0x00, // Opcode Error
            0x0A, 0x00, 0x00, 0x00, // Length: 167772160
        ];
        let header = Header::deserialize(&mut buffer).unwrap();
        assert_eq!(header.version.protocol, 5);
        assert_eq!(header.version.message_type, MessageType::Response);
        assert!(header.flags.compression);
        assert!(header.flags.tracing);
        assert!(!header.flags.custom_payload);
        assert!(!header.flags.warning);
        assert!(!header.flags.beta);
        assert_eq!(header.stream, 0);
        assert_eq!(header.opcode, Opcode::Error);
        assert_eq!(header.length, 167772160);
    }

    #[test]
    fn test_deserialization_header_request() {
        let mut buffer = vec![
            0x05, // Request, Version 5
            0x00, // No flags
            0x00, 0x00, // Stream 0
            0x07, // Opcode Query
            0x00, 0x00, 0x00, 0x00, // Length: 0
        ];
        let header = Header::deserialize(&mut buffer).unwrap();
        assert_eq!(header.version.protocol, 5);
        assert_eq!(header.version.message_type, MessageType::Request);
        assert!(!header.flags.compression);
        assert!(!header.flags.tracing);
        assert!(!header.flags.custom_payload);
        assert!(!header.flags.warning);
        assert!(!header.flags.beta);
        assert_eq!(header.stream, 0);
        assert_eq!(header.opcode, Opcode::Query);
        assert_eq!(header.length, 0);
    }

    #[test]
    fn test_deserialization_header_not_enough_bytes() {
        let mut buffer = vec![0x00; 8];
        let result = Header::deserialize(&mut buffer);
        assert!(result.is_err());
    }

    #[test]
    fn test_deserialization_header_invalid_version() {
        let mut buffer = vec![
            0x00, // Invalid version
            0x03, // Compression, tracing
            0x00, 0x00, // Stream 0
            0x00, // Opcode Error
            0x0A, 0x00, 0x00, 0x00, // Length: 167772160
        ];
        let result = Header::deserialize(&mut buffer);
        assert!(result.is_err());
    }
}
