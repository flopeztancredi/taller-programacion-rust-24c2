use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::body::Body;
use crate::frame::header::Header;
use std::io::Read;

pub use crate::{adapter::FrameAdapter, builder::FrameBuilder, frame::Frame};

pub mod adapter;
pub mod builder;
pub mod errors;
mod frame;

/// Serialize a frame to a byte vector
///
/// # Arguments
///
/// * frame - the Frame to serialize
///
/// # Returns
///
/// A vector of bytes if successful, or an Error if not.
pub fn serialize(frame: &mut Frame) -> Result<Vec<u8>, ErrorBody> {
    Frame::serialize(frame)
}

/// Deserialize a frame from a byte vector
///
/// # Arguments
///
/// * frame - the vector of bytes to deserialize
///
/// # Returns
///
/// A Frame if successful, or an ErrorBody if not.
pub fn deserialize(stream: &mut dyn Read) -> Result<Frame, ErrorBody> {
    let mut header_buffer = vec![0u8; 9];
    stream.read_exact(&mut header_buffer).map_err(|_| {
        ErrorBody::new(
            ErrorCode::Protocol,
            "Not enough bytes to parse header, from stream",
        )
    })?;
    let header = Header::deserialize(&mut header_buffer)?;
    let mut body_buffer = vec![0u8; header.get_length()];
    stream
        .read_exact(&mut body_buffer)
        .map_err(|_| ErrorBody::new(ErrorCode::Protocol, "Invalid frame length"))?;
    let body = Body::deserialize(&mut body_buffer, header.get_opcode())?;
    Ok(Frame::new(header, body))
}

#[cfg(test)]
mod tests {
    use super::*;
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
            frame::header::version::MessageType::Request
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
