use crate::{
    errors::{ErrorBody, ErrorCode},
    frame::utils::{deserialization, serialization, types::Inet},
};

#[derive(Debug, PartialEq)]

pub struct StatusChangeBody {
    type_of_change: String,
    address: Inet,
}

impl Default for StatusChangeBody {
    fn default() -> Self {
        Self::new()
    }
}

impl StatusChangeBody {
    pub fn new() -> Self {
        StatusChangeBody {
            type_of_change: "".to_string(),
            address: Inet::new(),
        }
    }

    pub fn set_type_of_change(mut self, type_of_change: String) -> Self {
        self.type_of_change = type_of_change;
        self
    }
    pub fn set_address(mut self, address: Inet) -> Self {
        self.address = address;
        self
    }

    pub fn get_type_of_change(&self) -> &String {
        &self.type_of_change
    }

    pub fn get_address(&self) -> &Inet {
        &self.address
    }

    pub fn deserialize(buf: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let type_of_change = deserialization::string(buf)?;
        if type_of_change != "UP" && type_of_change != "DOWN" {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid type of change for status change",
            ));
        }
        let address = deserialization::inet(buf)?;
        Ok(Self {
            type_of_change,
            address,
        })
    }
    pub fn serialize(&self) -> Vec<u8> {
        let mut s = vec![];
        s.append(&mut serialization::string(
            &self.type_of_change,
            serialization::short,
        ));
        s.append(&mut serialization::inet(&self.address));
        s
    }
}

#[cfg(test)]
mod tests {
    use crate::frame::{body::event::status_change::StatusChangeBody, utils::types::Inet};

    #[test]
    fn test_deserialize_status_change_body() {
        let vec = [
            &("DOWN".len() as u16).to_be_bytes()[..],
            b"DOWN",
            &[0x04, 0xA1, 0xB2, 0xC3, 0xD4],
            &(27015 as u32).to_be_bytes(),
        ];
        let stch = StatusChangeBody {
            type_of_change: "DOWN".to_string(),
            address: Inet::new()
                .set_ip(vec![0xA1, 0xB2, 0xC3, 0xD4])
                .set_port(27015),
        };
        assert_eq!(
            stch,
            StatusChangeBody::deserialize(&mut vec.concat()).unwrap()
        );
    }
    #[test]
    fn test_serialize_status_change_body() {
        let stch = StatusChangeBody {
            type_of_change: "UP".to_string(),
            address: Inet::new()
                .set_ip(vec![0xA1, 0xB2, 0xC3, 0xD4])
                .set_port(27015),
        };
        let result = [
            &("UP".len() as u16).to_be_bytes()[..],
            b"UP",
            &[0x04, 0xA1, 0xB2, 0xC3, 0xD4],
            &(27015 as u32).to_be_bytes(),
        ];
        assert_eq!(result.concat().to_vec(), stch.serialize())
    }
}
