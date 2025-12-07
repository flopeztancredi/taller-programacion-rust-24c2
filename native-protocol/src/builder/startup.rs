use crate::errors::ErrorBody;
use crate::frame::body::Body;
use crate::frame::header::Header;
use crate::frame::{body, Frame};

pub struct StartupBuilder {
    header: Header,
    body: body::StartupBody,
}

impl StartupBuilder {
    pub fn new(header: Header) -> Self {
        StartupBuilder {
            header,
            body: Body::startup(),
        }
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::Startup(self.body))
    }

    pub fn set_compression(mut self, compression: &str) -> Result<Self, ErrorBody> {
        self.body.set_compression(compression.to_string())?;
        Ok(self)
    }
}
