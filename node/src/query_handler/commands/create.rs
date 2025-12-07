use std::path::{Path, PathBuf};

use native_protocol::Frame;

use crate::query_handler::functions::builders::{
    build_schema_change_result_keyspace, build_schema_change_result_table, build_void_result,
};
use crate::query_handler::functions::extract::get_single_value;
use crate::query_handler::functions::keyspaces::{self, check_map, new_keyspace};
use crate::query_handler::functions::map_options::get_map;
use crate::query_handler::functions::roles::{get_password, get_roles_permissions, insert_role};
use crate::query_handler::functions::syntax::{
    do_if_not_exist, ok_command, ok_ending, ok_start_options,
};
use crate::query_handler::functions::table_definition::get_new_columns;
use crate::query_handler::functions::tables::new_table;
use crate::query_handler::functions::tables::{self, define_keyspace};
use crate::query_handler::global_enums::SUPERUSER;
use crate::query_handler::global_enums::{command::CommandCQL, errors::ErrorCQL, Keyspace};

/// Crea un espacio de trabajo
///
/// Se reproduce el comando CREATE basado en el lenguaje CQL en donde se crea un espacio de trabajo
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
pub fn create(
    query: &mut Vec<String>,
    keyspace: &Option<Keyspace>,
    data_folder: &PathBuf,
) -> Result<Frame, ErrorCQL> {
    match query.first() {
        Some(name) => match CommandCQL::new(name.as_str()) {
            CommandCQL::Keyspace => create_keyspace(query, data_folder),
            CommandCQL::Table => create_table(query, keyspace, data_folder),
            CommandCQL::Role => create_role(query, data_folder),
            _ => Err(ErrorCQL::InvalidSyntax(format!(
                "'{}' no es un comando válido para crear",
                name
            ))),
        },
        None => Err(ErrorCQL::InvalidSyntax(String::from(
            "No se especificó el tipo de espacio de trabajo a crear",
        ))),
    }
}

fn create_keyspace(query: &mut Vec<String>, data_folder: &Path) -> Result<Frame, ErrorCQL> {
    ok_command(query, CommandCQL::Keyspace)?;

    let handle_error = do_if_not_exist(query)?;

    let keyspace = get_single_value(query)?;

    ok_command(query, CommandCQL::With)?;

    ok_start_options(query)?;

    let map = get_map(query)?;
    let class = check_map(map)?;

    ok_ending(query)?;

    if keyspaces::exists(&keyspace, data_folder) {
        if handle_error {
            return build_void_result();
        }
        return Err(ErrorCQL::AlreadyExists(
            format!("El keyspace '{}' ya existe", &keyspace),
            keyspace,
            String::new(),
        ));
    }
    new_keyspace(class, &keyspace, data_folder)?;
    build_schema_change_result_keyspace(keyspace, "CREATED")
}

fn create_table(
    query: &mut Vec<String>,
    keyspace: &Option<Keyspace>,
    data_folder: &Path,
) -> Result<Frame, ErrorCQL> {
    ok_command(query, CommandCQL::Table)?;

    let handle_error = do_if_not_exist(query)?;

    let full = get_single_value(query)?;
    let (keyspace_to_use, table) =
        define_keyspace(&full, keyspace, &mut None, data_folder, SUPERUSER)?;

    let (columns, primary_key) = get_new_columns(query)?;

    ok_ending(query)?;

    if tables::exists(&keyspace_to_use, &table, data_folder) {
        if handle_error {
            return build_void_result();
        }
        return Err(ErrorCQL::AlreadyExists(
            format!(
                "La tabla '{}' ya existe en el keyspace '{}'",
                table, keyspace_to_use
            ),
            keyspace_to_use,
            table,
        ));
    }
    new_table(&keyspace_to_use, &table, columns, primary_key, data_folder)?;
    build_schema_change_result_table(keyspace_to_use, table, "CREATED")
}

