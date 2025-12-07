/// Enumerador de errores de CQL
#[derive(Debug)]
pub enum ErrorCQL {
    InvalidTable(String),
    InvalidColumn(String),
    InvalidSyntax(String),
    GenericError(String),
    InvalidKeyspace(String),
    AlreadyExists(String, String, String),
    Unauthorized(String),
}

impl ErrorCQL {
    /// Muestra el error en salida estándar
    pub fn display(&self) {
        match self {
            ErrorCQL::InvalidTable(table) => println!("INVALID TABLE: {}", table),
            ErrorCQL::InvalidColumn(column) => println!("INVALID COLUMN: {}", column),
            ErrorCQL::InvalidSyntax(syntax) => println!("INVALID SYNTAX: {}", syntax),
            ErrorCQL::GenericError(error) => println!("ERROR: {}", error),
            ErrorCQL::InvalidKeyspace(keyspace) => println!("INVALID KEYSPACE: {}", keyspace),
            ErrorCQL::AlreadyExists(workspace, _, _) => println!("ALREADY EXISTS: {}", workspace),
            ErrorCQL::Unauthorized(info) => println!("UNAUTHORIZED: {}", info),
        }
    }

    /// Devuelve el mensaje del error
    pub fn message(&self) -> String {
        match self {
            ErrorCQL::InvalidTable(table) => table.to_string(),
            ErrorCQL::InvalidColumn(column) => column.to_string(),
            ErrorCQL::InvalidSyntax(syntax) => syntax.to_string(),
            ErrorCQL::GenericError(error) => error.to_string(),
            ErrorCQL::InvalidKeyspace(keyspace) => keyspace.to_string(),
            ErrorCQL::AlreadyExists(workspace, _, _) => workspace.to_string(),
            ErrorCQL::Unauthorized(info) => info.to_string(),
        }
    }
}
