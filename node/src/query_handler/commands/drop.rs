use std::path::Path;

use crate::query_handler::functions::builders::{
    build_schema_change_result_keyspace, build_schema_change_result_table, build_void_result,
};
use crate::query_handler::functions::extract::get_single_value;
use crate::query_handler::functions::keyspaces::{self, delete_keyspace};
use crate::query_handler::functions::syntax::{if_exists, ok_command, ok_ending};
use crate::query_handler::functions::tables::{self, define_keyspace, delete_table};
use crate::query_handler::global_enums::{command::CommandCQL, errors::ErrorCQL, Keyspace};
use native_protocol::Frame;

/// Elimina un espacio de trabajo
///
/// Se reproduce el comando DROP basado en el lenguaje CQL en donde se elimina un espacio de trabajo
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los comandos de la consulta
/// * `keyspace` - Keyspace seteado en la sesión
/// * `data_folder` - Identificador del nodo
///
/// # Retorna
///
/// Ok(Frame::Result::SchemaChange) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn drop(
    query: &mut Vec<String>,
    keyspace: &mut Option<Keyspace>,
    data_folder: &Path,
) -> Result<Frame, ErrorCQL> {
    match query.first() {
        Some(name) => match CommandCQL::new(name.as_str()) {
            CommandCQL::Keyspace => drop_keyspace(query, keyspace, data_folder),
            CommandCQL::Table => drop_table(query, keyspace, data_folder),
            _ => Err(ErrorCQL::InvalidSyntax(String::from(
                "No se especificó el tipo de espacio de trabajo a borrar",
            ))),
        },
        None => Err(ErrorCQL::InvalidSyntax(String::from(
            "No se especificó el tipo de espacio de trabajo a borrar",
        ))),
    }
}

fn drop_keyspace(
    query: &mut Vec<String>,
    keyspace_in_use: &mut Option<Keyspace>,
    data_folder: &Path,
) -> Result<Frame, ErrorCQL> {
    ok_command(query, CommandCQL::Keyspace)?;

    let handle_error = if_exists(query)?;

    let keyspace = get_single_value(query)?;

    ok_ending(query)?;

    if !keyspaces::exists(&keyspace, data_folder) {
        return if handle_error {
            build_void_result()
        } else {
            Err(ErrorCQL::InvalidKeyspace(format!(
                "El keyspace '{}' no existe",
                keyspace
            )))
        };
    }

    delete_keyspace(&keyspace, data_folder)?;
    if let Some(ks) = keyspace_in_use {
        if ks.name == keyspace {
            *keyspace_in_use = None;
        }
    }
    build_schema_change_result_keyspace(keyspace, "DROPPED")
}

fn drop_table(
    query: &mut Vec<String>,
    keyspace: &Option<Keyspace>,
    data_folder: &Path,
) -> Result<Frame, ErrorCQL> {
    ok_command(query, CommandCQL::Table)?;

    let handle_error = if_exists(query)?;

    let full = get_single_value(query)?;
    let (keyspace_to_use, table) = define_keyspace(&full, keyspace, &mut None, data_folder, true)?;

    ok_ending(query)?;

    if !tables::exists(&keyspace_to_use, &table, data_folder) {
        if handle_error {
            return build_void_result();
        }
        return Err(ErrorCQL::InvalidTable(format!(
            "La tabla '{}' no existe en el keyspace '{}'",
            table, keyspace_to_use
        )));
    }

    delete_table(&keyspace_to_use, &table, data_folder)?;
    build_schema_change_result_table(keyspace_to_use, table, "DROPPED")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query_handler::commands::create::create;
    use crate::query_handler::commands::process::clean_instruction;
    use std::path::PathBuf;

    #[test]
    fn test_drop_keyspace() {
        let txt = "create keyspace if not exists test_drop_keyspace with replication = {'class': 'SimpleStrategy', 'replication_factor': '1'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let mut keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let mut path = PathBuf::from("data/data_0000/test_drop_keyspace");
        assert!(path.exists() && path.is_dir());
        path.push("metadata");
        path.set_extension("csv");
        assert!(path.exists() && path.is_file());

        let mut query = vec!["keyspace".to_string(), "test_drop_keyspace".to_string()];
        let result = drop(&mut query, &mut keyspace, &data_folder);
        match result {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }
        assert!(!path.exists());
        path.pop();
        assert!(!path.exists());
    }

    #[test]
    fn test_drop_handle_invalid_keyspace() {
        let mut query = vec!["keyspace".to_string(), "nonexistant".to_string()];
        let mut keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");
        let result = drop(&mut query, &mut keyspace, &data_folder);
        match result {
            Ok(_) => assert!(false, "Se eliminó un keyspace inexistente"),
            Err(e) => assert_eq!(
                e.message(),
                "El keyspace 'nonexistant' no existe".to_string()
            ),
        }

        let mut query = vec![
            "keyspace".to_string(),
            "if".to_string(),
            "exists".to_string(),
            "nonexistant".to_string(),
        ];
        let result = drop(&mut query, &mut keyspace, &data_folder);
        match result {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }
    }

    #[test]
    fn test_drop_table() {
        let txt = "create keyspace if not exists test_drop_keyspace3 with replication = {'class': 'SimpleStrategy', 'replication_factor': '1'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let mut keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");
        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt =
            "create table if not exists test_drop_keyspace3.test_table (id int, primary key (id));"
                .to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let path = PathBuf::from("data/data_0000/test_drop_keyspace3/test_table");
        assert!(path.exists() && path.is_dir());

        let mut query = vec![
            "table".to_string(),
            "test_drop_keyspace3.test_table".to_string(),
        ];
        match drop(&mut query, &mut keyspace, &data_folder) {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        assert!(!path.exists(), "La tabla no fue eliminada");
        let txt = "drop keyspace test_drop_keyspace3;".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);

        drop(&mut query, &mut keyspace, &data_folder).unwrap();
    }

    #[test]
    fn test_drop_handle_invalid_table() {
        let txt = "create keyspace if not exists test_drop_keyspace4 with replication = {'class': 'SimpleStrategy', 'replication_factor': '1'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let mut keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");
        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let mut query = vec![
            "table".to_string(),
            "test_drop_keyspace4.nonexistant".to_string(),
        ];
        let result = drop(&mut query, &mut keyspace, &data_folder);
        match result {
            Ok(_) => assert!(false, "Se eliminó una tabla inexistente"),
            Err(e) => assert_eq!(
                e.message(),
                "La tabla 'nonexistant' no existe en el keyspace 'test_drop_keyspace4'".to_string()
            ),
        }

        let mut query = vec![
            "table".to_string(),
            "if".to_string(),
            "exists".to_string(),
            "test_drop_keyspace4.nonexistant".to_string(),
        ];
        let result = drop(&mut query, &mut keyspace, &data_folder);
        match result {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let txt = "drop keyspace test_drop_keyspace4;".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);

        drop(&mut query, &mut keyspace, &data_folder).unwrap();
    }
}
