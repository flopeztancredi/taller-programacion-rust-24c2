/// Enumerador de errores del nodo
#[derive(Debug)]
pub enum NodeError {
    GossipConnectionError,
    GossipProtocolError,
    ConnectionNotFound,
    DataPathError,
    ReadRepairError,
}

/// Enumerador de errores de autenticación
#[derive(Debug, PartialEq)]
pub enum Authentication {
    UserDoesNotExist,
    IncorrectPassword,
    InvalidUser,
    CannotLogin,
    Ok,
}

impl Authentication {
    /// Retorna el mensaje correspondiente al error de autenticación
    pub fn message(&self) -> &'static str {
        match self {
            Authentication::UserDoesNotExist => "El usuario no existe",
            Authentication::IncorrectPassword => "Contraseña incorrecta",
            Authentication::InvalidUser => "Usuario inválido",
            Authentication::CannotLogin => "El usuario no tiene permisos para iniciar sesión",
            Authentication::Ok => "Ok",
        }
    }
}
