use crate::{
    errors::{ErrorBody, ErrorCode},
    frame::body::Body,
};

#[derive(Debug, Default, PartialEq)]
pub struct OptionsBody;

impl OptionsBody {
    pub fn deserialize(buffer: &[u8]) -> Result<Body, ErrorBody> {
        if !buffer.is_empty() {
            return Err(ErrorBody::new(ErrorCode::Protocol, "Body should be empty"));
        }

        Ok(Body::Options(OptionsBody))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialization_options_body() {
        let buffer = vec![];
        let body = OptionsBody::deserialize(&buffer).unwrap();
        if let Body::Options(_) = body {
        } else {
            panic!("Expected OptionsBody");
        }
    }

    #[test]
    fn test_deserialization_options_body_not_empty() {
        let buffer = vec![0x00];
        let body = OptionsBody::deserialize(&buffer);
        let Err(err_body) = body else {
            panic!("Expected ErrorBody");
        };

        assert_eq!(err_body.error_code(), &ErrorCode::Protocol);
        assert_eq!(err_body.error_message(), "Body should be empty");
    }
}
