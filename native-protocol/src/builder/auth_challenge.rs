use crate::frame::body::{AuthChallengeBody, Body};
use crate::frame::header::Header;
use crate::frame::Frame;

pub struct AuthChallengeBuilder {
    header: Header,
    body: AuthChallengeBody,
}

impl AuthChallengeBuilder {
    pub fn new(header: Header) -> Self {
        AuthChallengeBuilder {
            header,
            body: Body::auth_challenge(),
        }
    }

    pub fn set_token(mut self, token: Vec<u8>) -> Self {
        self.body.set_token(token);
        self
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::AuthChallenge(self.body))
    }
}
