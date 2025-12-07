use std::path::Path;

use crate::query_handler::{
    functions::{
        builders::build_void_result,
        condition::{if_clause, where_clause},
        extract::{get_single_value, get_updates},
        files::get_table_path,
        metadata::get_metadata,
        syntax::{ok_command, ok_ending},
        tables::define_keyspace,
        upsertion::{update_in_file, Upsert},
    },
    global_enums::{
        columns::{Cell, ColType, ColumnData, Row},
        command::CommandCQL,
        errors::ErrorCQL,
        Keyspace,
    },
};
use native_protocol::Frame;

/// Actualiza registros en un archivo CSV
///
/// Se reproduce el comando UPDATE basado en el lenguaje CQL, en donde se actualiza un registro en un archivo CSV, en base a una condición
/// En caso de no haber condición, se actualizarán todos los registros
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
pub fn update(
    query: &mut Vec<String>,
    keyspace: &Option<Keyspace>,
    data_folder: &Path,
    superuser: bool,
    timestamp: i64,
) -> Result<Frame, ErrorCQL> {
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
    ok_command(query, CommandCQL::Set)?;

    let updates = get_updates(query, &mut metadata)?;
    let (mut conditions, primary_keys) = where_clause(query, &mut metadata, true)?;
    let (mut if_conditions, do_if_exists) = if_clause(query, &mut metadata)?;
    conditions.append(&mut if_conditions);
    ok_ending(query)?;
    let new_values = define_new_values_by_pk(&updates, &metadata, &primary_keys, timestamp)?;
    update_in_file(
        &new_values,
        &metadata,
        &mut path,
        Upsert::Update(conditions, do_if_exists),
    )?;
    build_void_result()
}

fn define_new_values_by_pk(
    updates: &Vec<(ColumnData, String)>,
    metadata: &[ColumnData],
    primary_keys: &[(String, ColumnData)],
    timestamp: i64,
) -> Result<(Vec<String>, Row), ErrorCQL> {
    let pk_indexes = primary_keys
        .iter()
        .map(|(_, col)| col.index)
        .collect::<Vec<usize>>();
    let partition_key_len = primary_keys
        .iter()
        .filter(|(_, col)| col.col_type == ColType::PartitionKey)
        .count();
    let mut new_values: Row = Vec::new();
    for item in metadata {
        new_values.push((item.clone(), Cell::new_empty(timestamp)));
    }
    for (col_data, new_val) in updates {
        new_values[col_data.index] = (col_data.clone(), Cell::new(new_val.clone(), timestamp));
    }
    for (index, pk_index) in pk_indexes.iter().enumerate() {
        new_values[*pk_index] = (
            metadata[*pk_index].clone(),
            Cell::new(primary_keys[index].0.clone(), -timestamp),
        );
    }
    let pk = primary_keys[0..partition_key_len]
        .iter()
        .map(|(pk, _)| pk.to_string())
        .collect();
    Ok((pk, new_values))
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
    fn test_update() {
        let txt = "create keyspace if not exists test_update_keyspace with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let mut keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_update_keyspace.test_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt =
            "insert into test_update_keyspace.test_table (id, name, age) values (1, 'Juan', 20);";
        let mut query = clean_instruction(txt);
        query.remove(0);

        insert(&mut query, &keyspace, &data_folder, !SUPERUSER, 0).unwrap();

        let txt = "update test_update_keyspace.test_table set age = 21 where id = 1;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        match update(&mut query, &keyspace, &data_folder, !SUPERUSER, 1) {
            Ok(_) => {
                assert!(true);
            }
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let path = PathBuf::from("data/data_0000/test_update_keyspace/test_table/1.csv");
        let file = open_read_file(&path).unwrap();
        let reader = BufReader::new(&file);
        let first_line = reader.lines().next().unwrap().unwrap();
        let mut expected = Line::from_values(
            vec![Some("1".to_string()), Some("Juan".to_string())],
            0,
            None,
        );
        expected.add_cell(Cell::new("21".to_string(), 1));
        let expected_line = serde_json::to_string(&expected).unwrap();
        assert_eq!(
            first_line, expected_line,
            "No se actualizó el registro correctamente"
        );
        drop(file);

        let txt = "drop keyspace test_update_keyspace;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        drop::drop(&mut query, &mut keyspace, &data_folder).unwrap();
    }

    #[test]
    fn test_update_insert_if_not_exists() {
        let txt = "create keyspace if not exists test_update_keyspace2 with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let mut keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_update_keyspace2.test_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt =
            "update test_update_keyspace2.test_table set age = 21 where id = 1 and name = 'Juan';";
        let mut query = clean_instruction(txt);
        query.remove(0);

        match update(&mut query, &keyspace, &data_folder, !SUPERUSER, 1) {
            Ok(_) => {
                assert!(true);
            }
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let path = PathBuf::from("data/data_0000/test_update_keyspace2/test_table/1.csv");
        let file = open_read_file(&path).unwrap();
        let reader = BufReader::new(&file);
        let first_line = reader.lines().next().unwrap().unwrap();
        let expected = Line::from_values(
            vec![
                Some("1".to_string()),
                Some("Juan".to_string()),
                Some("21".to_string()),
            ],
            1,
            None,
        );
        let expected_line = serde_json::to_string(&expected).unwrap();
        assert_eq!(
            first_line, expected_line,
            "No se actualizó el registro correctamente"
        );
        drop(file);

        let txt = "drop keyspace test_update_keyspace2;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        drop::drop(&mut query, &mut keyspace, &data_folder).unwrap();
    }

    #[test]
    fn test_update_not_enough_values() {
        let txt = "create keyspace if not exists test_update_keyspace3 with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let mut keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_update_keyspace3.test_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "update test_update_keyspace3.test_table set age = 21 where id = 1;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        match update(&mut query, &keyspace, &data_folder, !SUPERUSER, 1) {
            Ok(_) => {
                assert!(false, "No deberia poder haberse insertado la linea");
            }
            Err(e) => {
                e.display();
                assert!(true);
            }
        }

        let txt = "drop keyspace test_update_keyspace3;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        drop::drop(&mut query, &mut keyspace, &data_folder).unwrap();
    }
}
