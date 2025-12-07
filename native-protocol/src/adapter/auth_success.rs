use crate::frame::body::AuthSuccessBody;
use crate::frame::header::Header;

/// Adaptador para el cuerpo de autenticación.
///
/// Provee métodos para obtener información del cuerpo de autenticación.
#[derive(Debug)]
pub struct AuthSuccessAdapter {
    _header: Header,
    body: AuthSuccessBody,
}

impl AuthSuccessAdapter {
    /// Crea un nuevo adaptador para el cuerpo de autenticación.
    pub fn new(_header: Header, body: AuthSuccessBody) -> Self {
        AuthSuccessAdapter { _header, body }
    }

    /// Obtiene el token.
    pub fn get_token(&self) -> &Vec<u8> {
        &self.body.token
    }
}
