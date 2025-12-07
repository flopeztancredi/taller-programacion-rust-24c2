use std::path::{Path, PathBuf};

use native_protocol::Frame;

use crate::query_handler::commands::{
    alter::alter, cdelete::cdelete, cinsert::cinsert, consistency::consistency as set_consistency,
    create::create, cselect::cselect, cupdate::cupdate, delete::delete, drop::drop, insert::insert,
    select::select, update::update, use_keyspace::use_keyspace,
};
use crate::query_handler::functions::recovery::{recovery, repair};
use crate::query_handler::global_enums::{
    columns::TableData, command::CommandCQL, consistency::Consistency,
    coordinator::CoordinatorResult, errors::ErrorCQL, Keyspace,
};

const FIRST: usize = 0;

pub(crate) fn clean_instruction(instruction: &str) -> Vec<String> {
    let cleaned_instruction = instruction
        .replace("\n", " ")
        .replace(",", " , ")
        .replace("(", "( ")
        .replace(")", " )")
        .replace("'", " ' ")
        .replace("=", " = ")
        .replace(":", " : ")
        .replace(";", "");

    let cleaned: Vec<String> = cleaned_instruction
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();

    cleaned
}

/// Procesa la instrucción CQL ingresada por el usuario
///
/// # Parámetros
///
/// * `arg` - Instrucción CQL ingresada por el usuario
/// * `keyspace` - Keyspace seteado en la sesión
/// * `consistency` - Consistencia de la instrucción
/// * `data_folder` - Identificador del nodo
/// * `superuser` - Booleano de permisos
/// * `timestamp` - Timestamp de
///
/// # Retorna
///
/// Ok(Frame) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn process_instruction(
    arg: &str,
    keyspace: &mut Option<Keyspace>,
    consistency: &mut Consistency,
    data_folder: &PathBuf,
    superuser: &bool,
    timestamp: &i64,
) -> Result<Frame, ErrorCQL> {
    let mut query = clean_instruction(arg);
    if query.is_empty() {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "No se especifico una instrucción",
        )));
    }
    let inst = CommandCQL::new(query.remove(FIRST).as_str());

    match inst {
        CommandCQL::Consistency => set_consistency(&mut query, consistency),
        CommandCQL::Select => select(&mut query, keyspace, data_folder, *superuser),
        CommandCQL::Insert => insert(&mut query, keyspace, data_folder, *superuser, *timestamp),
        CommandCQL::Update => update(&mut query, keyspace, data_folder, *superuser, *timestamp),
        CommandCQL::Delete => delete(&mut query, keyspace, data_folder, *superuser, *timestamp),
        CommandCQL::Create => {
            if *superuser {
                create(&mut query, keyspace, data_folder)
            } else {
                Err(ErrorCQL::Unauthorized(format!(
                    "No tiene permisos para ejecutar el comando {:?}",
                    inst
                )))
            }
        }
        CommandCQL::Use => use_keyspace(&mut query, keyspace, data_folder, *superuser),
        CommandCQL::Alter => {
            if *superuser {
                alter(&mut query, keyspace, data_folder)
            } else {
                Err(ErrorCQL::Unauthorized(format!(
                    "No tiene permisos para ejecutar el comando {:?}",
                    inst
                )))
            }
        }
        CommandCQL::Drop => {
            if *superuser {
                drop(&mut query, keyspace, data_folder)
            } else {
                Err(ErrorCQL::Unauthorized(format!(
                    "No tiene permisos para ejecutar el comando {:?}",
                    inst
                )))
            }
        }
        _ => Err(ErrorCQL::InvalidSyntax(String::from(
            "Instrucción no válida",
        ))),
    }
}

