use std::path::Path;

use native_protocol::Frame;

use crate::query_handler::functions::builders::build_void_result;
use crate::query_handler::functions::condition::{if_clause, where_clause};
use crate::query_handler::functions::deletion::delete_in_file;
use crate::query_handler::functions::extract::get_single_value;
use crate::query_handler::functions::files::get_table_path;
use crate::query_handler::functions::metadata::get_metadata;
use crate::query_handler::functions::syntax::{ok_command, ok_ending};
use crate::query_handler::functions::tables::define_keyspace;
use crate::query_handler::global_enums::{command::CommandCQL, errors::ErrorCQL, Keyspace};

/// Borra registros en un archivo CSV
///
/// Se reproduce el comando DELETE basado en el lenguaje CQL, en donde se borran registros en un archivo CSV, en base a una condición
/// En caso de no haber condición, se borrarán todos los registros del archivo
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los comandos de la consulta
/// * `keyspace` - Keyspace seteado en la sesión
/// * `data_folder` - Identificador del nodo
/// * `superuser` - Booleano de permisos
/// * `timestamp` - Timestamp de la consulta
///
/// # Retorna
///
/// Ok(Frame::Result::Void) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn delete(
    query: &mut Vec<String>,
    keyspace: &Option<Keyspace>,
    data_folder: &Path,
    superuser: bool,
    timestamp: i64,
) -> Result<Frame, ErrorCQL> {
    ok_command(query, CommandCQL::From)?;
    let full_table_name = get_single_value(query)?;
    let (keyspace_to_use, table) = define_keyspace(
        &full_table_name,
        keyspace,
        &mut None,
        data_folder,
        superuser,
    )?;
    let mut path = get_table_path(&table, &keyspace_to_use, data_folder)?;
    let mut metadata = get_metadata(&mut path)?;

    let (mut conditions, pks) = where_clause(query, &mut metadata, false)?;
    let (mut if_conditions, _) = if_clause(query, &mut metadata)?;
    conditions.append(&mut if_conditions);
    ok_ending(query)?;
    let partition_keys: Vec<String> = pks.into_iter().map(|(value, _)| value).collect();

    delete_in_file(&partition_keys, &mut path, conditions, timestamp)?;

    build_void_result()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query_handler::commands::create::create;
    use crate::query_handler::commands::drop;
    use crate::query_handler::commands::insert::insert;
    use crate::query_handler::commands::process::clean_instruction;
    use crate::query_handler::functions::files::open_read_file;
    use crate::query_handler::global_enums::columns::Line;
    use crate::query_handler::global_enums::SUPERUSER;
    use std::io::{BufRead, BufReader};
    use std::path::PathBuf;

    #[test]
    fn test_delete() {
        let txt = "create keyspace if not exists test_delete_keyspace0 with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let mut keyspace: Option<Keyspace> = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_delete_keyspace0.test_cdelete_all_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "insert into test_delete_keyspace0.test_cdelete_all_table (id, name, age) values (1, 'Juan', 20);";
        let mut query = clean_instruction(txt);
        query.remove(0);

        insert(&mut query, &keyspace, &data_folder, !SUPERUSER, 0).unwrap();

        let txt = "insert into test_delete_keyspace0.test_cdelete_all_table (id, name, age) values (1, 'Ana', 32);";
        let mut query = clean_instruction(txt);
        query.remove(0);

        insert(&mut query, &keyspace, &data_folder, !SUPERUSER, 0).unwrap();

        let txt = "delete from test_delete_keyspace0.test_cdelete_all_table where id = 1 and name = 'Ana';";
        let mut query = clean_instruction(txt);
        query.remove(0);

        match delete(&mut query, &keyspace, &data_folder, !SUPERUSER, 1) {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let path =
            PathBuf::from("data/data_0000/test_delete_keyspace0/test_cdelete_all_table/1.csv");
        let file = open_read_file(&path).unwrap();
        let reader = BufReader::new(&file);
        let first_line = reader.lines().next().unwrap().unwrap();
        let expected = Line::from_values(
            vec![
                Some("1".to_string()),
                Some("Ana".to_string()),
                Some("32".to_string()),
            ],
            0,
            Some(1),
        );
        let expected_line = serde_json::to_string(&expected).unwrap();
        assert_eq!(
            first_line, expected_line,
            "No se borró el registro correctamente"
        );

        let txt = "drop keyspace test_delete_keyspace0;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        drop::drop(&mut query, &mut keyspace, &data_folder).unwrap();
    }

    #[test]
    fn test_delete_all_partition() {
        let txt = "create keyspace if not exists test_delete_keyspace with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let mut keyspace: Option<Keyspace> = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_delete_keyspace.test_cdelete_all_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "insert into test_delete_keyspace.test_cdelete_all_table (id, name, age) values (1, 'Juan', 20);";
        let mut query = clean_instruction(txt);
        query.remove(0);

        insert(&mut query, &keyspace, &data_folder, !SUPERUSER, 0).unwrap();

        let txt = "insert into test_delete_keyspace.test_cdelete_all_table (id, name, age) values (1, 'Ana', 32);";
        let mut query = clean_instruction(txt);
        query.remove(0);

        insert(&mut query, &keyspace, &data_folder, !SUPERUSER, 0).unwrap();

        let txt = "delete from test_delete_keyspace.test_cdelete_all_table where id = 1;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        match delete(&mut query, &keyspace, &data_folder, !SUPERUSER, 1) {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let path =
            PathBuf::from("data/data_0000/test_delete_keyspace0/test_cdelete_all_table/1.csv");
        let file = open_read_file(&path).unwrap();
        let reader = BufReader::new(&file);
        let mut lines = reader.lines();
        let first_line = lines.next().unwrap().unwrap();
        let expected = Line::from_values(
            vec![
                Some("1".to_string()),
                Some("Ana".to_string()),
                Some("32".to_string()),
            ],
            0,
            Some(1),
        );
        let expected_line = serde_json::to_string(&expected).unwrap();
        assert_eq!(
            first_line, expected_line,
            "No se borró el registro correctamente"
        );
        let second_line = lines.next().unwrap().unwrap();
        let second_expected = Line::from_values(
            vec![
                Some("1".to_string()),
                Some("Juan".to_string()),
                Some("20".to_string()),
            ],
            0,
            Some(1),
        );
        let second_expected_line = serde_json::to_string(&second_expected).unwrap();
        assert_eq!(
            second_line, second_expected_line,
            "No se borra el registro correctamente"
        );

        let txt = "drop keyspace test_delete_keyspace;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        drop::drop(&mut query, &mut keyspace, &data_folder).unwrap();
    }
}
