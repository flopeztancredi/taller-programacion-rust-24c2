use crate::query_handler::functions::files::open_read_file;
use crate::query_handler::global_enums::columns::ColType;
use crate::query_handler::global_enums::columns::ColumnData;
use crate::query_handler::global_enums::errors::ErrorCQL;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

/// Obtención de metadata
///
/// Esta función obtiene la metadata de una tabla, dispuesta de la siguiente manera:
///
/// * Primero aparecen las columnas que son parte de la clave de partición
/// * Luego aparecen las columnas que son parte de la clave de clustering
/// * Finalmente aparecen las columnas regulares
///
/// # Parámetros
///
/// * `path` - Ruta del directorio de la tabla
///
/// # Retorna
///
/// Ok(Vec<Vec<String>>) con la metadata de la tabla si se puede obtener correctamente,
/// Err(ErrorCQL) en caso contrario
pub fn get_metadata(path: &mut PathBuf) -> Result<Vec<ColumnData>, ErrorCQL> {
    path.push("metadata");
    path.set_extension("csv");
    let file = open_read_file(path)?;
    let reader = BufReader::new(file);
    let lines = reader.lines();
    let mut metadata = Vec::new();
    for line in lines {
        match line {
            Ok(l) => {
                let col: Vec<String> = l.split(",").map(|s| s.to_string()).collect();
                metadata.push(col);
            }
            Err(_) => {
                return Err(ErrorCQL::GenericError(String::from(
                    "No se pudo leer la metadada de la tabla",
                )))
            }
        }
    }
    path.pop();
    path.set_extension("");
    Ok(analyze_metadata(&mut metadata))
}

fn analyze_metadata(metadata: &mut Vec<Vec<String>>) -> Vec<ColumnData> {
    let mut columns = Vec::with_capacity(metadata.len() - 2);
    let pk = match metadata.first() {
        Some(pk) => pk.to_vec(),
        None => return columns,
    };
    metadata.remove(0);
    let cc = match metadata.first() {
        Some(cc) => cc.to_vec(),
        None => return columns,
    };
    metadata.remove(0);
    retrieve_column_data(&mut columns, ColType::PartitionKey, &pk, metadata);
    retrieve_column_data(&mut columns, ColType::ClusteringColumn, &cc, metadata);
    for (i, col_info) in metadata.iter().enumerate() {
        let mut found = false;
        for c in &columns {
            if c.name == col_info[0] {
                found = true;
            }
        }
        if !found {
            columns.push(ColumnData {
                name: col_info[0].to_string(),
                col_type: ColType::Regular,
                data_type: col_info[1].to_string(),
                index: i,
            });
        }
    }
    columns
}

fn retrieve_column_data(
    columns: &mut Vec<ColumnData>,
    type_of_column: ColType,
    analyzing_cols: &Vec<String>,
    metadata: &[Vec<String>],
) {
    for c in analyzing_cols {
        for (i, col_info) in metadata.iter().enumerate() {
            if *c == col_info[0] {
                columns.push(ColumnData {
                    name: c.to_string(),
                    col_type: type_of_column.clone(),
                    data_type: col_info[1].to_string(),
                    index: i,
                })
            }
        }
    }
}

/// Obtención de información de columnas a insertar
///
/// Esta función obtiene la información de las columnas a insertar en una tabla
///
/// # Parámetros
///
/// * `insert_columns` - Columnas a insertar
/// * `columns` - Columnas de la tabla con su metadata
///
/// # Retorna
///
/// Ok(Vec<ColumnData>) con la información de las columnas a insertar si se puede obtener correctamente,
/// Err(ErrorCQL) en caso contrario
pub fn get_insert_columns_info(
    insert_columns: &Vec<String>,
    columns: &[ColumnData],
) -> Result<Vec<ColumnData>, ErrorCQL> {
    let mut insert_columns_info = Vec::new();
    for col in insert_columns {
        let c = match columns.iter().find(|&x| x.name == *col) {
            Some(c) => c.clone(),
            None => {
                return Err(ErrorCQL::InvalidColumn(format!(
                    "La columna '{}' no existe en la tabla",
                    col
                )))
            }
        };
        insert_columns_info.push(c);
    }
    Ok(insert_columns_info)
}
