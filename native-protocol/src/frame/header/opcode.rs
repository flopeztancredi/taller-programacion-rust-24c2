use crate::frame::utils::deserialization;
use crate::{
    errors::{ErrorBody, ErrorCode},
    frame::utils::types,
};

#[derive(Debug, PartialEq)]
pub enum Opcode {
    Error,
    Startup,
    Ready,
    Authenticate,
    Options,
    Supported,
    Query,
    Result,
    Prepare,
    Execute,
    Register,
    Event,
    Batch,
    AuthChallenge,
    AuthResponse,
    AuthSuccess,
}

impl Opcode {
    pub fn deserialize(buffer: &mut types::SomeBytes) -> Result<Opcode, ErrorBody> {
        let byte = deserialization::byte(buffer)?;
        match byte {
            0x00 => Ok(Opcode::Error),
            0x01 => Ok(Opcode::Startup),
            0x02 => Ok(Opcode::Ready),
            0x03 => Ok(Opcode::Authenticate),
            0x05 => Ok(Opcode::Options),
            0x06 => Ok(Opcode::Supported),
            0x07 => Ok(Opcode::Query),
            0x08 => Ok(Opcode::Result),
            0x09 => Ok(Opcode::Prepare),
            0x0A => Ok(Opcode::Execute),
            0x0B => Ok(Opcode::Register),
            0x0C => Ok(Opcode::Event),
            0x0D => Ok(Opcode::Batch),
            0x0E => Ok(Opcode::AuthChallenge),
            0x0F => Ok(Opcode::AuthResponse),
            0x10 => Ok(Opcode::AuthSuccess),
            _ => Err(ErrorBody::new(ErrorCode::Protocol, "Invalid Opcode")),
        }
    }

    pub fn serialize(&self) -> Result<types::Byte, ErrorBody> {
        match self {
            Opcode::Error => Ok(0x00),
            Opcode::Startup => Ok(0x01),
            Opcode::Ready => Ok(0x02),
            Opcode::Authenticate => Ok(0x03),
            Opcode::Options => Ok(0x05),
            Opcode::Supported => Ok(0x06),
            Opcode::Query => Ok(0x07),
            Opcode::Result => Ok(0x08),
            Opcode::Prepare => Ok(0x09),
            Opcode::Execute => Ok(0x0A),
            Opcode::Register => Ok(0x0B),
            Opcode::Event => Ok(0x0C),
            Opcode::Batch => Ok(0x0D),
            Opcode::AuthChallenge => Ok(0x0E),
            Opcode::AuthResponse => Ok(0x0F),
            Opcode::AuthSuccess => Ok(0x10),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialization_opcode() {
        for (opcode, byte) in [
            (Opcode::Error, 0x00),
            (Opcode::Startup, 0x01),
            (Opcode::Ready, 0x02),
            (Opcode::Authenticate, 0x03),
            (Opcode::Options, 0x05),
            (Opcode::Supported, 0x06),
            (Opcode::Query, 0x07),
            (Opcode::Result, 0x08),
            (Opcode::Prepare, 0x09),
            (Opcode::Execute, 0x0A),
            (Opcode::Register, 0x0B),
            (Opcode::Event, 0x0C),
            (Opcode::Batch, 0x0D),
            (Opcode::AuthChallenge, 0x0E),
            (Opcode::AuthResponse, 0x0F),
            (Opcode::AuthSuccess, 0x10),
        ] {
            assert_eq!(byte, opcode.serialize().unwrap());
        }
    }
    #[test]
    fn test_deserialization_opcode() {
        let mut parsed_correctly = true;
        for (opcode, byte) in [
            (Opcode::Error, 0x00),
            (Opcode::Startup, 0x01),
            (Opcode::Ready, 0x02),
            (Opcode::Authenticate, 0x03),
            (Opcode::Options, 0x05),
            (Opcode::Supported, 0x06),
            (Opcode::Query, 0x07),
            (Opcode::Result, 0x08),
            (Opcode::Prepare, 0x09),
            (Opcode::Execute, 0x0A),
            (Opcode::Register, 0x0B),
            (Opcode::Event, 0x0C),
            (Opcode::Batch, 0x0D),
            (Opcode::AuthChallenge, 0x0E),
            (Opcode::AuthResponse, 0x0F),
            (Opcode::AuthSuccess, 0x10),
        ] {
            let parsed_opcode = Opcode::deserialize(&mut vec![byte]).unwrap();
            parsed_correctly = opcode == parsed_opcode;
            if !parsed_correctly {
                break;
            }
        }
        assert!(parsed_correctly);
    }

    #[test]
    fn test_deserialization_invalid_opcode() {
        let opcode = Opcode::deserialize(&mut vec![0xFF]);
        assert!(opcode.is_err());
    }
}
