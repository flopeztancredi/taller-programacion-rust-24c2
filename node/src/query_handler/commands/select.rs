use std::path::Path;

use crate::query_handler::functions::builders::build_row_result;
use crate::query_handler::functions::condition::where_clause;
use crate::query_handler::functions::extract::{get_input, get_single_value, InputType};
use crate::query_handler::functions::files::get_table_path;
use crate::query_handler::functions::metadata::get_metadata;
use crate::query_handler::functions::rows_selection::select_rows;
use crate::query_handler::functions::syntax::{is_all_columns, ok_command, ok_ending};
use crate::query_handler::functions::tables::define_keyspace;
use crate::query_handler::global_enums::columns::ColumnData;
use crate::query_handler::global_enums::Keyspace;
use crate::query_handler::global_enums::{command::CommandCQL, errors::ErrorCQL};
use native_protocol::Frame;

const PAR: bool = true;
const LITERAL: bool = true;

/// Selecciona registros de un archivo CSV
///
/// Se reproduce el comando SELECT basado en el lenguaje CQL, en donde se seleccionan registros de un archivo CSV, en base a una condición
/// En caso de no haber condición, se seleccionarán todos los registros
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
/// Ok(Frame::Result::ResultRows) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn select(
    query: &mut Vec<String>,
    keyspace: &Option<Keyspace>,
    data_folder: &Path,
    superuser: bool,
) -> Result<Frame, ErrorCQL> {
    let all_columns = is_all_columns(query)?;
    let mut columns = Vec::new();
    if !all_columns {
        columns = get_input(query, !PAR, !LITERAL, InputType::ColumnNames)?;
    }
    ok_command(query, CommandCQL::From)?;

    let full = get_single_value(query)?;
    let (keyspace_to_use, table) =
        define_keyspace(&full, keyspace, &mut None, data_folder, superuser)?;
    let mut path = get_table_path(&table, &keyspace_to_use, data_folder)?;
    let mut metadata = get_metadata(&mut path)?;

    let (condition, partition_keys) = where_clause(query, &mut metadata, false)?;

    ok_ending(query)?;
    let col_specs = get_col_spec(&columns, all_columns, &mut metadata)?;
    let rows = select_rows(
        columns,
        &metadata,
        &mut path,
        all_columns,
        &condition,
        &partition_keys,
    )?;
    build_row_result(rows, col_specs, keyspace_to_use.as_str(), table.as_str())
}

fn get_col_spec(
    columns: &Vec<String>,
    all_columns: bool,
    metadata: &mut Vec<ColumnData>,
) -> Result<Vec<(String, String)>, ErrorCQL> {
    let mut col_specs = Vec::new();
    if all_columns {
        metadata.sort_by(|a, b| a.index.cmp(&b.index));
        for col in metadata {
            col_specs.push((col.name.to_string(), col.data_type.to_string()));
        }
    } else {
        for col in columns {
            let Some(col_data) = metadata.iter().find(|m| m.name == *col) else {
                return Err(ErrorCQL::InvalidColumn(String::from(
                    "Error al recuperar la informacion de las columnas seleccionadas.",
                )));
            };
            col_specs.push((col_data.name.to_string(), col_data.data_type.to_string()))
        }
    }
    Ok(col_specs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query_handler::commands::{
        create::create, drop, insert::insert, process::clean_instruction,
    };
    use crate::query_handler::global_enums::SUPERUSER;
    use native_protocol::builder::CQLValue;
    use native_protocol::FrameAdapter;
    use std::path::PathBuf;

    #[test]
    fn test_select_empty() {
        let txt = "create keyspace if not exists test_select_keyspace with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_select_keyspace.test_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt = "select * from test_select_keyspace.test_table where id = 1 and name = 'Juan'";
        let mut query = clean_instruction(txt);
        query.remove(0);

        match select(&mut query.clone(), &keyspace, &data_folder, !SUPERUSER) {
            Ok(frame) => match FrameAdapter::new(frame) {
                FrameAdapter::Result(result) => {
                    let rows = result.get_rows().unwrap();
                    assert_eq!(rows.len(), 0, "No deberia haber informacion de registros en la base de datos recien creada");
                }
                _ => {
                    assert!(false);
                }
            },
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let txt = "drop keyspace test_select_keyspace;";
        let mut query = clean_instruction(txt);
        query.remove(0);
        drop::drop(&mut query, &mut None, &data_folder).unwrap();
    }

    #[test]
    fn test_select_some() {
        let txt = "create keyspace if not exists test_select_keyspace2 with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_select_keyspace2.test_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt =
            "insert into test_select_keyspace2.test_table (id, name, age) values (1, 'Juan', 20);";
        let mut query = clean_instruction(txt);
        query.remove(0);
        insert(&mut query.clone(), &keyspace, &data_folder, !SUPERUSER, 0).unwrap();

        let txt =
            "select id, name from test_select_keyspace2.test_table where id = 1 and name = 'Juan'";
        let mut query = clean_instruction(txt);
        query.remove(0);

        match select(&mut query.clone(), &keyspace, &data_folder, !SUPERUSER) {
            Ok(frame) => match FrameAdapter::new(frame) {
                FrameAdapter::Result(result) => {
                    let rows = result.get_rows().unwrap();
                    assert_eq!(
                        rows.len(),
                        1,
                        "Deberia haber un registro en la base de datos recien creada"
                    );
                    assert_eq!(
                        rows[0].len(),
                        2,
                        "Deberia haber dos columnas en el registro"
                    );
                    assert_eq!(
                        rows[0][0],
                        CQLValue::Int(1),
                        "El valor de la columna id deberia ser 1"
                    );
                    assert_eq!(
                        rows[0][1],
                        CQLValue::Text("Juan".to_string()),
                        "El valor de la columna name deberia ser Juan"
                    );
                }
                _ => {
                    assert!(false);
                }
            },
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let txt = "drop keyspace test_select_keyspace2;";
        let mut query = clean_instruction(txt);
        query.remove(0);
        drop::drop(&mut query, &mut None, &data_folder).unwrap();
    }
}
