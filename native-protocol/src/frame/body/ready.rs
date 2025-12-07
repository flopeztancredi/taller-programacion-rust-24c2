use crate::{
    errors::{ErrorBody, ErrorCode},
    frame::body::Body,
};

#[derive(Debug, Default, PartialEq)]
pub struct ReadyBody;

impl ReadyBody {
    pub fn new() -> Self {
        ReadyBody
    }

    pub fn deserialize(buffer: &[u8]) -> Result<Body, ErrorBody> {
        if !buffer.is_empty() {
            return Err(ErrorBody::new(ErrorCode::Protocol, "Body should be empty"));
        }
        Ok(Body::Ready(ReadyBody))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialization_ready_body() {
        let buffer = vec![];
        let body = ReadyBody::deserialize(&buffer).unwrap();
        if let Body::Ready(_) = body {
        } else {
            panic!("Expected ReadyBody");
        }
    }

    #[test]
    fn test_deserialization_ready_body_not_empty() {
        let buffer = vec![0x00];
        let body = ReadyBody::deserialize(&buffer);
        let Err(err_body) = body else {
            panic!("Expected ErrorBody");
        };

        assert_eq!(err_body.error_code(), &ErrorCode::Protocol);
        assert_eq!(err_body.error_message(), "Body should be empty");
    }
}
