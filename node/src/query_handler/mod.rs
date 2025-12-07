use std::path::{Path, PathBuf};

use crate::classes::{log, log_err};
use commands::process::{
    process_instruction, process_instruction_as_coordinator, process_recovery, process_repair,
};
use global_enums::{
    columns::TableData, consistency::Consistency, coordinator::CoordinatorResult, errors::ErrorCQL,
    Keyspace,
};
use native_protocol::{errors::ErrorCode, Frame, FrameBuilder};

pub mod commands;
pub mod functions;
pub mod global_enums;

/// Estructura que maneja las consultas CQL
///  
/// Esta estructura se encarga de manejar las consultas CQL que se ingresan al sistema
///
/// # Atributos
///
/// * `query` - Consulta CQL ingresada por el usuario
/// * `using_keyspace` - Keyspace seteado en la consulta
/// * `last_used_keyspace` - Último keyspace usado. Este puede ser el seteado en la consulta o el explícito
/// * `data_folder` - Ruta a la carpeta que contiene los datos del nodo
/// * `consistency` - Consistencia definida para la consulta
///
/// # Métodos
///
/// * `new` - Constructor de la estructura
/// * `set_query` - Setea la consulta en la estructura
/// * `set_session_keyspace` - Setea el keyspace en la estructura
/// * `get_rf` - Retorna el factor de replicación del keyspace
/// * `get_keyspace` - Retorna el nombre del último keyspace usado
/// * `get_session_keyspace` - Retorna el nombre del keyspace seteado en la sesión
/// * `get_consistency` - Retorna la consistencia definida para la consulta
/// * `handle_query_as_coordinator` - Procesa la consulta como coordinador
/// * `handle_query` - Procesa la consulta
pub struct QueryHandler {
    query: String,
    using_keyspace: Option<Keyspace>,
    last_used_keyspace: Option<Keyspace>,
    data_folder: PathBuf,
    consistency: Consistency,
    superuser: bool,
    timestamp: i64,
}

impl QueryHandler {
    /// Constructor de la estructura
    ///
    /// # Parámetros
    ///
    /// * `data_folder` - Ruta a la carpeta que contiene los datos del nodo
    pub fn new(data_folder: PathBuf) -> QueryHandler {
        QueryHandler {
            query: String::new(),
            using_keyspace: None,
            last_used_keyspace: None,
            data_folder,
            consistency: Consistency::One,
            superuser: true,
            timestamp: 0,
        }
    }

    /// Setea la consulta en la estructura
    pub fn set_query(&mut self, query: String) {
        self.query = query;
    }

    /// Setea un keyspace de sesión en la estructura
    pub fn set_session_keyspace(&mut self, ks: Option<Keyspace>) {
        self.using_keyspace = ks;
    }

    /// Setea los permisos de superusuario
    pub fn set_permissions(&mut self, superuser: bool) {
        self.superuser = superuser;
    }

    pub fn set_timestamp(&mut self, timestamp: i64) {
        self.timestamp = timestamp;
    }

    /// Retorna el factor de replicación del keyspace usado por última vez
    pub fn get_rf(&self) -> i32 {
        if let Some(ref ks) = self.last_used_keyspace {
            return ks.rf;
        }
        1
    }

    /// Retorna el nombre del del keyspace usado por última vez
    pub fn get_keyspace(&self) -> Option<&str> {
        if let Some(ref ks) = self.last_used_keyspace {
            return Some(ks.name.as_str());
        }
        None
    }

    /// Retorna el nombre del keyspace seteado en la sesión
    pub fn get_session_keyspace(&self) -> Option<&str> {
        if let Some(ref ks) = self.using_keyspace {
            return Some(ks.name.as_str());
        }
        None
    }

    /// Retorna la consistencia definida para la consulta
    pub fn get_consistency(&mut self) -> i32 {
        let consistency = self.consistency.clone();
        self.consistency = Consistency::One;
        if let Some(ref ks) = self.using_keyspace {
            match consistency {
                Consistency::One => return 1,
                Consistency::Two => return 2,
                Consistency::Three => return 3,
                Consistency::Quorum => return ks.rf / 2 + 1,
                Consistency::All => return ks.rf,
                _ => return 1,
            }
        };
        1
    }

    /// Procesa la consulta como coordinador
    ///
    /// # Retorna
    ///
    /// * `Ok(CoordinatorResult)` Si la función se ejecuta correctamente
    /// * `Err(Frame)` Si ocurre un error en la ejecución de la función
    pub fn handle_query_as_coordinator(&mut self) -> Result<CoordinatorResult, Frame> {
        log(
            format!("Ejecutando query '{}' como coordinador", self.query).as_str(),
            &self.data_folder,
        );
        process_instruction_as_coordinator(
            &self.query,
            &mut self.using_keyspace,
            &mut self.last_used_keyspace,
            &mut self.consistency,
            &self.data_folder,
            &self.superuser,
        )
        .map_err(|e| assign_error(e, &self.data_folder))
    }

    /// Procesa la consulta
    ///
    /// # Retorna
    ///
    /// Ok(Frame) Si la función se ejecuta correctamente,
    /// Err(Frame) Si ocurre un error en la ejecución de la función
    pub fn handle_query(&mut self) -> Result<Frame, Frame> {
        log(
            format!("Ejecutando query '{}'", self.query).as_str(),
            &self.data_folder,
        );
        process_instruction(
            &self.query,
            &mut self.using_keyspace,
            &mut self.consistency,
            &self.data_folder,
            &self.superuser,
            &self.timestamp,
        )
        .map_err(|e| assign_error(e, &self.data_folder))
    }

    pub fn get_partition(&self) -> Result<TableData, Frame> {
        process_recovery(
            &self.query,
            &self.using_keyspace,
            &self.data_folder,
            &self.superuser,
        )
        .map_err(|e| assign_error(e, &self.data_folder))
    }

    pub fn repair_partition(partition: TableData, data_path: &Path) -> Result<(), Frame> {
        process_repair(partition).map_err(|e| assign_error(e, data_path))
    }
}

fn assign_error(e: ErrorCQL, data_path: &Path) -> Frame {
    log_err(e.message().as_str(), data_path);
    match e {
        ErrorCQL::GenericError(info) => FrameBuilder::default()
            .error_builder(ErrorCode::Server, info.as_str())
            .build(),
        ErrorCQL::AlreadyExists(info, keyspace, table) => FrameBuilder::default()
            .error_builder(ErrorCode::AlreadyExists { keyspace, table }, info.as_str())
            .build(),
        ErrorCQL::InvalidSyntax(info) => FrameBuilder::default()
            .error_builder(ErrorCode::Syntax, info.as_str())
            .build(),
        ErrorCQL::InvalidColumn(info)
        | ErrorCQL::InvalidKeyspace(info)
        | ErrorCQL::InvalidTable(info) => FrameBuilder::default()
            .error_builder(ErrorCode::Invalid, info.as_str())
            .build(),
        ErrorCQL::Unauthorized(info) => FrameBuilder::default()
            .error_builder(ErrorCode::Unauthorized, info.as_str())
            .build(),
    }
}
