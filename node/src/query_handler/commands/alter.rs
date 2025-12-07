use std::path::Path;

use crate::query_handler::functions::builders::{
    build_schema_change_result_keyspace, build_schema_change_result_table, build_void_result,
};
use crate::query_handler::functions::extract::get_single_value;
use crate::query_handler::functions::keyspaces::{self, check_map, modify_keyspace};
use crate::query_handler::functions::map_options::get_map;
use crate::query_handler::functions::syntax::{if_exists, ok_command, ok_ending, ok_start_options};
use crate::query_handler::functions::tables::{self, define_action, define_keyspace, modify_table};
use crate::query_handler::global_enums::{
    command::CommandCQL, errors::ErrorCQL, Keyspace, SUPERUSER,
};
use native_protocol::Frame;

/// Altera un espacio de trabajo
///
/// Se reproduce el comando CREATE basado en el lenguaje CQL en donde se altera un espacio de trabajo
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los comandos de la consulta
/// * `keyspace` - Keyspace seteado en la sesión
/// * `data_folder` - Identificador del nodo
///
/// # Retorna
///
/// Ok(Frame::Result::SchemaChange) Si la función se ejecuta correctamente, con el frame correspondiente a la respuesta.
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn alter(
    query: &mut Vec<String>,
    keyspace: &mut Option<Keyspace>,
    data_folder: &Path,
) -> Result<Frame, ErrorCQL> {
    match query.first() {
        Some(name) => match CommandCQL::new(name.as_str()) {
            CommandCQL::Keyspace => alter_keyspace(query, keyspace, data_folder),
            CommandCQL::Table => alter_table(query, keyspace, data_folder),
            _ => Err(ErrorCQL::InvalidSyntax(String::from(
                "No se especificó el tipo de espacio de trabajo a crear",
            ))),
        },
        None => Err(ErrorCQL::InvalidSyntax(String::from(
            "No se especificó el tipo de espacio de trabajo a crear",
        ))),
    }
}

fn alter_keyspace(
    query: &mut Vec<String>,
    keyspace: &mut Option<Keyspace>,
    data_folder: &Path,
) -> Result<Frame, ErrorCQL> {
    ok_command(query, CommandCQL::Keyspace)?;
    let handle_error = if_exists(query)?;

    let altered_keyspace = get_single_value(query)?;

    ok_command(query, CommandCQL::With)?;

    ok_start_options(query)?;
    let map = get_map(query)?;
    let class = check_map(map)?;

    ok_ending(query)?;

    if !keyspaces::exists(&altered_keyspace, data_folder) {
        return if handle_error {
            build_void_result()
        } else {
            Err(ErrorCQL::InvalidKeyspace(format!(
                "El keyspace '{}' no existe",
                altered_keyspace
            )))
        };
    }

    modify_keyspace(class, &altered_keyspace, keyspace, data_folder)?;
    build_schema_change_result_keyspace(altered_keyspace, "UPDATED")
}

fn alter_table(
    query: &mut Vec<String>,
    keyspace: &Option<Keyspace>,
    data_folder: &Path,
) -> Result<Frame, ErrorCQL> {
    ok_command(query, CommandCQL::Table)?;
    let handle_error = if_exists(query)?;

    let full = get_single_value(query)?;
    let (keyspace_to_use, table) =
        define_keyspace(&full, keyspace, &mut None, data_folder, SUPERUSER)?;

    let action = define_action(query)?;
    let column_name = get_single_value(query)?;

    if !tables::exists(&keyspace_to_use, &table, data_folder) {
        return if handle_error {
            build_void_result()
        } else {
            Err(ErrorCQL::InvalidTable(format!(
                "La tabla '{}' no existe",
                &table
            )))
        };
    }

    modify_table(
        query,
        &keyspace_to_use,
        &table,
        &column_name,
        action,
        data_folder,
    )?;
    build_schema_change_result_table(keyspace_to_use, table, "UPDATED")
}

#[cfg(test)]
mod test {

    use super::*;
    use crate::query_handler::commands::create::create;
    use crate::query_handler::commands::drop;
    use crate::query_handler::commands::process::clean_instruction;
    use crate::query_handler::functions::files::open_read_file;
    use std::io::{BufRead, BufReader};
    use std::path::PathBuf;

