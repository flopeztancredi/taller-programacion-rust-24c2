use crate::frame::body::AuthChallengeBody;
use crate::frame::header::Header;

/// Adaptador para el cuerpo de autenticación.
///
/// Provee métodos para obtener información del cuerpo de autenticación.
#[derive(Debug)]
pub struct AuthChallengeAdapter {
    _header: Header,
    body: AuthChallengeBody,
}

impl AuthChallengeAdapter {
    /// Crea un nuevo adaptador para el cuerpo de autenticación.
    pub fn new(_header: Header, body: AuthChallengeBody) -> Self {
        AuthChallengeAdapter { _header, body }
    }

    /// Obtiene el token.
    pub fn get_token(&self) -> &Vec<u8> {
        self.body.get_token()
    }
}
