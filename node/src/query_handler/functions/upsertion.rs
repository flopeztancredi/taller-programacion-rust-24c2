use crate::query_handler::functions::bools::UpsertBools;
use crate::query_handler::functions::condition::Evaluator;
use crate::query_handler::functions::files::{
    aux_file, clean_files, open_read_file, write_line_in_table,
};
use crate::query_handler::functions::type_validation::is_numeric_type;
use crate::query_handler::global_enums::columns::{ColType, ColumnData, Line, Row};
use crate::query_handler::global_enums::errors::ErrorCQL;
use std::fs::remove_file;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

/// Enumeración para comparar valores
///
/// Esta enumeración se utiliza para devolver el resultado de comparar valores de una fila con los valores a insertar
pub enum CompareUpsert {
    FirstNewValue,
    FirstOldValue,
    Equal,
}

/// Enumeración para la inserción de valores
///
/// Esta enumeración se utiliza para determinar si se inserta o actualiza un valor. Si se inserta, su booleano indica si hay que actualizar los valores si ya existen (false) o no (true).
/// Si se actualiza, el vector de evaluadores indica las condiciones para actualizar, y el booleano indica si se inserta un nuevo valor si no se actualiza (false) o solo se actualiza (true).
pub enum Upsert {
    Insert(bool),
    Update(Vec<Evaluator>, bool),
}

/// Actualiza valores en un archivo
///
/// Esta función actualiza valores en un archivo según las condiciones y valores a actualizar especificados
///
/// # Parámetros
///
/// * `update_values` - Vector de tuplas que contiene las claves de partición y los nuevos valores a actualizar
/// * `metadata` - Vector de ColumnData que contiene los metadatos de las columnas
/// * `path` - PathBuf que representa la ruta del directorio que continee las tablas a actualizar
/// * `update` - Enum Upsert que indica si se inserta o actualiza un valor. Este valor debe venir como Upsert::Update
///
/// # Retorna
///
/// Ok(()) si se actualizan correctamente los valores en los archivos correspondientes,
/// Err(ErrorCQL) si falla la ejecución de la función. Esto puede ocurrir por errores en la escritura y manejo de archivos, o por errores en la sintaxis de la consulta
pub fn update_in_file(
    update_values: &(Vec<String>, Row),
    metadata: &Vec<ColumnData>,
    path: &mut PathBuf,
    update: Upsert,
) -> Result<(), ErrorCQL> {
    let (pk, new_values) = update_values;
    path.push(pk.join("_"));
    path.set_extension("csv");
    upsert_ordered(path, new_values, metadata, &update)?;
    path.pop();
    Ok(())
}

/// 'Upserción' ordenada de un nuevo valor
///
/// Esta función inserta o actualiza (según corresponda) un valor en la tabla de forma ordenada según las columnas de clustering y la clave primaria, verificando
/// las acciones y manejo de errores correspondientes tanto para la inserción como para la actualización de valores.
///
/// # Parámetros
///
/// * `path` - PathBuf que representa la ruta del archivo a reescribir
/// * `new_values` - Row que indica los nuevos valores a insertar
/// * `metadata` - Vector de ColumnData que contiene los metadatos de las columnas
/// * `upsert` - Enum Upsert que indica si se inserta o actualiza un valor
///
/// # Retorna
///
/// Ok(()) si se puede reescribir correctamente,
/// Err(ErrorCQL::GenericError) en caso contrario, principalmente por la escritura y manejo de archivos
pub fn upsert_ordered(
    path: &PathBuf,
    new_values: &Row,
    metadata: &Vec<ColumnData>,
    upsert: &Upsert,
) -> Result<(), ErrorCQL> {
    let mut ubools = UpsertBools::new();
    let aux_path = aux_file(path)?;
    let file = match open_read_file(path) {
        Ok(f) => f,
        Err(_) => std::fs::File::create(path).map_err(|_| {
            ErrorCQL::GenericError(String::from("Error al crear el archivo de la tabla"))
        })?,
    };
    let reader = BufReader::new(&file);
    let lines = reader.lines();
    let mut count = 0;
    for line in lines {
        match line {
            Ok(l) => {
                count += 1;
                let table_line = serde_json::from_str::<Line>(&l).map_err(|_| {
                    ErrorCQL::GenericError(String::from("Error al leer el archivo"))
                })?;
                compare_and_upsert(
                    &table_line,
                    new_values,
                    metadata,
                    &aux_path,
                    &mut ubools,
                    upsert,
                )?;
            }
            Err(_) => break,
        }
    }
    if !ubools.inserted {
        match upsert {
            Upsert::Insert(_) => {
                let mut line = Line::from_row(new_values);
                line.abs_timestamps();
                write_line_in_table(&aux_path, line)?;
            }
            Upsert::Update(_, only_update) => {
                if !only_update && !ubools.updated {
                    if !can_be_written(new_values, metadata) {
                        if count == 0 {
                            drop(file);
                            remove_file(path).map_err(|_| {
                                ErrorCQL::GenericError(String::from("Error al eliminar el archivo"))
                            })?;
                            remove_file(&aux_path).map_err(|_| {
                                ErrorCQL::GenericError(String::from("Error al eliminar el archivo"))
                            })?;
                        }
                        return Err(ErrorCQL::InvalidSyntax(String::from("Los registros a actualizar no existen, y no se pueden insertar nuevos valores por la falta de una o más columnas de la clave primaria")));
                    }
                    let mut line = Line::from_row(new_values);
                    line.abs_timestamps();
                    write_line_in_table(&aux_path, line)?;
                }
            }
        }
    }
    clean_files(path, aux_path)
}

