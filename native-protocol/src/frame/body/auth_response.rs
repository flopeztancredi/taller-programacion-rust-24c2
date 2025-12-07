use crate::errors::ErrorBody;
use crate::frame::body::Body;
use crate::frame::utils::{deserialization, serialization};

#[derive(Debug, PartialEq)]
pub struct AuthResponseBody {
    token: Vec<u8>,
}

impl AuthResponseBody {
    pub fn new(token: Vec<u8>) -> Self {
        AuthResponseBody { token }
    }

    pub fn default() -> Self {
        AuthResponseBody { token: Vec::new() }
    }

    pub fn deserialize(buffer: &mut Vec<u8>) -> Result<Body, ErrorBody> {
        Ok(Body::AuthResponse(AuthResponseBody::new(
            deserialization::bytes(buffer)?.unwrap_or_default(),
        )))
    }

    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        Ok(serialization::bytes(&self.token.clone().into()))
    }

    pub fn set_token(&mut self, token: Vec<u8>) {
        self.token = token;
    }

    pub fn get_token(&self) -> &Vec<u8> {
        &self.token
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialization_auth_response() {
        let mut buffer = vec![0x00, 0x00, 0x00, 0x04, 0x00, 0x01, 0x02, 0x03];
        let body = AuthResponseBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::AuthResponse(auth_response) => {
                assert_eq!(auth_response.token, vec![0x00, 0x01, 0x02, 0x03]);
            }
            _ => panic!("Expected AuthResponse"),
        }
    }
}
