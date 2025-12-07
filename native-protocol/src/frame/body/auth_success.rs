use crate::errors::ErrorBody;
use crate::frame::body::Body;
use crate::frame::utils::{deserialization, serialization};

#[derive(Debug, PartialEq)]
pub struct AuthSuccessBody {
    pub token: Vec<u8>,
}

impl AuthSuccessBody {
    pub fn new(token: Vec<u8>) -> Self {
        AuthSuccessBody { token }
    }

    pub fn default() -> Self {
        AuthSuccessBody { token: Vec::new() }
    }

    pub fn deserialize(buffer: &mut Vec<u8>) -> Result<Body, ErrorBody> {
        Ok(Body::AuthSuccess(AuthSuccessBody::new(
            deserialization::bytes(buffer)?.unwrap_or_default(),
        )))
    }

    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        Ok(serialization::bytes(&self.token.clone().into()))
    }

    pub fn set_token(&mut self, token: Vec<u8>) {
        self.token = token;
    }
}
