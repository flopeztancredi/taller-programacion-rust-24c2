use crate::query_handler::global_enums::errors::ErrorCQL;
use crate::query_handler::global_enums::Keyspace;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::Path;

use super::files::open_read_file;

pub enum Class {
    SimpleStrategy(i32),
    NetworkTopologyStrategy(Vec<i32>),
}

/// Analiza el mapa de la estrategia de replicación
///
/// # Parámetros
///
/// * `map` - Mapa de la estrategia de replicación
///
/// # Retorna
///
/// Ok(Class) Si se parsea una clase válida de la estrategia de replicación,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn check_map(map: HashMap<String, String>) -> Result<Class, ErrorCQL> {
    match map.get("class") {
        Some(value) => {
            if value == "SimpleStrategy" {
                Ok(Class::SimpleStrategy(check_ss_map(map)?))
            } else if value == "NetworkTopologyStrategy" {
                Ok(Class::NetworkTopologyStrategy(check_nts_map(map)?))
            } else {
                Err(ErrorCQL::InvalidKeyspace(String::from(
                    "Clase de la estrategia no válida",
                )))
            }
        }
        None => Err(ErrorCQL::InvalidSyntax(String::from(
            "No se especificó la clase de la estrategia",
        ))),
    }
}

/// Verifica si el factor de replicación es un número
///
/// # Parámetros
///
/// * `map` - Mapa de la estrategia de replicación
///
/// # Retorna
///
/// Ok(i32) Si el factor de replicación es un número,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn check_ss_map(map: HashMap<String, String>) -> Result<i32, ErrorCQL> {
    return match map.get("replication_factor") {
        Some(value) => match value.parse::<i32>() {
            Ok(r) => Ok(r),
            Err(_) => Err(ErrorCQL::InvalidKeyspace(String::from(
                "El factor de replicación no es un número",
            ))),
        },
        None => Err(ErrorCQL::InvalidSyntax(String::from(
            "No se especificó el factor de replicación",
        ))),
    };
}

/// TODO
pub fn check_nts_map(_map: HashMap<String, String>) -> Result<Vec<i32>, ErrorCQL> {
    // todo!()
    Ok(vec![3])
}

/// Crea un nuevo keyspace
///
/// Se crea un nuevo keyspace con la estrategia de replicación especificada, creando un directorio dentro del
/// directorio de almacenamiento con un archivo de metadata con toda la información necesaria. Es en este directorio
/// donde se almacenarán las tablas del keyspace.
///
/// # Parámetros
///
/// * `class` - Clase de la estrategia de replicación
/// * `name` - Nombre del keyspace
/// * `data_folder` - ID del nodo
///
/// # Retorna
///
/// Ok(()) Si se puede crear el keyspace correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn new_keyspace(class: Class, name: &str, data_folder: &Path) -> Result<(), ErrorCQL> {
    let mut path = data_folder.to_path_buf();
    path.push(name);
    std::fs::create_dir_all(&path)
        .map_err(|_| ErrorCQL::GenericError(String::from("Error al crear el keyspace")))?;
    path.push("metadata");
    path.set_extension("csv");
    match class {
        Class::SimpleStrategy(r) => {
            std::fs::write(path, format!("SimpleStrategy,{}", r)).map_err(|_| {
                ErrorCQL::GenericError(String::from("Error al crear el archivo de metadata"))
            })
        }
        Class::NetworkTopologyStrategy(r) => {
            std::fs::write(path, format!("NetworkTopologyStrategy,{:?}", r)).map_err(|_| {
                ErrorCQL::GenericError(String::from("Error al crear el archivo de metadata"))
            })
        }
    }
}

/// Modifica un keyspace
///
/// Modifica la estrategia de replicación de un keyspace
///
/// # Parámetros
///
/// * `class` - Clase de la nueva estrategia de replicación
/// * `name` - Nombre del keyspace
/// * `session_keyspace` - Keyspace seteado en la sesión
/// * `data_folder` - ID del nodo
///
/// # Retorna
///
/// Ok(()) Si se puede modificar el keyspace correctamente,
/// Err(ErrorCQL) Si se produce un error en el manejo de archivos
pub fn modify_keyspace(
    class: Class,
    name: &str,
    session_keyspace: &mut Option<Keyspace>,
    data_folder: &Path,
) -> Result<(), ErrorCQL> {
    let mut path = data_folder.to_path_buf();
    path.push(name);
    path.push("metadata");
    path.set_extension("csv");
    if path.exists() {
        std::fs::remove_file(&path).map_err(|_| {
            ErrorCQL::GenericError(String::from("Error al eliminar el archivo de metadata"))
        })?;
    }
    match class {
        Class::SimpleStrategy(r) => {
            std::fs::write(&path, format!("SimpleStrategy,{}", r)).map_err(|_| {
                ErrorCQL::GenericError(String::from("Error al modificar el archivo de metadata"))
            })?;
            if let Some(ks) = session_keyspace {
                ks.rf = r;
            }
            Ok(())
        }
        Class::NetworkTopologyStrategy(r) => {
            std::fs::write(path, format!("NetworkTopologyStrategy,{:?}", r)).map_err(|_| {
                ErrorCQL::GenericError(String::from("Error al crear el archivo de metadata"))
            })
        }
    }
}

/// Verifica si un keyspace existe
pub fn exists(name: &str, data_folder: &Path) -> bool {
    let mut path = data_folder.to_path_buf();
    path.push(name);
    path.exists() && path.is_dir()
}

/// Elimina un keyspace
///
/// Elimina un keyspace y todo su contenido, incluyendo las tablas que puede contener
///
/// # Parámetros
///
/// * `name` - Nombre del keyspace
/// * `data_folder` - ID del nodo
///
/// # Retorna
///
/// Ok(()) Si se puede eliminar el keyspace correctamente,
/// Err(ErrorCQL) Si no se puede remover el keyspace
pub fn delete_keyspace(name: &str, data_folder: &Path) -> Result<(), ErrorCQL> {
    let mut path = data_folder.to_path_buf();
    path.push(name);
    std::fs::remove_dir_all(path)
        .map_err(|_| ErrorCQL::GenericError(String::from("Error al eliminar el keyspace")))
}

/// Recuperación de replication factor
///
/// Se recupera el replication factor del keyspace indicado
///
/// # Parámetros
///
/// * `keyspace` - Nombre del keyspace
/// * `data_folder` - ID del nodo
///
/// # Retorna
///
/// Ok(i32) con el replication factor de la keyspace correspondiente,
/// Err(ErrorCQL) si no se puede obtener
pub fn get_replication_factor(keyspace: &String, data_folder: &Path) -> Result<i32, ErrorCQL> {
    let mut path = data_folder.to_path_buf();
    path.push(keyspace);
    path.push("metadata");
    path.set_extension("csv");
    let file = open_read_file(&path)?;
    let reader = BufReader::new(file);
    let mut lines = reader.lines();
    return match lines.next() {
        Some(Ok(l)) => {
            let col = l.split(",").map(|s| s.to_string()).collect::<Vec<String>>();
            match col.get(1) {
                Some(i) => match i.parse::<i32>() {
                    Ok(rf) => Ok(rf),
                    Err(_) => Err(ErrorCQL::GenericError(String::from(
                        "Error al recuperar la metadata del keyspace",
                    ))),
                },
                None => Err(ErrorCQL::GenericError(String::from(
                    "Error al recuperar la metadata del keyspace",
                ))),
            }
        }
        _ => Err(ErrorCQL::GenericError(String::from(
            "Error al recuperar la metadata del keyspace",
        ))),
    };
}
