use crate::query_handler::functions::builders::build_void_result;
use crate::query_handler::functions::extract::{
    get_input, get_insert_values, get_single_value, InputType,
};
use crate::query_handler::functions::files::get_table_path;
use crate::query_handler::functions::metadata::{get_insert_columns_info, get_metadata};
use crate::query_handler::functions::syntax::{do_if_not_exist, ok_command, ok_ending};
use crate::query_handler::functions::tables::define_keyspace;
use crate::query_handler::functions::upsertion::{upsert_ordered as insert_ordered, Upsert};
use crate::query_handler::global_enums::{
    columns::{ColType, ColumnData, Row},
    command::CommandCQL,
    errors::ErrorCQL,
    Keyspace, LITERAL, PAR,
};
use native_protocol::Frame;
use std::path::{Path, PathBuf};

/// Inserta registros en un archivo CSV
///
/// Se reproduce el comando INSERT basado en el lenguaje CQL, en donde se insertan registros en un archivo CSV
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
pub fn insert(
    query: &mut Vec<String>,
    keyspace: &Option<Keyspace>,
    data_folder: &Path,
    superuser: bool,
    timestamp: i64,
) -> Result<Frame, ErrorCQL> {
    ok_command(query, CommandCQL::Into)?;

    let full = get_single_value(query)?;
    let (keyspace_to_use, table) =
        define_keyspace(&full, keyspace, &mut None, data_folder, superuser)?;
    let mut path = get_table_path(&table, &keyspace_to_use, data_folder)?;
    let metadata = get_metadata(&mut path)?;
    let insert_columns = get_input(query, PAR, !LITERAL, InputType::ColumnNames)?;
    ok_command(query, CommandCQL::Values)?;

    let ic_info = get_insert_columns_info(&insert_columns, &metadata)?;

    let row = get_insert_values(query, &metadata, &ic_info, timestamp)?;
    let dont_update_if_exists = do_if_not_exist(query)?;

    ok_ending(query)?;
    define_partition(&metadata, &row, &mut path)?;
    insert_ordered(
        &path,
        &row,
        &metadata,
        &Upsert::Insert(dont_update_if_exists),
    )?;
    build_void_result()
}