fn can_be_written(row: &Row, metadata: &[ColumnData]) -> bool {
    for col in metadata {
        let (_, ref cell) = row[col.index];
        if col.col_type != ColType::Regular && cell.value.is_none() {
            return false;
        }
    }
    true
}

fn compare_and_upsert(
    line: &Line,
    new_values: &Row,
    metadata: &Vec<ColumnData>,
    aux_path: &PathBuf,
    ubools: &mut UpsertBools,
    upsert: &Upsert,
) -> Result<(), ErrorCQL> {
    if let Upsert::Update(conditions, _) = upsert {
        if conditions.iter().all(|x| x(&line.get_values())) {
            ubools.updated = true;
            return update_values(aux_path, new_values, line);
        } else if ubools.updated {
            return write_line_in_table(aux_path, line.clone());
        }
    };

    match compare_by_cc(line, new_values, metadata)? {
        CompareUpsert::FirstNewValue => {
            if let Upsert::Update(_, only_update) = upsert {
                if !only_update {
                    write_line_in_table(aux_path, Line::from_row(new_values))?;
                    ubools.inserted = true;
                }
            } else if !ubools.inserted {
                write_line_in_table(aux_path, Line::from_row(new_values))?;
                ubools.inserted = true;
            }
            write_line_in_table(aux_path, line.clone())?;
        }
        CompareUpsert::FirstOldValue => {
            write_line_in_table(aux_path, line.clone())?;
        }
        CompareUpsert::Equal => {
            if let Upsert::Insert(dont_update_if_exists) = upsert {
                if *dont_update_if_exists && !line.is_dead() {
                    write_line_in_table(aux_path, line.clone())?;
                } else {
                    update_values(aux_path, new_values, line)?;
                    ubools.updated = true;
                }
            }
            ubools.inserted = true;
        }
    }
    Ok(())
}

fn compare_by_cc(
    col: &Line,
    new_values: &Row,
    metadata: &Vec<ColumnData>,
) -> Result<CompareUpsert, ErrorCQL> {
    for col_data in metadata {
        if col_data.col_type == ColType::ClusteringColumn {
            let new = match new_values.get(col_data.index) {
                Some((_, v)) => {
                    if v.value.is_none() {
                        return Ok(CompareUpsert::FirstNewValue);
                    }
                    v
                }
                _ => return Ok(CompareUpsert::FirstOldValue),
            };
            let (curr_val, _) =
                col.get_cell_values(col_data.index)
                    .ok_or(ErrorCQL::GenericError(String::from(
                        "Error al comparar valores",
                    )))?;
            if let Some(r) = compare(
                &new.value.clone().unwrap(),
                &curr_val.unwrap(),
                &col_data.data_type,
            ) {
                return Ok(r);
            }
        }
    }
    for col_data in metadata {
        if col_data.col_type == ColType::PartitionKey {
            let new = match new_values.get(col_data.index) {
                Some((_, v)) => {
                    if v.value.is_none() {
                        return Ok(CompareUpsert::FirstNewValue);
                    }
                    v
                }
                _ => return Ok(CompareUpsert::FirstNewValue),
            };
            let (curr_val, _) =
                col.get_cell_values(col_data.index)
                    .ok_or(ErrorCQL::GenericError(String::from(
                        "Error recuperando los datos de la tabla",
                    )))?;
            if new.value != curr_val {
                return Ok(CompareUpsert::FirstNewValue);
            }
        }
    }
    Ok(CompareUpsert::Equal)
}

fn compare(new: &str, current: &str, data_type: &str) -> Option<CompareUpsert> {
    if is_numeric_type(data_type) {
        let new_num = new.parse::<f64>().unwrap();
        let current_num = current.parse::<f64>().unwrap();
        if new_num < current_num {
            return Some(CompareUpsert::FirstNewValue);
        } else if new_num > current_num {
            return Some(CompareUpsert::FirstOldValue);
        }
    } else {
        match new.cmp(current) {
            std::cmp::Ordering::Less => return Some(CompareUpsert::FirstNewValue),
            std::cmp::Ordering::Greater => return Some(CompareUpsert::FirstOldValue),
            std::cmp::Ordering::Equal => {}
        }
    }
    None
}

fn update_values(aux_path: &PathBuf, new_values: &Row, old_values: &Line) -> Result<(), ErrorCQL> {
    if old_values.is_dead() {
        return Ok(());
    }
    let mut updated_values = Line::new();
    for (i, value) in new_values.iter().enumerate() {
        let (_, new) = value;
        let previous = old_values
            .get_cell(i)
            .ok_or(ErrorCQL::GenericError(String::from(
                "Error al actualizar valores",
            )))?;
        if new.timestamp >= previous.timestamp && new.value.is_some() {
            updated_values.add_cell(new.clone());
        } else {
            updated_values.add_cell(previous.clone());
        };
    }
    write_line_in_table(aux_path, updated_values)
}
