use native_protocol::Frame;

use crate::query_handler::{
    functions::{builders::build_void_result, syntax::ok_ending},
    global_enums::{consistency::Consistency, errors::ErrorCQL},
};

/// Seteo de consistencia
///
/// Esta función se encarga de setear la consistencia de la consulta subsiguiente
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los comandos de la consulta
/// * `consistency` - Consistencia definida hasta el momento
///
/// # Retorna
///
/// Ok(Frame(Result::Void)) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn consistency(
    query: &mut Vec<String>,
    consistency: &mut Consistency,
) -> Result<Frame, ErrorCQL> {
    let cl_name = query
        .first()
        .ok_or(ErrorCQL::InvalidSyntax(String::from(
            "No se especifica la consistencia",
        )))?
        .as_str();
    let c = Consistency::new(cl_name);
    if c == Consistency::Invalid {
        return Err(ErrorCQL::InvalidSyntax(format!(
            "Consistencia '{cl_name}' no válida"
        )));
    }
    query.remove(0);
    ok_ending(query)?;
    *consistency = c;
    build_void_result()
}

#[cfg(test)]
mod tests {
    use super::consistency as set_consistency;
    use crate::query_handler::{
        commands::process::clean_instruction, global_enums::consistency::Consistency,
    };

    #[test]
    fn test_consistency() {
        let mut query = clean_instruction("quorum;");
        let mut consistency = Consistency::One;
        let result = set_consistency(&mut query, &mut consistency);
        assert!(result.is_ok());
        assert_eq!(consistency, Consistency::Quorum);
    }

    #[test]
    fn test_consistency_invalid_syntax() {
        let mut query = clean_instruction("TWO please :)");
        let mut consistency = Consistency::One;
        let result = set_consistency(&mut query, &mut consistency);
        assert!(result.is_err());
        assert_eq!(consistency, Consistency::One);
    }

    #[test]
    fn test_consistency_invalid_consistency() {
        let mut query = clean_instruction("MILLION;");
        let mut consistency = Consistency::One;
        let result = set_consistency(&mut query, &mut consistency);
        assert!(result.is_err());
        assert_eq!(consistency, Consistency::One);
    }
}
