use crate::frame::body::AuthResponseBody;
use crate::frame::header::Header;

/// Adaptador para el cuerpo de autenticación.
///
/// Provee métodos para obtener información del cuerpo de autenticación.
#[derive(Debug)]
pub struct AuthResponseAdapter {
    _header: Header,
    body: AuthResponseBody,
}

impl AuthResponseAdapter {
    /// Crea un nuevo adaptador para el cuerpo de autenticación.
    pub fn new(_header: Header, body: AuthResponseBody) -> Self {
        AuthResponseAdapter { _header, body }
    }

    /// Obtiene el token.
    pub fn get_token(&self) -> &Vec<u8> {
        self.body.get_token()
    }
}
