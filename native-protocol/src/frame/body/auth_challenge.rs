use crate::errors::ErrorBody;
use crate::frame::body::Body;
use crate::frame::utils::{deserialization, serialization};

#[derive(Debug, PartialEq)]
pub struct AuthChallengeBody {
    token: Vec<u8>,
}

impl AuthChallengeBody {
    pub fn new(token: Vec<u8>) -> Self {
        AuthChallengeBody { token }
    }

    pub fn default() -> Self {
        AuthChallengeBody { token: Vec::new() }
    }

    pub fn deserialize(buffer: &mut Vec<u8>) -> Result<Body, ErrorBody> {
        Ok(Body::AuthChallenge(AuthChallengeBody::new(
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
