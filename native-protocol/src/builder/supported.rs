use crate::frame::body::{Body, SupportedBody};
use crate::frame::header::Header;
use crate::frame::utils::types;
use crate::frame::Frame;
use std::collections::HashMap;
pub struct SupportedBuilder {
    header: Header,
    body: SupportedBody,
}

impl SupportedBuilder {
    pub fn new(header: Header) -> Self {
        let mut options = HashMap::new();
        options.insert("CQL_VERSION".to_string(), ["3.0.0".to_string()].to_vec());
        options.insert("TRANSPORT".to_string(), ["plain".to_string()].to_vec());
        options.insert("PROTOCOL_VERSION".to_string(), ["5".to_string()].to_vec());
        options.insert(
            "AUTH_PROVIDER".to_string(),
            ["AllowAllAuthenticator".to_string()].to_vec(),
        );
        options.insert("COMPRESSION".to_string(), [].to_vec());
        let mut body = Body::supported();
        body.set_options_supported(options);
        SupportedBuilder { header, body }
    }
    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::Supported(self.body))
    }

    pub fn set_options(mut self, options: types::StringMultiMap) -> Self {
        self.body.set_options_supported(options);
        self
    }
}
