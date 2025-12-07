use super::condition::Evaluator;
use crate::query_handler::functions::files::open_read_file;
use crate::query_handler::global_enums::columns::{ColumnData, Line};
use crate::query_handler::global_enums::errors::ErrorCQL;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

fn get_indexes_to_show(
    columns: Vec<String>,
    full_columns: &[ColumnData],
) -> Result<Vec<usize>, ErrorCQL> {
    let mut indexes_to_show = Vec::new();
    for col in columns {
        let index = match full_columns.iter().find(|x| *x.name == col) {
            Some(c) => c.index,
            None => {
                return Err(ErrorCQL::InvalidColumn(String::from(
                    "Las columnas a mostrar son inválidas",
                )))
            }
        };
        indexes_to_show.push(index)
    }
    Ok(indexes_to_show)
}

/// Seleción de filas
///
/// Selecciona las filas de un archivo CSV en base a un conjunto de condiciones
///
/// # Parámetros
///
/// * `columns` - Vector de strings que contiene los nombres de las columnas a mostrar
/// * `metadata` - Vector de ColumnData que contiene la metadata de las columnas de la tabla
/// * `path` - Ruta del directorio de la tabla
/// * `show_all_columns` - Booleano que indica si se deben mostrar todas las columnas
/// * `condition` - Vector de evaluadores que contiene las condiciones a cumplir
/// * `partition_keys` - Vector de tuplas que contiene las llaves primarias de la tabla, con su información
///
/// # Retorna
///
/// Ok(Vec<Vec<String>>) Con las filas seleccionadas si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn select_rows(
    columns: Vec<String>,
    metadata: &[ColumnData],
    path: &mut PathBuf,
    show_all_columns: bool,
    condition: &[Evaluator],
    partition_keys: &[(String, ColumnData)],
) -> Result<Vec<Vec<String>>, ErrorCQL> {
    let mut rows_selected = Vec::new();
    let indexes_to_show = if show_all_columns {
        Vec::new()
    } else {
        get_indexes_to_show(columns, metadata)?
    };

    let pk_file = partition_keys
        .iter()
        .map(|(pk, _)| pk.to_string())
        .collect::<Vec<String>>()
        .join("_");
    path.push(pk_file);
    path.set_extension("csv");
    let rows = select_rows_in_file(path, show_all_columns, condition, &indexes_to_show)?;
    rows_selected.extend(rows);
    path.pop();
    Ok(rows_selected)
}

fn select_rows_in_file(
    path: &PathBuf,
    show_all_columns: bool,
    condition: &[Evaluator],
    indexes_to_show: &[usize],
) -> Result<Vec<Vec<String>>, ErrorCQL> {
    let file = match open_read_file(path) {
        Ok(f) => f,
        Err(_) => return Ok(Vec::new()),
    };
    let mut content = Vec::new();
    let reader = BufReader::new(file);
    let lines = reader.lines();

    for line in lines {
        match line {
            Ok(l) => {
                let file_line = serde_json::from_str::<Line>(&l).map_err(|_| {
                    ErrorCQL::GenericError(format!("Error al leer el archivo {:?}", path))
                })?;
                if file_line.is_dead() {
                    continue;
                }
                let values = file_line.get_values();
                if condition.iter().all(|x| x(&values)) {
                    let ordered_row = if show_all_columns {
                        values
                    } else {
                        indexes_to_show.iter().map(|i| values[*i].clone()).collect()
                    };
                    content.push(ordered_row)
                }
            }
            Err(_) => break,
        }
    }
    Ok(content)
}
