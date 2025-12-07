use std::fs::{remove_file, rename, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::query_handler::global_enums::columns::Line;
use crate::query_handler::global_enums::errors::ErrorCQL;

/// Obtención de la ruta de la tabla
///
/// Esta función obtiene la ruta de la tabla a partir de un vector de comandos y un directorio
///
/// # Parámetros
///
/// * ´table´ - String que representa el nombre de la tabla
/// * ´keyspace´ - String que representa el nombre del keyspace
/// * ´data_folder´ - String que representa el identificador del nodo
///
/// # Retorna
///     
/// Ok(PathBuf) con la ruta de la tabla si se puede obtener correctamente,
/// Err(ErrorCQL::InvalidTable) en caso contrario
pub fn get_table_path(
    table: &String,
    keyspace: &String,
    data_folder: &Path,
) -> Result<PathBuf, ErrorCQL> {
    let mut full_path = data_folder.to_path_buf();
    full_path.push(keyspace);
    full_path.push(table);

    if !full_path.exists() {
        return Err(ErrorCQL::InvalidTable(String::from(
            "La tabla indicada no existe",
        )));
    };
    Ok(full_path)
}

/// Apertura de archivo para lectura
///
/// Esta función abre un archivo en modo lectura
///
/// # Parámetros
///
/// * ´path´ - PathBuf que representa la ruta del archivo a abrir
///
/// # Retorna
///
/// Ok(File) si se puede abrir correctamente,
/// Err(ErrorCQL::GenericError) en caso contrario
pub fn open_read_file(path: &PathBuf) -> Result<File, ErrorCQL> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(_) => {
            return Err(ErrorCQL::GenericError(format!(
                "No se pudo abrir el archivo '{:?}' en modo lectura correctamente",
                path
            )))
        }
    };
    Ok(file)
}

/// Apertura de archivo para agregar datos
///
/// Esta función abre un archivo en modo append
///
/// # Parámetros
///
/// * ´path´ - PathBuf que representa la ruta del archivo a abrir
///
/// # Retorna
///
/// Ok(File) si se puede abrir correctamente,
/// Err(ErrorCQL::GenericError) en caso contrario
pub fn open_append_file(path: &PathBuf) -> Result<File, ErrorCQL> {
    let file = match OpenOptions::new().append(true).open(path) {
        Ok(f) => f,
        Err(_) => {
            return Err(ErrorCQL::GenericError(String::from(
                "No se pudo abrir el archivo en modo append correctamente",
            )))
        }
    };
    Ok(file)
}

// --------------------------- FILE WRITING -------------------------------------------

/// Escritura en tabla
///
/// Esta función escribe una línea en un archivo CSV
///
/// # Parámetros
///
/// * ´path´ - PathBuf que representa la ruta del archivo a abrir
/// * ´line´ - String que representa la línea a escribir
///
/// # Retorna
///
/// Ok(()) si se puede escribir correctamente,
/// Err(ErrorCQL::GenericError) en caso contrario
pub fn write_in_table(path: &PathBuf, line: String) -> Result<(), ErrorCQL> {
    let mut file = open_append_file(path)?;
    let mut append = String::new();
    append.push_str(line.as_str());
    append.push('\n');
    match file.write_all(append.as_bytes()) {
        Ok(_) => Ok(()),
        Err(_) => Err(ErrorCQL::GenericError(String::from(
            "No se pudo insertar los datos correctamente",
        ))),
    }
}

pub fn write_line_in_table(path: &PathBuf, line: Line) -> Result<(), ErrorCQL> {
    let mut file = open_append_file(path)?;
    match serde_json::to_string(&line) {
        Ok(json_string) => writeln!(file, "{}", json_string).map_err(|_| {
            ErrorCQL::GenericError(String::from("No se pudo insertar los datos correctamente"))
        }),
        Err(_) => Err(ErrorCQL::GenericError(String::from(
            "No se pudo insertar los datos correctamente",
        ))),
    }
}

/// Limpieza de archivos
///
/// Esta función se encarga de eliminar el archivo auxiliar que se utiliza durante la modificación de los valores, y renombrar el archivo original
///
/// # Parámetros
///
/// * `path` - PathBuf que representa la ruta del archivo original
/// * `aux_path` - PathBuf que representa la ruta del archivo auxiliar
///
/// # Retorna
///
/// Ok(()) si se puede limpiar correctamente,
/// Err(ErrorCQL) en caso contrario
pub fn clean_files(path: &PathBuf, aux_path: PathBuf) -> Result<(), ErrorCQL> {
    if remove_file(path).is_err() {
        return Err(ErrorCQL::GenericError(String::from(
            "Error durante el manejo de archivos",
        )));
    }
    if rename(&aux_path, path).is_err() {
        return Err(ErrorCQL::GenericError(String::from(
            "Error durante el manejo de archivos",
        )));
    }
    Ok(())
}

/// Creación de archivo auxiliar
///
/// Esta función se encarga de crear un archivo auxiliar en el directorio especificado
///
/// # Parámetros
///
/// * `dir` - PathBuf que representa el archivo original, ubicado en el directorio de la tabla
///
/// # Retorna
///
/// Ok(PathBuf) con la ruta del archivo auxiliar si se puede crear correctamente,
/// Err(ErrorCQL) en caso contrario
pub fn aux_file(dir: &Path) -> Result<PathBuf, ErrorCQL> {
    let mut aux_path = dir.to_path_buf();
    aux_path.pop();
    aux_path.push("aux");
    aux_path.set_extension("csv");
    File::create(&aux_path).map_err(|_| {
        ErrorCQL::GenericError(String::from(
            "Error durante el proceso de actualización de los valores",
        ))
    })?;
    Ok(aux_path)
}
