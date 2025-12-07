use crate::query_handler::{
    functions::tables::define_keyspace,
    global_enums::{
        columns::{ColType, ColumnData, Line, TableData},
        command::CommandCQL,
        errors::ErrorCQL,
        Keyspace, LITERAL, PAR,
    },
};
use std::path::Path;
use std::{
    io::{BufRead, BufReader},
    path::PathBuf,
};

use super::{
    condition::where_clause,
    extract::{get_input, get_single_value, InputType},
    files::{get_table_path, open_read_file, write_line_in_table},
    metadata::get_metadata,
    syntax::{is_all_columns, ok_command, ok_ending},
};

/// Recuperación de la tabla
///
/// Recibiendo la consulta que se realizó que genero problemas, esta función recupera la tabla completa de la partición para repararla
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
/// Ok(TableData) con la información completa de la partición,
/// Err(ErrorCQL) Si falla la ejecución de la función
pub fn recovery(
    query: &mut Vec<String>,
    keyspace: &Option<Keyspace>,
    data_folder: &Path,
    superuser: bool,
) -> Result<TableData, ErrorCQL> {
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

    let (_, partition_keys) = where_clause(query, &mut metadata, false)?;

    ok_ending(query)?;

    let lines_in_file = get_lines(&mut path, &partition_keys)?;
    Ok(generate_table_data(path, &metadata, lines_in_file, columns))
}

fn get_lines(
    path: &mut PathBuf,
    partition_keys: &[(String, ColumnData)],
) -> Result<Vec<Line>, ErrorCQL> {
    path.push(
        partition_keys
            .iter()
            .map(|v| v.0.clone())
            .collect::<Vec<String>>()
            .join("_"),
    );
    path.set_extension("csv");
    let file = open_read_file(path)?;
    let reader = BufReader::new(file);
    let lines = reader.lines();
    let mut lines_in_file = Vec::new();
    for line in lines {
        match line {
            Ok(l) => {
                let file_line = serde_json::from_str::<Line>(&l).map_err(|_| {
                    ErrorCQL::GenericError(String::from("Error al leer el archivo"))
                })?;
                lines_in_file.push(file_line);
            }
            Err(_) => break,
        }
    }
    Ok(lines_in_file)
}

fn generate_table_data(
    path: PathBuf,
    metadata: &Vec<ColumnData>,
    lines_in_file: Vec<Line>,
    columns: Vec<String>,
) -> TableData {
    let path_str = path.to_str().unwrap().to_string();
    let (mut primary_indexes, mut clustering_columns) = (Vec::new(), Vec::new());
    for m in metadata {
        if m.col_type == ColType::PartitionKey {
            primary_indexes.push(m.index);
        } else if m.col_type == ColType::ClusteringColumn {
            primary_indexes.push(m.index);
            clustering_columns.push(m.index);
        }
    }
    let indexes = if columns.is_empty() {
        (0..metadata.len()).collect()
    } else {
        columns
            .iter()
            .map(|c| {
                metadata
                    .iter()
                    .find(|m| m.name == *c)
                    .map(|m| m.index)
                    .unwrap()
            })
            .collect()
    };
    TableData::new(
        lines_in_file,
        path_str,
        primary_indexes,
        clustering_columns,
        indexes,
    )
}

/// Reparación de la partición
///
/// Actualiza el archivo correspondiente a la partición luego del Read Repair.
///
/// # Parámetros
///
/// * `path` - Ruta de la partición a reparar
/// * `new_lines` - Vector de líneas que conforman el arreglo de la partición
///
/// # Retorna
///
/// Ok(TableData) con la información completa de la partición,
/// Err(ErrorCQL) Si falla la ejecución de la función
pub fn repair(path: String, new_lines: Vec<Line>) -> Result<(), ErrorCQL> {
    let pathbuf = PathBuf::from(path);
    std::fs::remove_file(&pathbuf).map_err(|_| {
        ErrorCQL::GenericError(String::from(
            "Error durante la reparación de la información",
        ))
    })?;
    std::fs::File::create(&pathbuf).map_err(|_| {
        ErrorCQL::GenericError(String::from(
            "Error durante la reparación de la información",
        ))
    })?;
    for line in new_lines {
        write_line_in_table(&pathbuf, line)?;
    }
    Ok(())
}
