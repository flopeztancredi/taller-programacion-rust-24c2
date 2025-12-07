use crate::frame::body::{Body, OptionsBody};
use crate::frame::header::Header;
use crate::frame::Frame;

pub struct OptionsBuilder {
    header: Header,
    body: OptionsBody,
}

impl OptionsBuilder {
    pub fn new(header: Header) -> Self {
        OptionsBuilder {
            header,
            body: Body::options(),
        }
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::Options(self.body))
    }
}
