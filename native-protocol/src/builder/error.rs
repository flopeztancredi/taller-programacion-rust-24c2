use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::body::Body;
use crate::frame::header::Header;
use crate::frame::Frame;

pub struct ErrorBuilder {
    header: Header,
    body: ErrorBody,
}

impl ErrorBuilder {
    pub fn new(header: Header, code: ErrorCode, msg: &str) -> Self {
        ErrorBuilder {
            header,
            body: Body::error(code, msg),
        }
    }

    pub fn set_error_body(mut self, body: ErrorBody) -> Self {
        self.body = body;
        self
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::Error(self.body))
    }
}
