mod topology_change;
pub use schema_change::SchemaChangeBody;
use status_change::StatusChangeBody;
use topology_change::TopologyChangeBody;
pub mod schema_change;
mod status_change;
use crate::{
    errors::{ErrorBody, ErrorCode},
    frame::utils::{deserialization, serialization},
};

#[derive(Debug, PartialEq)]
pub enum EventChange {
    Topology,
    Status,
    Schema,
}
impl EventChange {
    pub fn deserialize(buf: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let type_change = deserialization::string(buf)?;
        match type_change.as_str() {
            "TOPOLOGY_CHANGE" => Ok(EventChange::Topology),
            "STATUS_CHANGE" => Ok(EventChange::Status),
            "SCHEMA_CHANGE" => Ok(EventChange::Schema),
            _ => Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Deserialize Event type, invalid type",
            )),
        }
    }
    pub fn serialize(&self) -> Vec<u8> {
        match self {
            EventChange::Topology => {
                serialization::string(&String::from("TOPOLOGY_CHANGE"), serialization::short)
            }
            EventChange::Status => {
                serialization::string(&String::from("STATUS_CHANGE"), serialization::short)
            }
            EventChange::Schema => {
                serialization::string(&String::from("SCHEMA_CHANGE"), serialization::short)
            }
        }
    }
}

#[derive(Debug, PartialEq)]

pub enum TypeEventBody {
    TopologyChange(TopologyChangeBody),
    StatusChangeBody(StatusChangeBody),
    SchemaChangeBody(SchemaChangeBody),
}

impl TypeEventBody {
    pub fn deserialize(buf: &mut Vec<u8>, type_change: &EventChange) -> Result<Self, ErrorBody> {
        match type_change {
            EventChange::Topology => {
                let tpch_type = TopologyChangeBody::deserialize(buf)?;
                Ok(Self::TopologyChange(tpch_type))
            }

            EventChange::Status => {
                let stch = StatusChangeBody::deserialize(buf)?;
                Ok(Self::StatusChangeBody(stch))
            }
            EventChange::Schema => {
                let sch_type = SchemaChangeBody::deserialize(buf)?;
                Ok(Self::SchemaChangeBody(sch_type))
            }
        }
    }
    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        match self {
            TypeEventBody::TopologyChange(topology_change) => Ok(topology_change.serialize()),
            TypeEventBody::StatusChangeBody(status_change) => Ok(status_change.serialize()),
            TypeEventBody::SchemaChangeBody(schema_change) => Ok(schema_change.serialize()),
        }
    }
}

#[derive(Debug, PartialEq)]

pub struct EventBody {
    type_event: EventChange,
    type_event_body: TypeEventBody,
}

impl Default for EventBody {
    fn default() -> Self {
        Self::new()
    }
}

impl EventBody {
    pub fn new() -> Self {
        EventBody {
            type_event: EventChange::Topology,
            type_event_body: TypeEventBody::TopologyChange(TopologyChangeBody::new()),
        }
    }
    pub fn set_type_event(mut self, type_event: EventChange) -> Self {
        self.type_event = type_event;
        self
    }
    pub fn set_type_event_body(mut self, type_event_body: TypeEventBody) -> Self {
        self.type_event_body = type_event_body;
        self
    }
    pub fn get_type_event(&self) -> &EventChange {
        &self.type_event
    }
    pub fn get_type_event_body(&self) -> &TypeEventBody {
        &self.type_event_body
    }

    pub fn deserialize(buf: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let type_event = EventChange::deserialize(buf)?;
        let type_event_body = TypeEventBody::deserialize(buf, &type_event)?;
        Ok(Self::new()
            .set_type_event(type_event)
            .set_type_event_body(type_event_body))
    }

    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        s.append(&mut self.type_event.serialize());
        s.append(&mut self.type_event_body.serialize()?);
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use crate::frame::utils::types::Inet;

    use super::{topology_change::TopologyChangeBody, EventBody, EventChange, TypeEventBody};

    #[test]
    fn test_deserialize_event_body_topology() {
        let type_of_change = "NEW_NODE".to_string();
        let address = Inet::new().set_ip(vec![127, 0, 0, 1]).set_port(9042);
        let event_body = EventBody {
            type_event: EventChange::Topology,
            type_event_body: TypeEventBody::TopologyChange(
                TopologyChangeBody::new()
                    .set_type_of_change(type_of_change)
                    .set_address(address),
            ),
        };
        let vec = [
            &("TOPOLOGY_CHANGE".len() as u16).to_be_bytes()[..],
            b"TOPOLOGY_CHANGE",
            &("NEW_NODE".len() as u16).to_be_bytes(),
            b"NEW_NODE",
            &[0x04],
            &[127, 0, 0, 1],
            &(9042 as u32).to_be_bytes(),
        ];
        assert_eq!(
            event_body,
            EventBody::deserialize(&mut vec.concat().to_vec()).unwrap()
        );
    }
    #[test]
    fn test_deserialize_event_type() {
        let vec = vec![
            (EventChange::Topology, "TOPOLOGY_CHANGE"),
            (EventChange::Schema, "SCHEMA_CHANGE"),
            (EventChange::Status, "STATUS_CHANGE"),
        ];

        for (event, type_change) in vec {
            let bytes = [
                &(type_change.len() as u16).to_be_bytes()[..],
                type_change.as_bytes(),
            ];
            assert_eq!(
                event,
                EventChange::deserialize(&mut bytes.concat().to_vec()).unwrap()
            );
        }
    }
}