    #[test]
    fn test_alter_keyspace() {
        let txt = "drop keyspace if exists test_alter_keyspace;".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let data_folder = PathBuf::from("data/data_0000");
        let mut keyspace = None;

        drop::drop(&mut query, &mut keyspace, &data_folder).unwrap();

        let txt = "create keyspace test_alter_keyspace with replication = {'class': 'SimpleStrategy', 'replication_factor': '1'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let mut path = PathBuf::from("./data/data_0000/test_alter_keyspace");
        assert!(path.exists() && path.is_dir());
        path.push("metadata");
        path.set_extension("csv");
        assert!(path.exists() && path.is_file());

        let txt = "alter keyspace test_alter_keyspace with replication = {'class': 'SimpleStrategy', 'replication_factor': '2'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        match alter(&mut query, &mut keyspace, &data_folder) {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let file = open_read_file(&path).unwrap();
        let reader = BufReader::new(file);
        let content = reader.lines().next().unwrap().unwrap();
        assert_eq!(content, "SimpleStrategy,2");

        std::fs::remove_file(&path).unwrap();
        path.pop();
        std::fs::remove_dir_all(&path).unwrap();
    }

    #[test]
    fn test_alter_invalid_keyspace() {
        let txt = "alter keyspace test_alter_keyspace2 with replication = {'class': 'SimpleStrategy', 'replication_factor': '2'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let data_folder = PathBuf::from("data/data_0000");
        let mut keyspace = None;

        match alter(&mut query, &mut keyspace, &data_folder) {
            Err(ErrorCQL::InvalidKeyspace(keyspace)) => {
                assert_eq!(keyspace, "El keyspace 'test_alter_keyspace2' no existe");
            }
            _ => {
                assert!(false);
            }
        }

        let txt = "alter keyspace if exists test_alter_keyspace2 with replication = {'class': 'SimpleStrategy', 'replication_factor': '2'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        match alter(&mut query, &mut keyspace, &data_folder) {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }
    }

    #[test]
    fn test_alter_table() {
        let txt = "drop keyspace if exists test_alter_keyspace3;".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let data_folder = PathBuf::from("data/data_0000");
        let mut keyspace = None;

        drop::drop(&mut query, &mut keyspace, &data_folder).unwrap();

        let txt = "create keyspace test_alter_keyspace3 with replication = {'class': 'SimpleStrategy', 'replication_factor': '1'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt =
            "create table test_alter_keyspace3.test_table (id int, name text, primary key (id));"
                .to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let mut path = PathBuf::from("./data/data_0000/test_alter_keyspace3/test_table");
        assert!(path.exists() && path.is_dir());
        path.push("metadata");
        path.set_extension("csv");
        assert!(path.exists() && path.is_file());

        let txt = "alter table test_alter_keyspace3.test_table add age int;".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        match alter(&mut query, &mut keyspace, &data_folder) {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let file = open_read_file(&path).unwrap();
        let reader = BufReader::new(&file);
        let lines = reader.lines();
        let expected_content = vec!["id", "", "id,int", "name,text", "age,int"];
        for (i, line) in lines.enumerate() {
            let l = line.unwrap();
            assert_eq!(l, expected_content[i]);
        }
        drop(file);

        let txt = "drop keyspace test_alter_keyspace3;".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        drop::drop(&mut query, &mut keyspace, &data_folder).unwrap();
    }

    #[test]
    fn test_alter_invalid_table() {
        let txt = "alter table test_alter_keyspace4.test_table add age int;".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let data_folder = PathBuf::from("data/data_0000");
        let mut keyspace = None;

        let _ = match alter(&mut query, &mut keyspace, &data_folder) {
            Err(ErrorCQL::InvalidTable(table)) => {
                assert_eq!(table, "La tabla 'test_table' no existe");
                Ok(())
            }
            Err(e) => {
                e.display();
                assert!(false);
                Err(())
            }
            _ => {
                assert!(false);
                Err(())
            }
        };

        let txt = "alter table if exists test_alter_keyspace4.test_table add age int;".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        match alter(&mut query, &mut keyspace, &data_folder) {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }
    }
}
