use crate::frame::body::{AuthenticateBody, Body};
use crate::frame::header::Header;
use crate::frame::Frame;

pub struct AuthenticateBuilder {
    header: Header,
    body: AuthenticateBody,
}

impl AuthenticateBuilder {
    pub fn new(header: Header) -> Self {
        AuthenticateBuilder {
            header,
            body: Body::authenticate(),
        }
    }

    pub fn set_authenticator(mut self, authenticator: String) -> Self {
        self.body.set_authenticator(authenticator);
        self
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::Authenticate(self.body))
    }
}
