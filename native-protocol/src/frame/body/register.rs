use std::vec;

use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::body::event::EventChange;
use crate::frame::body::Body;
use crate::frame::utils::{deserialization, serialization};

#[derive(Debug, Default, PartialEq)]
pub struct RegisterBody {
    events: Vec<EventChange>,
}

impl RegisterBody {
    pub fn deserialize(buffer: &mut Vec<u8>) -> Result<Body, ErrorBody> {
        let mut events: Vec<EventChange> = Vec::new();
        for event in deserialization::string_list(buffer)? {
            match event.as_str() {
                "TOPOLOGY_CHANGE" => events.push(EventChange::Topology),
                "STATUS_CHANGE" => events.push(EventChange::Status),
                "SCHEMA_CHANGE" => events.push(EventChange::Schema),
                _ => {
                    return Err(ErrorBody::new(ErrorCode::Protocol, "Invalid event type"));
                }
            }
        }
        Ok(Body::Register(RegisterBody { events }))
    }

    /// Serializa el cuerpo del register en una `[string list]` el cual tiene un n que es un `[short]` que indica los n argumentos
    /// que estaran a continuacion, los cuales seran `[string]` dado por el tipo de evento, esto servira para decirle al servidor
    /// cuales de esos eventos quiere estar notificado el cliente o usuario
    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        s.append(&mut serialization::short(self.events.len()));
        for event in &self.events {
            s.append(&mut event.serialize());
        }
        Ok(s)
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_serialization_register_body_all_events() {
        let register = RegisterBody {
            events: Vec::from([
                EventChange::Schema,
                EventChange::Status,
                EventChange::Topology,
            ]),
        };

        let length_schema_str: u16 = "SCHEMA_CHANGE".to_string().len() as u16;
        let length_status_str = "STATUS_CHANGE".to_string().len() as u16;
        let length_topology_str = "TOPOLOGY_CHANGE".to_string().len() as u16;

        let n_bytes_length_schema = length_schema_str.to_be_bytes();
        let n_bytes_length_status = length_status_str.to_be_bytes();
        let n_bytes_length_topology = length_topology_str.to_be_bytes();

        let serialization_result = [
            &[0x00, 0x03],
            &n_bytes_length_schema,
            "SCHEMA_CHANGE".as_bytes(),
            &n_bytes_length_status,
            "STATUS_CHANGE".as_bytes(),
            &n_bytes_length_topology,
            "TOPOLOGY_CHANGE".as_bytes(),
        ];
        assert_eq!(register.serialize().unwrap(), serialization_result.concat());
    }

    #[test]
    fn test_serialization_register_body_some_events() {
        let register = RegisterBody {
            events: Vec::from([EventChange::Topology, EventChange::Schema]),
        };

        let n_bytes_length_schema = ("SCHEMA_CHANGE".to_string().len() as u16).to_be_bytes();
        let n_bytes_length_topology = ("TOPOLOGY_CHANGE".to_string().len() as u16).to_be_bytes();

        let serialization_result = [
            &[0x00, 0x02],
            &n_bytes_length_topology,
            "TOPOLOGY_CHANGE".as_bytes(),
            &n_bytes_length_schema,
            b"SCHEMA_CHANGE",
        ];
        assert_eq!(register.serialize().unwrap(), serialization_result.concat());
    }

    #[test]
    fn test_deserialization_register_body() {
        let mut buffer = vec![
            0x00, 0x03, // list len
            0x00, 0x0D, // string len
            0x53, 0x43, 0x48, 0x45, 0x4D, 0x41, 0x5F, 0x43, 0x48, 0x41, 0x4E, 0x47,
            0x45, // SCHEMA_CHANGE
            0x00, 0x0D, // string len
            0x53, 0x54, 0x41, 0x54, 0x55, 0x53, 0x5F, 0x43, 0x48, 0x41, 0x4E, 0x47,
            0x45, // STATUS_CHANGE
            0x00, 0x0F, // string len
            0x54, 0x4F, 0x50, 0x4F, 0x4C, 0x4F, 0x47, 0x59, 0x5F, 0x43, 0x48, 0x41, 0x4E, 0x47,
            0x45, // TOPOLOGY_CHANGE
        ];

        let body = RegisterBody::deserialize(&mut buffer).unwrap();
        if let Body::Register(_) = body {
        } else {
            panic!("Expected RegisterBody");
        }
    }

    #[test]
    fn test_deserialization_register_body_invalid_event() {
        let mut buffer = vec![
            0x00, 0x03, // list len
            0x00, 0x0D, // string len
            0x53, 0x43, 0x48, 0x45, 0x4D, 0x41, 0x5F, 0x43, 0x48, 0x41, 0x4E, 0x47,
            0x45, // SCHEMA_CHANGE
            0x00, 0x0D, // string len
            0x53, 0x54, 0x41, 0x54, 0x55, 0x53, 0x5F, 0x43, 0x48, 0x41, 0x4E, 0x47,
            0x45, // STATUS_CHANGE
            0x00, 0x0D, // string len
            0x49, 0x4E, 0x56, 0x41, 0x4C, 0x49, 0x44, 0x5F, 0x45, 0x56, 0x45, 0x4E,
            0x54, // INVALID_EVENT
        ];

        let body = RegisterBody::deserialize(&mut buffer);
        let Err(err_body) = body else {
            panic!("Expected ErrorBody");
        };

        assert_eq!(err_body.error_code(), &ErrorCode::Protocol);
        assert_eq!(err_body.error_message(), "Invalid event type");
    }
}
