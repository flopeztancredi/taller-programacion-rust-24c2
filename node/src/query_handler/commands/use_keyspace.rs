use std::path::Path;

use crate::query_handler::functions::builders::build_set_keyspace_result;
use crate::query_handler::functions::extract::get_single_value;
use crate::query_handler::functions::keyspaces::{self, get_replication_factor};
use crate::query_handler::functions::syntax::ok_ending;
use crate::query_handler::global_enums::{errors::ErrorCQL, Keyspace};
use native_protocol::Frame;

/// Seteo de keyspace
///
/// Se reproduce el comando USE basado en el leguaje CQL, en donde se setea un keyspace
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los comandos de la consulta
/// * `keyspace` - Keyspace seteado en la sesión
/// * `data_folder` - Identificador del nodo
/// * `superuser` - Booleano de permisos
///
/// # Retorna
///
/// Ok(Frame::Result::SetKeyspace) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn use_keyspace(
    query: &mut Vec<String>,
    keyspace: &mut Option<Keyspace>,
    data_folder: &Path,
    superuser: bool,
) -> Result<Frame, ErrorCQL> {
    let keyspace_name = get_single_value(query)?;

    if keyspace_name == "system_auth" && !superuser {
        return Err(ErrorCQL::Unauthorized(format!(
            "El usuario no tiene permisos para acceder al keyspace '{}'",
            keyspace_name
        )));
    }

    if !keyspaces::exists(&keyspace_name, data_folder) {
        return Err(ErrorCQL::InvalidKeyspace(format!(
            "El keyspace '{}' no existe",
            keyspace_name
        )));
    }
    ok_ending(query)?;
    let rf = get_replication_factor(&keyspace_name, data_folder)?;
    *keyspace = Some(Keyspace {
        name: keyspace_name.to_string(),
        rf,
    });
    build_set_keyspace_result(keyspace_name.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query_handler::commands::create::create;
    use crate::query_handler::commands::process::clean_instruction;
    use crate::query_handler::global_enums::SUPERUSER;
    use std::path::PathBuf;

    #[test]
    fn test_use_keyspace() {
        let txt = "create keyspace test_use_keyspace with replication = {'class': 'SimpleStrategy', 'replication_factor': '1'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let mut keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let mut query = vec!["test_use_keyspace".to_string()];
        let result = use_keyspace(&mut query, &mut keyspace, &data_folder, !SUPERUSER);
        assert!(result.is_ok());
        match keyspace {
            Some(keyspace) => {
                assert_eq!(keyspace.name, "test_use_keyspace".to_string());
                assert_eq!(keyspace.rf, 1);
            }
            None => assert!(false, "El keyspace no fue seteado"),
        }

        let mut path = PathBuf::from("data/data_0000/test_use_keyspace/metadata.csv");
        std::fs::remove_file(&path).unwrap();
        path.pop();
        std::fs::remove_dir_all(&path).unwrap();
    }

    #[test]
    fn test_use_keyspace_invalid() {
        let mut query = vec!["nonexistant".to_string()];
        let mut keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");
        let result = use_keyspace(&mut query, &mut keyspace, &data_folder, !SUPERUSER);
        match result {
            Err(e) => {
                assert_eq!(
                    e.message(),
                    "El keyspace 'nonexistant' no existe".to_string()
                );
            }
            _ => assert!(false, "El resultado debería ser un error"),
        }
        assert!(keyspace.is_none())
    }
}
