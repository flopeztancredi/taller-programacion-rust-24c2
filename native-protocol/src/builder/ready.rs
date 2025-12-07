use crate::frame::body::{Body, ReadyBody};
use crate::frame::header::Header;
use crate::frame::Frame;

pub struct ReadyBuilder {
    header: Header,
    body: ReadyBody,
}

impl ReadyBuilder {
    pub fn new(header: Header) -> Self {
        ReadyBuilder {
            header,
            body: Body::ready(),
        }
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::Ready(self.body))
    }
}
