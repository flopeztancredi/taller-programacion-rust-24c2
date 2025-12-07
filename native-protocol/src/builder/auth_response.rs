use crate::frame::body::{AuthResponseBody, Body};
use crate::frame::header::Header;
use crate::frame::Frame;

pub struct AuthResponseBuilder {
    header: Header,
    body: AuthResponseBody,
}

impl AuthResponseBuilder {
    pub fn new(header: Header) -> Self {
        Self {
            header,
            body: Body::auth_response(),
        }
    }

    pub fn set_token(mut self, token: Vec<u8>) -> Self {
        self.body.set_token(token);
        self
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::AuthResponse(self.body))
    }
}