fn create_role(query: &mut Vec<String>, data_folder: &PathBuf) -> Result<Frame, ErrorCQL> {
    ok_command(query, CommandCQL::Role)?;

    let handle_error = do_if_not_exist(query)?;

    let role = get_single_value(query)?;

    ok_command(query, CommandCQL::With)?;
    let password = get_password(query)?;

    let (superuser, login) = get_roles_permissions(query)?;

    ok_ending(query)?;

    insert_role(role, password, superuser, login, handle_error, data_folder)
}

#[cfg(test)]
mod tests {
    use std::{
        io::{BufRead, BufReader},
        path::PathBuf,
    };

    use crate::query_handler::{
        commands::process::clean_instruction, functions::files::open_read_file,
        global_enums::columns::Line,
    };

    use super::*;

    #[test]
    fn test_create_keyspace() {
        let txt = "create keyspace test_create_keyspace with replication = {'class': 'SimpleStrategy', 'replication_factor': '1'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        let result = create(&mut query.clone(), &keyspace, &data_folder);
        match result {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let mut path = PathBuf::from("data/data_0000/test_create_keyspace");
        assert!(path.exists() && path.is_dir());
        path.push("metadata");
        path.set_extension("csv");
        assert!(path.exists() && path.is_file());

        let file = open_read_file(&path).unwrap();
        let reader = BufReader::new(file);
        let content = reader.lines().next().unwrap().unwrap();
        assert_eq!(content, "SimpleStrategy,1");

        std::fs::remove_file(&path).unwrap();
        path.pop();
        std::fs::remove_dir_all(&path).unwrap();
    }

    #[test]
    fn test_create_keyspace_already_exists() {
        let txt = "create keyspace test_create_keyspace2 with replication = {'class': 'SimpleStrategy', 'replication_factor': '1'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let mut path = PathBuf::from("data/data_0000/test_create_keyspace2/metadata.csv");

        let result2 = create(&mut query.clone(), &keyspace, &data_folder);
        if let Err(ErrorCQL::AlreadyExists(w, _, _)) = result2 {
            assert_eq!(w, "El keyspace 'test_create_keyspace2' ya existe");
        } else {
            assert!(false);
        }

        let txt = "create keyspace if not exists test_create_keyspace2 with replication = {'class': 'SimpleStrategy', 'replication_factor': '1'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let result3 = create(&mut query.clone(), &keyspace, &data_folder);
        match result3 {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        std::fs::remove_file(&path).unwrap();
        path.pop();
        std::fs::remove_dir_all(&path).unwrap();
    }

    #[test]
    fn test_create_table() {
        let txt = "create keyspace test_create_keyspace3 with replication = {'class': 'SimpleStrategy', 'replication_factor': '1'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt =
            "create table test_create_keyspace3.test_table (id int, name text, primary key (id));"
                .to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);

        let result = create(&mut query.clone(), &keyspace, &data_folder);
        match result {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let mut path = PathBuf::from("data/data_0000/test_create_keyspace3/test_table");
        assert!(path.exists() && path.is_dir());
        path.push("metadata");
        path.set_extension("csv");
        assert!(path.exists() && path.is_file());

        let file = open_read_file(&path).unwrap();
        let reader = BufReader::new(file);
        let lines = reader.lines();
        let content = vec!["id", "", "id,int", "name,text"];
        for (i, line) in lines.enumerate() {
            let l = line.unwrap();
            assert_eq!(l, content[i]);
        }

        std::fs::remove_file(&path).unwrap();
        path.pop();
        std::fs::remove_dir_all(&path).unwrap();
        path.pop();
        std::fs::remove_dir_all(&path).unwrap();
    }

    #[test]
    fn test_table_already_exists() {
        let txt = "create keyspace test_create_keyspace4 with replication = {'class': 'SimpleStrategy', 'replication_factor': '1'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt =
            "create table test_create_keyspace4.test_table (id int, name text, primary key (id));"
                .to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);

        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let mut path =
            PathBuf::from("data/data_0000/test_create_keyspace4/test_table/metadata.csv");

        let result2 = create(&mut query.clone(), &keyspace, &data_folder);
        if let Err(ErrorCQL::AlreadyExists(w, _, _)) = result2 {
            assert_eq!(
                w,
                "La tabla 'test_table' ya existe en el keyspace 'test_create_keyspace4'"
            );
        } else {
            assert!(false);
        }

        let txt = "create table if not exists test_create_keyspace4.test_table (id int, name text, primary key (id));".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let result3 = create(&mut query.clone(), &keyspace, &data_folder);
        match result3 {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        std::fs::remove_file(&path).unwrap();
        path.pop();
        std::fs::remove_dir_all(&path).unwrap();
        path.pop();
        std::fs::remove_dir_all(&path).unwrap();
    }

    #[test]
    fn test_role() {
        let txt = "create keyspace if not exists system_auth with replication = {'class': 'SimpleStrategy', 'replication_factor': '1'};".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);
        let keyspace = None;
        let data_folder = PathBuf::from("data/data_0000");

        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt = "create table if not exists system_auth.roles (role text, password text, superuser boolean, login boolean, primary key (role));".to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);

        create(&mut query.clone(), &keyspace, &data_folder).unwrap();

        let txt =
            "create role aasuperuser with password = '1234' and superuser = true and login = true;"
                .to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);

