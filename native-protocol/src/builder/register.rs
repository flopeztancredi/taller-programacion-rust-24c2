use crate::frame::body::{Body, RegisterBody};
use crate::frame::header::Header;
use crate::frame::Frame;

pub struct RegisterBuilder {
    header: Header,
    body: RegisterBody,
}

impl RegisterBuilder {
    pub fn new(header: Header) -> Self {
        RegisterBuilder {
            header,
            body: Body::register(),
        }
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::Register(self.body))
    }
}