fn define_partition(
    columns: &Vec<ColumnData>,
    row: &Row,
    path: &mut PathBuf,
) -> Result<(), ErrorCQL> {
    let mut partition_key = Vec::new();
    for col in columns {
        if col.col_type == ColType::PartitionKey {
            match row.get(col.index) {
                Some((_, cell)) => {
                    match cell.value {
                        None => return Err(ErrorCQL::InvalidColumn(format!("No se le especifica valor a la columna '{}', que es clave primaria de la tabla", col.name))),
                        Some(ref v) => partition_key.push(v.clone()),
                    }
                }
                _ => return Err(ErrorCQL::InvalidColumn(format!("No se le especifica valor a la columna '{}', que es clave primaria de la tabla", col.name))),
            }
        }
    }
    path.push(partition_key.join("_"));
    path.set_extension("csv");
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::query_handler::{
        commands::{create::create, drop, insert::insert, process::clean_instruction},
        functions::files::open_read_file,
        global_enums::{columns::Line, errors::ErrorCQL, SUPERUSER},
    };
    use std::io::{BufRead, BufReader};
    use std::path::PathBuf;

    #[test]
    fn test_insert_all() {
        let txt = "create keyspace if not exists test_insert_keyspace with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let data_folder = PathBuf::from("data/data_0000");
        let keyspace = None;

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_insert_keyspace.test_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt =
            "insert into test_insert_keyspace.test_table (id, name, age) values (1, 'Juan', 20);";
        let mut query = clean_instruction(txt);
        query.remove(0);
        match insert(&mut query, &keyspace, &data_folder, !SUPERUSER, 0) {
            Ok(_) => (),
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let path = PathBuf::from("data/data_0000/test_insert_keyspace/test_table/1.csv");
        let file = open_read_file(&path).unwrap();
        let reader = BufReader::new(file);
        let content = reader.lines().next().unwrap().unwrap();
        let expected = Line::from_values(
            vec![
                Some("1".to_string()),
                Some("Juan".to_string()),
                Some("20".to_string()),
            ],
            0,
            None,
        );
        let expected_line = serde_json::to_string(&expected).unwrap();
        assert_eq!(content, expected_line, "Error en la inserción de registros");

        let txt = "drop keyspace test_insert_keyspace;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        drop::drop(&mut query, &mut None, &data_folder).unwrap();
    }

    #[test]
    fn test_insert_disordered_not_all_values() {
        let txt = "create keyspace if not exists test_insert_keyspace2 with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let data_folder = PathBuf::from("data/data_0000");
        let keyspace = None;

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_insert_keyspace2.test_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "insert into test_insert_keyspace2.test_table (name, id) values ('Juan', 1);";
        let mut query = clean_instruction(txt);
        query.remove(0);

        match insert(&mut query, &keyspace, &data_folder, !SUPERUSER, 0) {
            Ok(_) => (),
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let path = PathBuf::from("data/data_0000/test_insert_keyspace2/test_table/1.csv");
        let file = open_read_file(&path).unwrap();
        let reader = BufReader::new(file);
        let content = reader.lines().next().unwrap().unwrap();
        let expected = Line::from_values(
            vec![Some("1".to_string()), Some("Juan".to_string()), None],
            0,
            None,
        );
        let expected_line = serde_json::to_string(&expected).unwrap();
        assert_eq!(content, expected_line, "Error en la inserción de registros");

        let txt = "drop keyspace test_insert_keyspace2;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        drop::drop(&mut query, &mut None, &data_folder).unwrap();
    }

    #[test]
    fn test_insert_invalid() {
        let txt = "create keyspace if not exists test_insert_keyspace3 with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let data_folder = PathBuf::from("data/data_0000");
        let keyspace = None;

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_insert_keyspace3.test_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "insert into test_insert_keyspace3.test_table (name, age) values ('Juan', 20);";
        let mut query = clean_instruction(txt);
        query.remove(0);

        match insert(&mut query, &keyspace, &data_folder, !SUPERUSER, 0) {
            Err(ErrorCQL::InvalidColumn(e)) => {
                assert_eq!(e, "No se le especifica valor a la columna 'id', que es clave primaria de la tabla");
            }
            Err(e) => {
                e.display();
                assert!(false);
            }
            _ => assert!(false),
        }

        let txt = "drop keyspace test_insert_keyspace3;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        drop::drop(&mut query, &mut None, &data_folder).unwrap();
    }

    #[test]
    fn test_insert_ordered() {
        let txt = "create keyspace if not exists test_insert_keyspace4 with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let data_folder = PathBuf::from("data/data_0000");
        let keyspace = None;

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_insert_keyspace4.test_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt =
            "insert into test_insert_keyspace4.test_table (id, name, age) values (1, 'Juan', 20);";
        let mut query = clean_instruction(txt);
        query.remove(0);

        insert(&mut query, &keyspace, &data_folder, !SUPERUSER, 0).unwrap();

        let txt =
            "insert into test_insert_keyspace4.test_table (id, name, age) values (1, 'Ariel', 30);";
        let mut query = clean_instruction(txt);
        query.remove(0);

        match insert(&mut query, &keyspace, &data_folder, !SUPERUSER, 1) {
            Ok(_) => (),
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let path = PathBuf::from("data/data_0000/test_insert_keyspace4/test_table/1.csv");
        let file = open_read_file(&path).unwrap();
        let reader = BufReader::new(file);
        let lines = reader.lines().collect::<Vec<_>>();
        let first_line = lines.first().unwrap().as_ref().unwrap();
        let expected_first = Line::from_values(
            vec![
                Some("1".to_string()),
                Some("Ariel".to_string()),
                Some("30".to_string()),
            ],
            1,
            None,
        );
        let expected_first_line = serde_json::to_string(&expected_first).unwrap();
        let second_line = lines.last().unwrap().as_ref().unwrap();
        let expected_second = Line::from_values(
            vec![
                Some("1".to_string()),
                Some("Juan".to_string()),
                Some("20".to_string()),
            ],
            0,
            None,
        );
        let expected_second_line = serde_json::to_string(&expected_second).unwrap();
        assert_eq!(
            *first_line, expected_first_line,
            "Error en la inserción de registros"
        );
        assert_eq!(
            *second_line, expected_second_line,
            "Error en la inserción de registros"
        );

        let txt = "drop keyspace test_insert_keyspace4;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        drop::drop(&mut query, &mut None, &data_folder).unwrap();
    }
}
