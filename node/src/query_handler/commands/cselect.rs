use std::path::Path;

use crate::query_handler::functions::condition::where_clause;
use crate::query_handler::functions::extract::{get_input, get_single_value, InputType};
use crate::query_handler::functions::files::get_table_path;
use crate::query_handler::functions::metadata::get_metadata;
use crate::query_handler::functions::syntax::{is_all_columns, ok_command, ok_ending};
use crate::query_handler::functions::tables::define_keyspace;
use crate::query_handler::global_enums::{
    columns::ColumnData, command::CommandCQL, errors::ErrorCQL, Keyspace, LITERAL, PAR,
};
/// Selecciona registros de un archivo CSV
///
/// Se reproduce el comando SELECT basado en el lenguaje CQL, en donde se seleccionan registros de un archivo CSV, en base a una condición y a un ordenamiento
/// En caso de no haber condición, se seleccionarán todos los registros
/// En caso de no haber ordenamiento, se mostrarán los registros en el orden en el que se encuentran en el archivo
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los comandos de la consulta
/// * `keyspace` - Keyspace seteado en la sesión
/// * `last_used_keyspace` - Último keyspace utilizado
/// * `data_folder` - Identificador del nodo
/// * `superuser` - Booleano de permisos
///
/// # Retorna
///
/// Ok(Vec<String>) Si la función se ejecuta correctamente se devuelve un vector con las partition keys,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn cselect(
    query: &mut Vec<String>,
    keyspace: &Option<Keyspace>,
    last_used_keyspace: &mut Option<Keyspace>,
    data_folder: &Path,
    superuser: bool,
) -> Result<Vec<String>, ErrorCQL> {
    let all_columns = is_all_columns(query)?;
    let mut columns = Vec::new();
    if !all_columns {
        columns = get_input(query, !PAR, !LITERAL, InputType::ColumnNames)?;
    }
    ok_command(query, CommandCQL::From)?;

    let full = get_single_value(query)?;
    let (keyspace_to_use, table) =
        define_keyspace(&full, keyspace, last_used_keyspace, data_folder, superuser)?;
    let mut path = get_table_path(&table, &keyspace_to_use, data_folder)?;
    let mut metadata = get_metadata(&mut path)?;
    are_valid_columns(&columns, &metadata, all_columns)?;

    let (_, pks) = where_clause(query, &mut metadata, false)?;
    ok_ending(query)?;

    Ok(pks.into_iter().map(|(value, _)| value).collect())
}

fn are_valid_columns(
    columns: &Vec<String>,
    metadata: &[ColumnData],
    all_columns: bool,
) -> Result<(), ErrorCQL> {
    if !all_columns {
        for c in columns {
            metadata
                .iter()
                .find(|&x| *x.name == *c)
                .ok_or(ErrorCQL::InvalidColumn(format!(
                    "La columna '{}' no existe en la tabla",
                    c
                )))?;
        }
    }
    Ok(())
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
    fn test_cselect() {
        let txt = "create keyspace if not exists test_cselect_keyspace with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_cselect_keyspace.test_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt = "select * from test_cselect_keyspace.test_table where id = 1 and name = 'Juan'";
        let mut query = clean_instruction(txt);
        query.remove(0);

        match cselect(
            &mut query.clone(),
            &keyspace,
            &mut None,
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

        let txt = "drop keyspace test_cselect_keyspace;";
        let mut query = clean_instruction(txt);
        query.remove(0);
        drop::drop(&mut query, &mut None, &data_folder).unwrap();
    }
}
