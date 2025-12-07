use super::condition::Evaluator;
use super::files::{aux_file, clean_files, open_read_file, write_line_in_table};
use crate::query_handler::global_enums::columns::Line;
use crate::query_handler::global_enums::errors::ErrorCQL;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

/// Borra registros
///
/// Esta función se encarga de borrar registros en una tabla, en base a una condición
///
/// # Parametros
///
/// * `partition_keys` - Vector de vectores de strings que contiene todas las combinaciones de las claves de particion ingresadas
/// * `path` - Ruta de la tabla
/// * `condition` - Vector de evaluadores que contiene las condiciones a cumplir para borrar un registro
///
/// # Retorna
///
/// Ok(()) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn delete_in_file(
    pk: &[String],
    path: &mut PathBuf,
    condition: Vec<Evaluator>,
    timestamp: i64,
) -> Result<(), ErrorCQL> {
    path.push(pk.join("_"));
    path.set_extension("csv");
    deletion(path, &condition, timestamp)?;
    path.pop();
    Ok(())
}

fn deletion(file_path: &PathBuf, condition: &[Evaluator], timestamp: i64) -> Result<(), ErrorCQL> {
    let file = match open_read_file(file_path) {
        Ok(f) => f,
        Err(_) => return Ok(()),
    };
    let aux_path = aux_file(file_path)?;
    let mut count = 0;
    let reader = BufReader::new(&file);
    let lines = reader.lines();
    for line in lines {
        match line {
            Ok(l) => {
                let mut file_line = serde_json::from_str::<Line>(&l).map_err(|_| {
                    ErrorCQL::GenericError(String::from("Error al leer el archivo"))
                })?;
                if condition.iter().all(|x| x(&file_line.get_values())) {
                    file_line.kill(timestamp);
                }
                count += 1;
                write_line_in_table(&aux_path, file_line)?;
            }
            Err(_) => break,
        }
    }

    if count == 0 {
        drop(file);
        fs::remove_file(file_path)
            .map_err(|_| ErrorCQL::GenericError(String::from("Error al borrar el archivo")))?;
        fs::remove_file(aux_path)
            .map_err(|_| ErrorCQL::GenericError(String::from("Error al borrar el archivo")))?;
    } else {
        clean_files(file_path, aux_path)?;
    }
    Ok(())
}
