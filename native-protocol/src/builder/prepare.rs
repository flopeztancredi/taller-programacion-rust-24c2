use crate::frame::body::{Body, PrepareBody};
use crate::frame::header::Header;
use crate::frame::Frame;

pub struct PrepareBuilder {
    header: Header,
    body: PrepareBody,
}

impl PrepareBuilder {
    pub fn new(header: Header) -> Self {
        PrepareBuilder {
            header,
            body: Body::prepare(),
        }
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::Prepare(self.body))
    }
}
