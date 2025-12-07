use crate::errors::ErrorBody;
use crate::frame::body::Body;
use crate::frame::utils::{deserialization, serialization};

#[derive(Debug, PartialEq)]
pub struct AuthenticateBody {
    pub authenticator: String,
}

impl AuthenticateBody {
    pub fn default() -> Self {
        let authenticator = // this should read from the configuration file
            String::from("org.apache.cassandra.auth.PasswordAuthenticator");
        AuthenticateBody { authenticator }
    }

    pub fn deserialize(buffer: &mut Vec<u8>) -> Result<Body, ErrorBody> {
        Ok(Body::Authenticate(AuthenticateBody {
            authenticator: deserialization::string(buffer)?,
        }))
    }

    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        Ok(serialization::string(
            &self.authenticator,
            serialization::short,
        ))
    }

    pub fn set_authenticator(&mut self, authenticator: String) {
        self.authenticator = authenticator;
    }
}
