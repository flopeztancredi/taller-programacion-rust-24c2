use crate::frame::body::ReadyBody;
use crate::frame::header::Header;

/// Adaptador para el cuerpo de ready.
///
/// Provee métodos para obtener información del cuerpo de ready.
#[derive(Debug)]
pub struct ReadyAdapter {
    _header: Header,
    _body: ReadyBody,
}

impl ReadyAdapter {
    pub fn new(header: Header, body: ReadyBody) -> Self {
        ReadyAdapter {
            _header: header,
            _body: body,
        }
    }
}
