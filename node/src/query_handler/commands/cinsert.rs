use std::path::Path;

use crate::query_handler::functions::extract::{
    get_input, get_insert_values, get_single_value, InputType,
};
use crate::query_handler::functions::files::get_table_path;
use crate::query_handler::functions::metadata::{get_insert_columns_info, get_metadata};
use crate::query_handler::functions::syntax::{do_if_not_exist, ok_command, ok_ending};
use crate::query_handler::functions::tables::define_keyspace;
use crate::query_handler::global_enums::{
    columns::{ColType, ColumnData, Row},
    command::CommandCQL,
    errors::ErrorCQL,
    Keyspace, LITERAL, PAR,
};

/// Recupera partition keys de una inserción
///
/// Analiza una consulta de inserción y recupera las partition keys de la misma
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los comandos de la consulta
/// * `keyspace` - Keyspace seteado en la sesión
/// * `last_used_keyspace` - Keyspace usado en la última consulta. Puede ser el mismo de la sesión o uno explícito
/// * `data_folder` - Identificador del nodo
/// * `superuser` - Booleano de permisos
///
/// # Retorna
///
/// Ok(Vec<String>) Si la función se ejecuta correctamente con las claves de partición de la consulta,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn cinsert(
    query: &mut Vec<String>,
    keyspace: &Option<Keyspace>,
    last_used_keyspace: &mut Option<Keyspace>,
    data_folder: &Path,
    superuser: bool,
) -> Result<Vec<String>, ErrorCQL> {
    ok_command(query, CommandCQL::Into)?;

    let full = get_single_value(query)?;
    let (keyspace_to_use, table) =
        define_keyspace(&full, keyspace, last_used_keyspace, data_folder, superuser)?;
    let mut path = get_table_path(&table, &keyspace_to_use, data_folder)?;
    let metadata = get_metadata(&mut path)?;
    let insert_columns = get_input(query, PAR, !LITERAL, InputType::ColumnNames)?;
    ok_pk_columns(&insert_columns, &metadata)?;
    ok_command(query, CommandCQL::Values)?;

    let ic_info = get_insert_columns_info(&insert_columns, &metadata)?;

    let row = get_insert_values(query, &metadata, &ic_info, 0)?;
    do_if_not_exist(query)?;

    ok_ending(query)?;

    return_partition_keys(&metadata, &row)
}

fn ok_pk_columns(insert_columns: &[String], columns: &Vec<ColumnData>) -> Result<(), ErrorCQL> {
    for col in columns {
        if (col.col_type == ColType::PartitionKey || col.col_type == ColType::ClusteringColumn)
            && !insert_columns.contains(&col.name)
        {
            return Err(ErrorCQL::InvalidColumn(format!(
                "No se le especifica valor a la columna '{}', que es clave primaria de la tabla",
                col.name
            )));
        }
    }
    Ok(())
}

fn return_partition_keys(columns: &Vec<ColumnData>, row: &Row) -> Result<Vec<String>, ErrorCQL> {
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
    Ok(partition_key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query_handler::{
        commands::{create::create, drop, process::clean_instruction},
        global_enums::SUPERUSER,
    };
    use std::path::PathBuf;

    #[test]
    fn test_cinsert() {
        let txt = "create keyspace if not exists test_cinsert_keyspace with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let keyspace = None;
        let mut last_used_keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");
        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_cinsert_keyspace.test_table (id int, name text, age int, primary key (id, name));".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt =
            "insert into test_cinsert_keyspace.test_table (id, name, age) values (1, 'Juan', 20);"
                .to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        match cinsert(
            &mut query.clone(),
            &keyspace,
            &mut last_used_keyspace,
            &data_folder,
            !SUPERUSER,
        ) {
            Ok(partition_keys) => {
                assert_eq!(partition_keys, vec!["1".to_string()]);
            }
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let txt = "drop keyspace test_cinsert_keyspace;".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        drop::drop(&mut query, &mut last_used_keyspace, &data_folder).unwrap();
    }

    #[test]
    fn test_insert_not_enough_values() {
        let txt = "create keyspace if not exists test_cinsert_keyspace2 with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let keyspace = None;
        let mut last_used_keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");
        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_cinsert_keyspace2.test_table (id int, name text, age int, primary key (id, name));".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt = "insert into test_cinsert_keyspace2.test_table (age, name) values (27, 'Juan');"
            .to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        match cinsert(
            &mut query.clone(),
            &keyspace,
            &mut last_used_keyspace,
            &data_folder,
            !SUPERUSER,
        ) {
            Err(ErrorCQL::InvalidColumn(e)) => {
                assert_eq!(e, "No se le especifica valor a la columna 'id', que es clave primaria de la tabla");
            }
            _ => {
                assert!(false);
            }
        }

        let txt = "drop keyspace test_cinsert_keyspace2;".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        drop::drop(&mut query, &mut last_used_keyspace, &data_folder).unwrap();
    }

    #[test]
    fn test_insert_not_correct_type() {
        let txt = "create keyspace if not exists test_cinsert_keyspace3 with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let keyspace = None;
        let mut last_used_keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");
        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_cinsert_keyspace3.test_table (id int, name text, age int, primary key (id, name));".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt = "insert into test_cinsert_keyspace3.test_table (id, name, age) values (1, 'Juan', '20');".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        match cinsert(
            &mut query.clone(),
            &keyspace,
            &mut last_used_keyspace,
            &data_folder,
            !SUPERUSER,
        ) {
            Err(ErrorCQL::InvalidSyntax(e)) => {
                assert_eq!(e, "El tipo de dato 'int' no es compatible con el valor '20', que estaba entre comillas simples");
            }
            Err(e) => {
                e.display();
                assert!(false);
            }
            _ => {
                assert!(false, "No deberia dar ok");
            }
        }

        let txt = "drop keyspace test_cinsert_keyspace3;".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        drop::drop(&mut query, &mut last_used_keyspace, &data_folder).unwrap();
    }
}
