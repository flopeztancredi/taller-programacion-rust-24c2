use crate::query_handler::functions::extract::get_single_value;
use crate::query_handler::functions::files::{
    aux_file, clean_files, open_read_file, write_in_table,
};
use crate::query_handler::functions::keyspaces::get_replication_factor;
use crate::query_handler::functions::metadata::get_metadata;
use crate::query_handler::functions::type_validation::ok_type;
use crate::query_handler::global_enums::{
    columns::*, command::CommandCQL, errors::ErrorCQL, Keyspace,
};
use std::fs::{self, File};
use std::io::Write;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

/// Enumerador de acciones
pub enum Action {
    Add,
    Drop,
}

/// Definición de keyspace
///
/// Se define el keyspace que se va a utilizar, sea porque está explícito en la consulta o porque se seteó en la sesión
///
/// # Parámetros
///
/// * `full` - Nombre de la tabla
/// * `keyspace` - Keyspace seteado en la sesión
///
/// # Retorna
///
/// Ok((String, String)) Si la función se ejecuta correctamente, retorna el keyspace y la tabla
/// Err(ErrorCQL) Si no se especificó el keyspace
pub fn define_keyspace(
    full: &String,
    keyspace: &Option<Keyspace>,
    last_used_keyspace: &mut Option<Keyspace>,
    data_folder: &Path,
    superuser: bool,
) -> Result<(String, String), ErrorCQL> {
    let (explicit, exp_keyspace, table) = check_for_explicit_keyspace(full);
    if explicit {
        if exp_keyspace == "system_auth" && !superuser {
            return Err(ErrorCQL::Unauthorized(String::from(
                "No se cuenta con los permisos para acceder a este keyspace",
            )));
        }
        if !exists(&exp_keyspace, &table, data_folder) {
            return Ok((exp_keyspace, table));
        }
        let rf = get_replication_factor(&exp_keyspace, data_folder)?;
        *last_used_keyspace = Some(Keyspace {
            name: exp_keyspace.to_string(),
            rf,
        });
        return Ok((exp_keyspace, table));
    } else if let Some(k) = keyspace {
        *last_used_keyspace = keyspace.clone();
        return Ok((k.name.to_string(), table));
    }
    Err(ErrorCQL::InvalidKeyspace(String::from(
        "No se especificó el keyspace",
    )))
}

fn check_for_explicit_keyspace(name: &String) -> (bool, String, String) {
    let parts: Vec<&str> = name.split(".").collect();
    if parts.len() == 2 {
        return (true, parts[0].to_string(), parts[1].to_string());
    }
    (false, String::new(), name.to_string())
}

/// Verifica si una tabla existe
///
/// # Parámetros
///
/// * `keyspace` - Keyspace donde se encuentra la tabla
/// * `table` - Nombre de la tabla
/// * `data_folder` - ID del nodo
///
/// # Retorna
///
/// true si la tabla existe, false en caso contrario
pub fn exists(keyspace: &String, table: &String, data_folder: &Path) -> bool {
    let mut path = data_folder.to_path_buf();
    path.push(keyspace);
    path.push(table);
    path.exists() && path.is_dir()
}

/// Crear una tabla
///
/// Se crea una tabla con los datos proporcionados
///
/// # Parámetros
///
/// * `keyspace` - Keyspace donde se creará la tabla
/// * `table` - Nombre de la tabla
/// * `columns` - Vector de tuplas que contiene el nombre y tipo de las columnas
/// * `primary_key` - Clave primaria de la tabla
/// * `data_folder` - ID del nodo
///
/// # Retorna
///
/// Ok(()) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si no se puede crear la tabla
pub fn new_table(
    keyspace: &String,
    table: &String,
    columns: Vec<(String, String)>,
    primary_key: PrimaryKey,
    data_folder: &Path,
) -> Result<(), ErrorCQL> {
    let mut path = data_folder.to_path_buf();
    path.push(keyspace);
    if !path.exists() || !path.is_dir() {
        return Err(ErrorCQL::InvalidKeyspace(format!(
            "El keyspace '{}' no existe",
            keyspace
        )));
    }
    create_dir(&mut path, table)?;
    create_metadata(&mut path, &columns, primary_key)
}

fn create_dir(path: &mut PathBuf, table: &String) -> Result<(), ErrorCQL> {
    path.push(table);
    std::fs::create_dir_all(path).map_err(|_| {
        ErrorCQL::GenericError(String::from("Error al crear el directorio de la tabla"))
    })
}

fn create_metadata(
    path: &mut PathBuf,
    columns: &Vec<(String, String)>,
    primary_key: PrimaryKey,
) -> Result<(), ErrorCQL> {
    path.push("metadata");
    path.set_extension("csv");
    let mut file = File::create(path).map_err(|_| {
        ErrorCQL::GenericError(String::from("Error al crear el archivo de metadata"))
    })?;
    write_metadata(&mut file, columns, primary_key)
}

fn write_metadata(
    file: &mut File,
    columns: &Vec<(String, String)>,
    primary_key: PrimaryKey,
) -> Result<(), ErrorCQL> {
    let mut metadata = String::new();
    for col in primary_key.partition_key {
        metadata.push_str(&col);
        metadata.push(',');
    }
    metadata.pop();
    metadata.push('\n');
    for col in &primary_key.clustering_key {
        metadata.push_str(col);
        metadata.push(',');
    }
    if !primary_key.clustering_key.is_empty() {
        metadata.pop();
    }
    metadata.push('\n');
    for (col, col_type) in columns {
        metadata.push_str(col);
        metadata.push(',');
        metadata.push_str(col_type);
        metadata.push('\n');
    }
    file.write_all(metadata.as_bytes())
        .map_err(|_| ErrorCQL::GenericError(String::from("Error al escribir en el archivo")))
}

