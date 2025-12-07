use crate::frame::body::startup::StartupBody;
use crate::frame::body::Body;
use crate::frame::header::Header;
use crate::Frame;

/// Adaptador para el cuerpo de inicio.
///
/// Provee métodos para obtener información del cuerpo de inicio.
#[derive(Debug)]
pub struct StartupAdapter {
    header: Header,
    body: StartupBody,
}

impl StartupAdapter {
    pub fn new(header: Header, body: StartupBody) -> Self {
        StartupAdapter { header, body }
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::Startup(self.body))
    }

    pub fn get_cql_version(&self) -> &str {
        self.body.get_cql_version()
    }

    pub fn get_compression(&self) -> Option<&String> {
        self.body.get_compression()
    }

    pub fn get_stream(&self) -> u16 {
        self.header.get_stream()
    }
}
