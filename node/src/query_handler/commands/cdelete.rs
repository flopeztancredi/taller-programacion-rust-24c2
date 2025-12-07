use std::path::Path;

use crate::query_handler::functions::condition::{if_clause, where_clause};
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
///
/// # Retorna
///
/// Ok(Vec<String>) Si la función se ejecuta correctamente con las claves de partición de la consulta,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn cdelete(
    query: &mut Vec<String>,
    keyspace: &Option<Keyspace>,
    last_used_keyspace: &mut Option<Keyspace>,
    data_folder: &Path,
    superuser: bool,
) -> Result<Vec<String>, ErrorCQL> {
    ok_command(query, CommandCQL::From)?;
    let full_table_name = get_single_value(query)?;
    let (keyspace_to_use, table) = define_keyspace(
        &full_table_name,
        keyspace,
        last_used_keyspace,
        data_folder,
        superuser,
    )?;
    let mut path = get_table_path(&table, &keyspace_to_use, data_folder)?;
    let mut metadata = get_metadata(&mut path)?;

    let (_, pks) = where_clause(query, &mut metadata, false)?;
    if_clause(query, &mut metadata)?;
    ok_ending(query)?;
    Ok(pks.into_iter().map(|(value, _)| value).collect())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::cdelete;
    use crate::query_handler::commands::create::create;
    use crate::query_handler::commands::drop;
    use crate::query_handler::commands::process::clean_instruction;
    use crate::query_handler::global_enums::SUPERUSER;

    #[test]
    fn test_cdelete() {
        let txt = "create keyspace if not exists test_cdelete_keyspace with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let mut keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_cdelete_keyspace.test_cdelete_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt =
            "delete from test_cdelete_keyspace.test_cdelete_table where id = 1 and name = 'Juan';";
        let mut query = clean_instruction(txt);
        let mut last_used_keyspace = None;
        query.remove(0);

        match cdelete(
            &mut query,
            &keyspace,
            &mut last_used_keyspace,
            &data_folder,
            !SUPERUSER,
        ) {
            Ok(v) => {
                assert_eq!(v, vec!["1".to_string()]);
            }
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let txt = "drop keyspace test_cdelete_keyspace;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        drop::drop(&mut query, &mut keyspace, &data_folder).unwrap();
    }
}
