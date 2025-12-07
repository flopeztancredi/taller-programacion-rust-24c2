use crate::{
    errors::{ErrorBody, ErrorCode},
    frame::utils::{deserialization, serialization, types::Inet},
};

#[derive(Debug, PartialEq)]

pub struct TopologyChangeBody {
    type_of_change: String,
    address: Inet,
}

impl Default for TopologyChangeBody {
    fn default() -> Self {
        Self::new()
    }
}

impl TopologyChangeBody {
    pub fn new() -> Self {
        TopologyChangeBody {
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
        if type_of_change != "NEW_NODE" && type_of_change != "REMOVED_NODE" {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid type of change for topology change",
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
    use crate::frame::{body::event::TopologyChangeBody, utils::types::Inet};

    #[test]
    fn test_deserialize_topology_change_body() {
        let vec = [
            &("NEW_NODE".len() as u16).to_be_bytes()[..],
            b"NEW_NODE",
            &[0x04, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00, 0x00, 0x0A],
        ];

        let tpch = TopologyChangeBody {
            type_of_change: "NEW_NODE".to_string(),
            address: Inet::new()
                .set_ip(vec![0x01, 0x02, 0x03, 0x04])
                .set_port(10),
        };
        assert_eq!(
            tpch,
            TopologyChangeBody::deserialize(&mut vec.concat()).unwrap()
        )
    }
    #[test]
    fn test_serialize_topology_change_body() {
        let tpch = TopologyChangeBody {
            type_of_change: "NEW_NODE".to_string(),
            address: Inet::new()
                .set_ip(vec![0x01, 0x02, 0x03, 0x04])
                .set_port(10),
        };
        let result = [
            &("NEW_NODE".len() as u16).to_be_bytes()[..],
            b"NEW_NODE",
            &[0x04, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00, 0x00, 0x0A],
        ];
        assert_eq!(result.concat().to_vec(), tpch.serialize())
    }
}
