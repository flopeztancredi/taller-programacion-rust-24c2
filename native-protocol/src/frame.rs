pub mod body;
pub mod header;
pub mod utils;

use crate::errors::ErrorBody;
use crate::frame::header::opcode::Opcode;
use body::Body;
use header::Header;

#[derive(PartialEq, Debug)]
pub struct Frame {
    pub header: Header,
    pub body: Body,
}

impl Frame {
    pub fn new(header: Header, body: Body) -> Self {
        Frame { header, body }
    }

    pub fn from_body(body: Body) -> Self {
        let header = match body {
            Body::Error(_) => Header::default(false, Opcode::Error),
            Body::Startup(_) => Header::default(true, Opcode::Startup),
            Body::Ready(_) => Header::default(false, Opcode::Ready),
            Body::Authenticate(_) => Header::default(false, Opcode::Authenticate),
            Body::Options(_) => Header::default(true, Opcode::Options),
            Body::Supported(_) => Header::default(false, Opcode::Supported),
            Body::Query(_) => Header::default(true, Opcode::Query),
            Body::Result(_) => Header::default(false, Opcode::Result),
            Body::Prepare(_) => Header::default(true, Opcode::Prepare),
            Body::Execute(_) => Header::default(true, Opcode::Execute),
            Body::Register(_) => Header::default(true, Opcode::Register),
            Body::Event(_) => Header::default(false, Opcode::Event),
            // Body::Batch(_) => Header::default(true, Opcode::Batch),
            Body::AuthChallenge(_) => Header::default(false, Opcode::AuthChallenge),
            Body::AuthResponse(_) => Header::default(true, Opcode::AuthResponse),
            Body::AuthSuccess(_) => Header::default(false, Opcode::AuthSuccess),
        };
        let len = body.serialize(&header.opcode).unwrap().len() as u32;
        Frame::new(header.set_length(len), body)
    }

    pub fn serialize(&mut self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        let mut serialized_data = self.body.serialize(&self.header.opcode)?;
        self.header.length = serialized_data.len() as u32;
        s.append(&mut self.header.serialize()?);
        s.append(&mut serialized_data);
        Ok(s)
    }

    pub fn opcode(&self) -> &Opcode {
        &self.header.opcode
    }

    pub fn body(&self) -> &Body {
        &self.body
    }

    pub fn destroy(self) -> (Header, Body) {
        (self.header, self.body)
    }
}

#[cfg(test)]
mod tests {
    use header::version::Version;

    use super::*;
    use crate::builder::FrameBuilder;
    use crate::deserialize;
    use crate::errors::ErrorCode;
    use crate::frame::body::query::flags::QueryFlags;
    use crate::frame::header::opcode::Opcode;
    use crate::frame::utils::types::ConsistencyLvl;
    use std::io::Cursor;

    #[test]
    fn test_deserialize() {
        let buffer: Vec<u8> = Vec::from([
            0x05, // version (5, request)
            0x03, // flags
            0x00, 0x01, // stream ID
            0x07, // opcode (QUERY)
            0x00, 0x00, 0x00, 0x36, // body length (54 bytes)
            // Body
            0x00, 0x00, 0x00, 0x17, // query string length (23 bytes)
            0x53, 0x45, 0x4C, 0x45, 0x43, 0x54, 0x20, 0x2A, 0x20, 0x46, 0x52, 0x4F, 0x4D, 0x20,
            0x6D, 0x79, 0x5F, 0x74, 0x61, 0x62, 0x6C, 0x65,
            0x3B, // query (SELECT * FROM my_table;)
            0x00, 0x03, // consistency level (THREE)
            0x00, 0x00, 0x00,
            0x37, // flags: 0011 0111 (values, skip_metadata, page_size, paging_state, serial_consistency, timestamp, names)
            0x00, 0x01, // number of values (1)
            0x00, 0x00, 0x00, 0x01, // values length (1)
            0x04, // values (4)
            0x00, 0x00, 0x00, 0x10, // page size (16 rows)
            0x00, 0x09, // serial consistency (LOCAL_SERIAL)
            0x00, 0x00, 0x01, 0x63, 0x5f, 0x5b, 0x8a,
            0x00, // default timestamp (1526313224704 ms)
        ]);

        let mut cursor = Cursor::new(buffer);
        let result = deserialize(&mut cursor).unwrap();

        // header
        assert_eq!(result.header.version.protocol, 5);
        assert_eq!(
            result.header.version.message_type,
            header::version::MessageType::Request
        );
        assert!(result.header.flags.compression);
        assert!(result.header.flags.tracing);
        assert!(!result.header.flags.custom_payload);
        assert!(!result.header.flags.warning);
        assert!(!result.header.flags.beta);
        assert_eq!(result.header.stream, 1);
        assert_eq!(result.header.opcode, Opcode::Query);
        assert_eq!(result.header.length, 54);

        // body
        match &result.body {
            Body::Query(body) => {
                assert_eq!(body.query, "SELECT * FROM my_table;");
                assert_eq!(body.query_params.consistency, ConsistencyLvl::Three,);
                assert_eq!(body.query_params.flags, QueryFlags::from(0x37));
                assert_eq!(body.query_params.result_page_size.unwrap(), 0x10);
                assert_eq!(
                    body.query_params.serial_consistency,
                    ConsistencyLvl::LocalSerial
                );
                assert_eq!(body.query_params.timestamp.unwrap(), 1526313224704);
            }
            _ => panic!("Expected Query body"),
        }
    }
}
