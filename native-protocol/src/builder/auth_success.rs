use crate::frame::body::{AuthSuccessBody, Body};
use crate::frame::header::Header;
use crate::frame::Frame;

pub struct AuthSuccessBuilder {
    header: Header,
    body: AuthSuccessBody,
}

impl AuthSuccessBuilder {
    pub fn new(header: Header) -> Self {
        AuthSuccessBuilder {
            header,
            body: Body::auth_success(),
        }
    }

    pub fn set_token(mut self, token: Vec<u8>) -> Self {
        self.body.set_token(token);
        self
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::AuthSuccess(self.body))
    }
}
