use crate::frame::body::{Body, ExecuteBody};
use crate::frame::header::Header;
use crate::frame::Frame;

pub struct ExecuteBuilder {
    header: Header,
    body: ExecuteBody,
}

impl ExecuteBuilder {
    pub fn new(header: Header) -> Self {
        ExecuteBuilder {
            header,
            body: Body::execute(),
        }
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::Execute(self.body))
    }
}
