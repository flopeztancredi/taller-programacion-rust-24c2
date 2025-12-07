use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::header::Header;

/// Adaptador para el cuerpo de error.
///
/// Provee métodos para obtener información del cuerpo de error.
#[derive(Debug)]
pub struct ErrorAdapter {
    _header: Header,
    body: ErrorBody,
}

impl ErrorAdapter {
    pub fn new(header: Header, body: ErrorBody) -> Self {
        ErrorAdapter {
            _header: header,
            body,
        }
    }

    pub fn error_code(&self) -> &ErrorCode {
        &self.body.error_code
    }

    pub fn error_message(&self) -> &str {
        &self.body.error_message
    }
}
