use std::path::Path;

use crate::query_handler::functions::condition::{if_clause, where_clause};
use crate::query_handler::functions::extract::{get_single_value, get_updates};
use crate::query_handler::functions::files::get_table_path;
use crate::query_handler::functions::metadata::get_metadata;
use crate::query_handler::functions::syntax::{ok_command, ok_ending};
use crate::query_handler::functions::tables::define_keyspace;
use crate::query_handler::global_enums::{command::CommandCQL, errors::ErrorCQL, Keyspace};

/// Actualiza registros en un archivo CSV
///
/// Se reproduce el comando UPDATE basado en el lenguaje CQL, en donde se actualiza un registro en un archivo CSV, en base a una condición
/// En caso de no haber condición, se actualizarán todos los registros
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
pub fn cupdate(
    query: &mut Vec<String>,
    keyspace: &Option<Keyspace>,
    last_used_keyspace: &mut Option<Keyspace>,
    data_folder: &Path,
    superuser: bool,
) -> Result<Vec<String>, ErrorCQL> {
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
    ok_command(query, CommandCQL::Set)?;

    get_updates(query, &mut metadata)?;
    let (_, pks) = where_clause(query, &mut metadata, false)?;
    if_clause(query, &mut metadata)?;
    ok_ending(query)?;
    Ok(pks.into_iter().map(|(value, _)| value).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query_handler::commands::create::create;
    use crate::query_handler::commands::drop;
    use crate::query_handler::commands::insert::insert;
    use crate::query_handler::commands::process::clean_instruction;
    use crate::query_handler::global_enums::SUPERUSER;
    use std::path::PathBuf;

    #[test]
    fn test_cupdate() {
        let txt = "create keyspace if not exists test_cupdate_keyspace with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let mut keyspace = None;
        let mut last_used_keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_cupdate_keyspace.test_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt =
            "insert into test_cupdate_keyspace.test_table (id, name, age) values (1, 'Juan', 20);";
        let mut query = clean_instruction(txt);
        query.remove(0);

        insert(&mut query, &keyspace, &data_folder, !SUPERUSER, 0).unwrap();

        let txt = "update test_cupdate_keyspace.test_table set age = 21 where id = 1;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        match cupdate(
            &mut query,
            &keyspace,
            &mut last_used_keyspace,
            &data_folder,
            !SUPERUSER,
        ) {
            Ok(v) => {
                assert_eq!(
                    v,
                    vec!["1".to_string()],
                    "No se recuperaron los valores de las claves de partición correctamente"
                );
            }
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let txt = "drop keyspace test_cupdate_keyspace;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        drop::drop(&mut query, &mut keyspace, &data_folder).unwrap();
    }

    #[test]
    fn test_cupdate_wrong_type() {
        let txt = "create keyspace if not exists test_cupdate_keyspace3 with replication = { 'class' : 'SimpleStrategy', 'replication_factor' : '1' };";
        let mut query = clean_instruction(txt);
        query.remove(0);
        let mut keyspace = None;
        let mut last_used_keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists test_cupdate_keyspace3.test_table (id int, name text, age int, primary key (id, name));";
        let mut query = clean_instruction(txt);
        query.remove(0);

        create(&mut query, &keyspace, &data_folder).unwrap();

        let txt =
            "insert into test_cupdate_keyspace3.test_table (id, name, age) values (1, 'Juan', 20);";
        let mut query = clean_instruction(txt);
        query.remove(0);

        insert(&mut query, &keyspace, &data_folder, !SUPERUSER, 0).unwrap();

        let txt = "update test_cupdate_keyspace3.test_table set age = '21' where id = 1;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        match cupdate(
            &mut query,
            &keyspace,
            &mut last_used_keyspace,
            &data_folder,
            !SUPERUSER,
        ) {
            Ok(_) => {
                assert!(false);
            }
            Err(e) => {
                assert_eq!(e.message(), "El tipo de dato 'int' no es compatible con el valor '21', que estaba entre comillas simples");
            }
        }

        let txt = "drop keyspace test_cupdate_keyspace3;";
        let mut query = clean_instruction(txt);
        query.remove(0);

        drop::drop(&mut query, &mut keyspace, &data_folder).unwrap();
    }
}
