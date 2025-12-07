use crate::errors::ErrorBody;
use crate::frame::utils::deserialization;
use crate::frame::utils::types::{self, Byte};

#[derive(Debug, Default, PartialEq)]
pub struct Flags {
    pub compression: bool,
    pub tracing: bool,
    pub custom_payload: bool,
    pub warning: bool,
    pub beta: bool,
}

impl Flags {
    pub fn deserialize(buffer: &mut types::SomeBytes) -> Result<Self, ErrorBody> {
        let (mut compression, mut tracing, mut custom_payload, mut warning, mut beta) =
            (false, false, false, false, false);
        let byte = deserialization::byte(buffer)?;
        for bit in 0..8 {
            let mask = 1 << bit;
            match bit {
                0 => compression = byte & mask != 0,
                1 => tracing = byte & mask != 0,
                2 => custom_payload = byte & mask != 0,
                3 => warning = byte & mask != 0,
                4 => beta = byte & mask != 0,
                _ => (),
            }
        }
        Ok(Flags {
            compression,
            tracing,
            custom_payload,
            warning,
            beta,
        })
    }

    pub fn serialize(&self) -> Result<Byte, ErrorBody> {
        let mut byte_flag: u8 = 0;
        if self.compression {
            byte_flag |= 0x01
        }
        if self.tracing {
            byte_flag |= 0x02
        }
        if self.custom_payload {
            byte_flag |= 0x04
        }
        if self.warning {
            byte_flag |= 0x08
        }
        if self.beta {
            byte_flag |= 0x10
        }
        Ok(byte_flag)
    }

    pub fn set_flag(&mut self, flag: u8, value: bool) {
        match flag {
            0x01 => self.compression = value,
            0x02 => self.tracing = value,
            0x04 => self.custom_payload = value,
            0x08 => self.warning = value,
            0x10 => self.beta = value,
            _ => (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialization_no_flags() {
        let flags = Flags {
            compression: false,
            tracing: false,
            custom_payload: false,
            warning: false,
            beta: false,
        };
        assert_eq!(0x00, flags.serialize().unwrap());
    }

    #[test]
    fn test_serialization_all_flags() {
        let flags = Flags {
            compression: true,
            tracing: true,
            custom_payload: true,
            warning: true,
            beta: true,
        };
        let byte_flags: u8 = 0x01 | 0x02 | 0x04 | 0x08 | 0x10;
        assert_eq!(byte_flags, flags.serialize().unwrap());
    }

    #[test]
    fn test_serialization_some_flags() {
        let flags = Flags {
            compression: false,
            tracing: true,
            custom_payload: false,
            warning: true,
            beta: false,
        };
        let byte_flags: u8 = 0x02 | 0x08;
        assert_eq!(byte_flags, flags.serialize().unwrap());
    }
    #[test]
    fn test_no_flags() {
        let flags = Flags::deserialize(&mut [0x00].to_vec()).unwrap();
        assert!(!flags.compression);
        assert!(!flags.tracing);
        assert!(!flags.custom_payload);
        assert!(!flags.warning);
    }

    #[test]
    fn test_flags() {
        let flags = Flags::deserialize(&mut [0x03].to_vec()).unwrap();
        assert!(flags.compression);
        assert!(flags.tracing);
        assert!(!flags.custom_payload);
        assert!(!flags.warning);
        assert!(!flags.beta);
    }

    #[test]
    fn test_all_flags() {
        let flags = Flags::deserialize(&mut [0x1F].to_vec()).unwrap();
        assert!(flags.compression);
        assert!(flags.tracing);
        assert!(flags.custom_payload);
        assert!(flags.warning);
        assert!(flags.beta);
    }

    #[test]
    fn test_ignored_flags() {
        let flags = Flags::deserialize(&mut [0x10].to_vec());
        assert!(flags.is_ok());
    }
}