        match create(&mut query.clone(), &keyspace, &data_folder) {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let txt = "create role app with password = 'monke' and superuser = false and login = true;"
            .to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);

        match create(&mut query.clone(), &keyspace, &data_folder) {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let txt = "create role unused with password = 
        'nothere' and superuser = false and login = false;"
            .to_string();
        let mut query = clean_instruction(&txt);
        query.remove(0);

        match create(&mut query.clone(), &keyspace, &data_folder) {
            Ok(_) => {}
            Err(e) => {
                e.display();
                assert!(false);
            }
        }

        let mut path = PathBuf::from("data/data_0000/system_auth/roles");
        assert!(
            path.exists() && path.is_dir(),
            "No existe la tabla de roles"
        );

        path.push("aasuperuser.csv");
        assert!(path.exists() && path.is_file());
        let file = open_read_file(&path).unwrap();
        let reader = BufReader::new(file);
        let content = reader.lines().next().unwrap().unwrap();
        let saved = serde_json::from_str::<Line>(&content).unwrap();
        assert_eq!(
            saved.get_cell(0).unwrap().value.clone().unwrap(),
            "aasuperuser"
        );
        assert_eq!(saved.get_cell(2).unwrap().value.clone().unwrap(), "true");
        assert_eq!(saved.get_cell(3).unwrap().value.clone().unwrap(), "true");
        println!(
            "Password for aasuperuser: {}",
            saved.get_cell(1).unwrap().value.clone().unwrap()
        );
        path.pop();

        path.push("app.csv");
        assert!(path.exists() && path.is_file());
        let file = open_read_file(&path).unwrap();
        let reader = BufReader::new(file);
        let content = reader.lines().next().unwrap().unwrap();
        let saved = serde_json::from_str::<Line>(&content).unwrap();
        assert_eq!(saved.get_cell(0).unwrap().value.clone().unwrap(), "app");
        assert_eq!(saved.get_cell(2).unwrap().value.clone().unwrap(), "false");
        assert_eq!(saved.get_cell(3).unwrap().value.clone().unwrap(), "true");
        println!(
            "Password for app: {}",
            saved.get_cell(1).unwrap().value.clone().unwrap()
        );
        path.pop();

        path.push("unused.csv");
        assert!(path.exists() && path.is_file());
        let file = open_read_file(&path).unwrap();
        let reader = BufReader::new(file);
        let content = reader.lines().next().unwrap().unwrap();
        let saved = serde_json::from_str::<Line>(&content).unwrap();
        assert_eq!(saved.get_cell(0).unwrap().value.clone().unwrap(), "unused");
        assert_eq!(saved.get_cell(2).unwrap().value.clone().unwrap(), "false");
        assert_eq!(saved.get_cell(3).unwrap().value.clone().unwrap(), "false");
        println!(
            "Password for unused: {}",
            saved.get_cell(1).unwrap().value.clone().unwrap()
        );
        path.pop();

        path.pop();
        std::fs::remove_dir_all(&path).unwrap();
    }
}