/// Modificar una tabla
///
/// Se modifica una tabla con los datos proporcionados
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los comandos de la consulta
/// * `keyspace` - Keyspace donde se creará la tabla
/// * `table` - Nombre de la tabla
/// * `column_name` - Nombre de la columna a modificar
/// * `action` - Acción a realizar
/// * `data_folder` - ID del nodo
///
/// # Retorna
///
/// Ok(()) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si no se puede modificar la tabla
pub fn modify_table(
    query: &mut Vec<String>,
    keyspace: &String,
    table: &String,
    column_name: &String,
    action: Action,
    data_folder: &Path,
) -> Result<(), ErrorCQL> {
    match action {
        Action::Add => {
            let col_type = get_single_value(query)?;
            ok_type(&col_type)?;
            return add_column(keyspace, table, column_name, &col_type, data_folder);
        }
        Action::Drop => (), // todo > drop_column(keyspace, table, &column_name),
    }
    Ok(())
}

/// Definir acción
///
/// Se define la acción a realizar en la modificación de una tabla, sea agregar o eliminar una columna
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los comandos de la consulta
///
/// # Retorna
///
/// Ok(Action) Si la función se ejecuta correctamente, retorna la acción a realizar
/// Err(ErrorCQL) Si no se puede definir la acción
pub fn define_action(query: &mut Vec<String>) -> Result<Action, ErrorCQL> {
    let action = match query.first() {
        Some(c) => match CommandCQL::new(c.as_str()) {
            CommandCQL::Add => Action::Add,
            CommandCQL::Drop => Action::Drop,
            _ => {
                return Err(ErrorCQL::InvalidSyntax(String::from(
                    "No se especificó el tipo de espacio de trabajo a crear",
                )))
            }
        },
        None => {
            return Err(ErrorCQL::InvalidSyntax(String::from(
                "No se especificó el tipo de espacio de trabajo a crear",
            )))
        }
    };
    query.remove(0);
    Ok(action)
}

/// Eliminar una tabla
///
/// Se elimina una tabla
///
/// # Parámetros
///
/// * `keyspace` - Keyspace donde se encuentra la tabla
/// * `table` - Nombre de la tabla
/// * `data_folder` - ID del nodo
///
/// # Retorna
///
/// Ok(()) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si no se puede eliminar la tabla
pub fn delete_table(keyspace: &String, table: &String, data_folder: &Path) -> Result<(), ErrorCQL> {
    let mut path = data_folder.to_path_buf();
    path.push(keyspace);
    path.push(table);
    println!("{:?}, exists: {}", path, path.exists() && path.is_dir());
    std::fs::remove_dir_all(path).map_err(|_| {
        ErrorCQL::GenericError(String::from("Error al eliminar el directorio de la tabla"))
    })
}

/// Agregar columna
///
/// Esta función agrega una columna a una tabla y a su metadata
///
/// # Parámetros
///
/// * `keyspace` - Nombre del keyspace
/// * `table` - Nombre de la tabla
/// * `column_name` - Nombre de la columna a agregar
/// * `col_type` - Tipo de la columna a agregar
/// * `data_folder` - ID del nodo
///
/// # Retorna
///
/// Ok(()) si se puede agregar la columna correctamente tanto en las particiones como en la metadata,
/// Err(ErrorCQL) en caso contrario
pub fn add_column(
    keyspace: &String,
    table: &String,
    column_name: &String,
    col_type: &str,
    data_folder: &Path,
) -> Result<(), ErrorCQL> {
    let mut path = data_folder.to_path_buf();
    path.push(keyspace);
    path.push(table);
    check_columns(&mut path, column_name)?;
    add_column_in_table(&path)?;
    add_column_in_metadata(&mut path, column_name, col_type)
}

fn add_column_in_table(path: &PathBuf) -> Result<(), ErrorCQL> {
    for entry in fs::read_dir(path).map_err(|_| {
        ErrorCQL::GenericError(String::from("Error al leer el contenido del keyspace"))
    })? {
        let entry = entry.map_err(|_| {
            ErrorCQL::GenericError(String::from("Error al leer el contenido del keyspace"))
        })?;
        if entry.file_name() == "metadata.csv" {
            continue;
        }
        let path = entry.path();

        let aux_path = aux_file(&path)?;
        let file = open_read_file(&path)?;
        let reader = BufReader::new(file);
        let lines = reader.lines();
        for line in lines {
            match line {
                Ok(l) => {
                    let mut row = l;
                    row.push(',');
                    write_in_table(&aux_path, row)?
                }
                Err(_) => break,
            }
        }
        clean_files(&path, aux_path)?;
    }
    Ok(())
}

fn check_columns(path: &mut PathBuf, column_name: &String) -> Result<(), ErrorCQL> {
    let columns = get_metadata(path)?;
    for col in columns {
        if col.name == *column_name {
            return Err(ErrorCQL::InvalidColumn(String::from(
                "La columna ya existe en la tabla",
            )));
        }
    }
    Ok(())
}

fn add_column_in_metadata(
    path: &mut PathBuf,
    column_name: &String,
    col_type: &str,
) -> Result<(), ErrorCQL> {
    path.push("metadata");
    path.set_extension("csv");
    let mut append = String::from(column_name);
    append.push(',');
    append.push_str(col_type);
    write_in_table(path, append)
}
