use crate::frame::body::AuthenticateBody;
use crate::frame::header::Header;

/// Adaptador para el cuerpo de autenticación.
///
/// Provee métodos para obtener información del cuerpo de autenticación.
#[derive(Debug)]
pub struct AuthenticateAdapter {
    _header: Header,
    body: AuthenticateBody,
}

impl AuthenticateAdapter {
    /// Crea un nuevo adaptador para el cuerpo de autenticación.
    pub fn new(_header: Header, body: AuthenticateBody) -> Self {
        AuthenticateAdapter { _header, body }
    }

    /// Obtiene el autenticador.
    pub fn authenticator(&self) -> &str {
        &self.body.authenticator
    }
}
