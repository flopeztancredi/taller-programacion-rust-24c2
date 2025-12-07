use crate::query_handler::global_enums::errors::ErrorCQL;
use native_protocol::{
    builder::{CQLType, CQLValue, FrameBuilder, ResultKind},
    Frame,
};

/// Construye un resultado de cambio de esquema para un keyspace
///
/// # Parámetros
///
/// * `keyspace` - Nombre del keyspace
/// * `action` - Acción realizada
///
/// # Retorna
///
/// Ok(Frame::Result::SchemaChange) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn build_schema_change_result_keyspace(
    keyspace: String,
    action: &str,
) -> Result<Frame, ErrorCQL> {
    let builder = FrameBuilder::default()
        .result_builder(ResultKind::SchemaChange)
        .set_schema_change(action, "KEYSPACE", vec![keyspace]);

    match builder {
        Ok(build) => Ok(build.build()),
        Err(e) => Err(ErrorCQL::GenericError(e.error_message)),
    }
}

/// Construye un resultado de cambio de esquema para una tabla
///
/// # Parámetros
///
/// * `keyspace` - Nombre del keyspace
/// * `table` - Nombre de la tabla
/// * `action` - Acción realizada
///
/// # Retorna
///
/// Ok(Frame::Result::SchemaChange) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn build_schema_change_result_table(
    keyspace: String,
    table: String,
    action: &str,
) -> Result<Frame, ErrorCQL> {
    let builder = FrameBuilder::default()
        .result_builder(ResultKind::SchemaChange)
        .set_schema_change(action, "TABLE", vec![keyspace, table]);

    match builder {
        Ok(build) => Ok(build.build()),
        Err(e) => Err(ErrorCQL::GenericError(e.error_message)),
    }
}

/// Construye un resultado de filas
///
/// # Parámetros
///
/// * `vec` - Vector de filas
/// * `col_specs` - Especificaciones de columnas
/// * `keyspace` - Nombre del keyspace
/// * `table` - Nombre de la tabla
///
/// # Retorna
///
/// Ok(Frame::Result::Rows) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn build_row_result(
    vec: Vec<Vec<String>>,
    col_specs: Vec<(String, String)>,
    keyspace: &str,
    table: &str,
) -> Result<Frame, ErrorCQL> {
    let mut builder = FrameBuilder::default()
        .result_builder(ResultKind::Rows)
        .set_global_table_spec(keyspace, table)
        .unwrap();
    let mut col_type = vec![];
    for (col_name, r#type) in &col_specs {
        col_type.push(CQLType::from(r#type.as_str()));
        builder = builder
            .add_col(col_name, CQLType::from(r#type.as_str()), None, None)
            .map_err(|_| {
                ErrorCQL::InvalidSyntax("Error al devolver la informacion seleccionada".to_string())
            })?
    }

    for row in vec {
        let mut parsed_row = vec![];
        for (i, value) in row.into_iter().enumerate() {
            let row_val = CQLValue::from_str(
                col_type.get(i).ok_or(ErrorCQL::GenericError(String::from(
                    "Error al recuperar informacion de las columnas seleccionadas. CULPA DE ZUCCO",
                )))?,
                value.as_str(),
            )
            .map_err(|_| {
                ErrorCQL::GenericError(String::from(
                    "Error al recuperar informacion de las columnas seleccionadas. CULPA DE AIZEN",
                ))
            })?;
            parsed_row.push(row_val);
        }
        builder = builder.add_row(parsed_row).map_err(|_| {
            ErrorCQL::InvalidSyntax("Error al devolver la informacion seleccionada".to_string())
        })?
    }
    Ok(builder.build())
}

/// Construye un resultado vacío
pub fn build_void_result() -> Result<Frame, ErrorCQL> {
    Ok(FrameBuilder::default()
        .result_builder(ResultKind::Void)
        .build())
}

/// Construye un resultado de seteo de keyspace
///
/// # Parámetros
///
/// * `keyspace` - Nombre del keyspace
pub fn build_set_keyspace_result(keyspace: &str) -> Result<Frame, ErrorCQL> {
    match FrameBuilder::default()
        .result_builder(ResultKind::SetKeyspace)
        .set_keyspace(keyspace)
    {
        Ok(b) => Ok(b.build()),
        Err(_) => Err(ErrorCQL::GenericError(String::from(
            "Error al setear el keyspace",
        ))),
    }
}