/// Procesa la instrucción CQL ingresada por el usuario como coordinador
///
/// # Parámetros
///
/// * `arg` - Instrucción CQL ingresada por el usuario
/// * `keyspace` - Keyspace seteado en la sesión
/// * `last_used_keyspace` - Keyspace usado en la última consulta. Puede ser el mismo de la sesión o uno explícito
/// * `consistency` - Consistencia de la instrucción
/// * `data_folder` - Identificador del nodo
/// * `superuser` - Booleano de permisos
///
/// # Retorna
///
/// Ok(CoordinatorResult) Si la función se ejecuta correctamente. Este puede contener un vector de vectores de strings con las llaves primarias de las particiones o un mensaje de éxito
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn process_instruction_as_coordinator(
    arg: &str,
    keyspace: &mut Option<Keyspace>,
    last_used_keyspace: &mut Option<Keyspace>,
    consistency: &mut Consistency,
    data_folder: &PathBuf,
    superuser: &bool,
) -> Result<CoordinatorResult, ErrorCQL> {
    let mut query = clean_instruction(arg);
    if query.is_empty() {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "No se especifico una instrucción",
        )));
    }
    let inst = CommandCQL::new(query.remove(FIRST).as_str());

    match inst {
        CommandCQL::Consistency => {
            set_consistency(&mut query, consistency).map(|_| CoordinatorResult::Use)
        }
        CommandCQL::Select => cselect(
            &mut query,
            keyspace,
            last_used_keyspace,
            data_folder,
            *superuser,
        )
        .map(CoordinatorResult::PartitionKeys),
        CommandCQL::Insert => cinsert(
            &mut query,
            keyspace,
            last_used_keyspace,
            data_folder,
            *superuser,
        )
        .map(CoordinatorResult::PartitionKeys),
        CommandCQL::Update => cupdate(
            &mut query,
            keyspace,
            last_used_keyspace,
            data_folder,
            *superuser,
        )
        .map(CoordinatorResult::PartitionKeys),
        CommandCQL::Delete => cdelete(
            &mut query,
            keyspace,
            last_used_keyspace,
            data_folder,
            *superuser,
        )
        .map(CoordinatorResult::PartitionKeys),
        CommandCQL::Create => {
            if *superuser {
                create(&mut query, keyspace, data_folder).map(CoordinatorResult::SchemaChange)
            } else {
                Err(ErrorCQL::Unauthorized(format!(
                    "No tiene permisos para ejecutar el comando {:?}",
                    inst
                )))
            }
        }
        CommandCQL::Use => use_keyspace(&mut query, keyspace, data_folder, *superuser)
            .map(|_| CoordinatorResult::Use),
        CommandCQL::Alter => {
            if *superuser {
                alter(&mut query, keyspace, data_folder).map(CoordinatorResult::SchemaChange)
            } else {
                Err(ErrorCQL::Unauthorized(format!(
                    "No tiene permisos para ejecutar el comando {:?}",
                    inst
                )))
            }
        }
        CommandCQL::Drop => {
            if *superuser {
                drop(&mut query, keyspace, data_folder).map(CoordinatorResult::SchemaChange)
            } else {
                Err(ErrorCQL::Unauthorized(format!(
                    "No tiene permisos para ejecutar el comando {:?}",
                    inst
                )))
            }
        }
        _ => Err(ErrorCQL::InvalidSyntax(String::from(
            "Instrucción no válida",
        ))),
    }
}

/// Procesa recuperación de información para Read Repair
///
/// # Parámetros
///
/// * `arg` - Instrucción CQL ingresada por el usuario en la cual se basa la reparación
/// * `keyspace` - Keyspace seteado en la sesión
/// * `data_folder` - Identificador del nodo
/// * `superuser` - Booleano de permisos
///
/// # Retorna
/// Ok(TableData) con la tabla completa que debe ser reparada,
/// Err(ErrorCQL) Si ocurre un error durante la ejecución de la función
pub fn process_recovery(
    arg: &str,
    keyspace: &Option<Keyspace>,
    data_folder: &Path,
    superuser: &bool,
) -> Result<TableData, ErrorCQL> {
    let mut query = clean_instruction(arg);
    if query.is_empty() {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "Error en la recuperación de valores",
        )));
    }
    query.remove(0);
    recovery(&mut query, keyspace, data_folder, *superuser)
}

/// Reparación de la tabla
///
/// # Parámetros
///
/// * `table` - TableData con la tabla reparada
///
/// # Retorna
///
/// Ok(()) Si la tabla se almacenó correctamente,
/// Err(ErrorCQL) Si ocurre un error durante la ejecución de la función
pub fn process_repair(table: TableData) -> Result<(), ErrorCQL> {
    repair(table.get_path(), table.get_data())
}
