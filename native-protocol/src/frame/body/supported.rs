use crate::errors::ErrorBody;
use crate::frame::utils::{deserialization, serialization, types};
use crate::frame::Body;

#[derive(Debug, Default, PartialEq)]
pub struct SupportedBody {
    options_supported: types::StringMultiMap,
}

impl SupportedBody {
    pub fn new() -> Self {
        SupportedBody {
            options_supported: types::StringMultiMap::new(),
        }
    }

    pub fn deserialize(body: &mut Vec<u8>) -> Result<Body, ErrorBody> {
        let mut supported = SupportedBody::new();
        supported.options_supported = deserialization::string_multimap(body)?;
        Ok(Body::Supported(supported))
    }

    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        serialization::string_multimap(&self.options_supported)
    }

    pub fn set_options_supported(&mut self, options_supported: types::StringMultiMap) {
        self.options_supported = options_supported;
    }

    pub fn get_options_supported(&self) -> &types::StringMultiMap {
        &self.options_supported
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    #[test]
    fn test_serialize_supported_body() {
        let result = vec![
            0x00, 0x01, 0x00, 0x05, b'V', b'a', b'l', b'u', b'e', 0x00, 0x02, 0x00, 0x04, b'V',
            b'a', b'l', b'1', 0x00, 0x04, b'V', b'a', b'l', b'2',
        ];
        let supported_body = SupportedBody {
            options_supported: HashMap::from_iter(vec![(
                "Value".to_string(),
                vec!["Val1".to_string(), "Val2".to_string()],
            )]),
        };
        assert_eq!(result, supported_body.serialize().unwrap());
    }
    #[test]
    fn test_deserialize_supported_body() {
        let mut buffer = vec![
            0x00, 0x01, 0x00, 0x05, b'V', b'a', b'l', b'u', b'e', 0x00, 0x02, 0x00, 0x04, b'V',
            b'a', b'l', b'1', 0x00, 0x04, b'V', b'a', b'l', b'2',
        ];
        let body = SupportedBody::deserialize(&mut buffer).unwrap();
        let expected = Body::Supported(SupportedBody {
            options_supported: HashMap::from_iter(vec![(
                "Value".to_string(),
                vec!["Val1".to_string(), "Val2".to_string()],
            )]),
        });
        assert_eq!(body, expected);
    }

    #[test]
    fn test_deserialize_supported_body_empty() {
        let mut buffer = vec![0, 0, 0, 0];
        let body = SupportedBody::deserialize(&mut buffer).unwrap();
        let expected = Body::Supported(SupportedBody {
            options_supported: vec![].into_iter().collect(),
        });
        assert_eq!(body, expected);
    }
}
