use crate::query_handler::global_enums::errors::ErrorCQL;

/// Verifica si el tipo de dato es válido en CQL
///
/// # Parámetros
///
/// * `col_type` - Tipo de dato a verificar
///
/// # Retorna
///
/// Ok(()) Si el tipo de dato es válido,
/// Err(ErrorCQL) en caso contrario
pub fn ok_type(col_type: &String) -> Result<(), ErrorCQL> {
    match col_type.to_lowercase().as_str() {
        "ascii" | "bigint" | "blob" | "boolean" | "counter" | "date" | "decimal" | "double"
        | "duration" | "float" | "inet" | "int" | "smallint" | "text" | "time" | "timestamp"
        | "timeuuid" | "tinyint" | "uuid" | "varchar" | "varint" => Ok(()),
        _ => Err(ErrorCQL::InvalidSyntax(format!(
            "Tipo de dato {} no reconocido",
            col_type
        ))),
    }
}

/// Verifica si un grupo de valores a insertar son del tipo correcto
///
/// # Parámetros
///
/// * `values` - Vector de strings con los valores a insertar
/// * `column_type` - Tipo de dato de la columna
///
/// # Retorna
///
/// Ok(()) Si los valores son del tipo correcto,
/// Err(ErrorCQL) si hay al menos un valor que no coincide con el tipo de dato de la columna
pub fn ok_group_parse_type(values: &Vec<String>, column_type: &str) -> Result<(), ErrorCQL> {
    for value in values {
        ok_parse_type(value, column_type)?;
    }
    Ok(())
}

/// Verifica si un valor es del tipo correcto
///
/// # Parámetros
///
/// * `value` - Valor a insertar
/// * `column_type` - Tipo de dato de la columna
///
/// # Retorna
///
/// Ok(()) Si el valor es del tipo correcto,
/// Err(ErrorCQL) si el valor no coincide con el tipo de dato de la columna
pub fn ok_parse_type(value: &str, column_type: &str) -> Result<(), ErrorCQL> {
    if value.is_empty() {
        return Ok(());
    }
    let correct = match column_type {
        "ascii" => true,
        "bigint" => value.parse::<i64>().is_ok(),
        "blob" => value.starts_with("0x") && value.chars().all(|c| c.is_ascii_hexdigit()),
        "boolean" => value == "true" || value == "false",
        "counter" => value.parse::<i64>().is_ok(),
        "date" => true, // todo: check date format
        "decimal" => value.parse::<f64>().is_ok(),
        "double" => value.parse::<f64>().is_ok(),
        "duration" => true,
        "float" => value.parse::<f32>().is_ok(),
        "inet" => true,
        "int" => value.parse::<i32>().is_ok(),
        "smallint" => value.parse::<i16>().is_ok(),
        "text" => true,
        "time" => true,
        "timestamp" => true,
        "timeuuid" => true,
        "tinyint" => value.parse::<i8>().is_ok(),
        "uuid" => true,
        "varchar" => true,
        "varint" => value.parse::<i64>().is_ok(),
        _ => false,
    };
    if !correct {
        return Err(ErrorCQL::InvalidSyntax(format!(
            "El valor a insertar '{}' no coincide con el tipo de dato de la columna ({})",
            value, column_type
        )));
    }
    Ok(())
}

/// Verifica si un tipo de dato es numérico
///
/// # Parámetros
///
/// * `data_type` - Tipo de dato a verificar
///
/// # Retorna
///
/// true Si el tipo de dato es numérico,
/// false en caso contrario
pub fn is_numeric_type(data_type: &str) -> bool {
    matches!(
        data_type,
        "int" | "float" | "double" | "decimal" | "varint" | "bigint"
    )
}

/// Verifica si un tipo de dato necesita comillas simples para aparecer en la consulta
///
/// # Parámetros
///
/// * `data_type` - Tipo de dato a verificar
///
/// # Retorna
///
/// true Si el tipo de dato necesita comillas simples,
/// false en caso contrario
pub fn needs_sqm(data_type: &str) -> bool {
    !matches!(
        data_type,
        "int"
            | "float"
            | "double"
            | "decimal"
            | "varint"
            | "bigint"
            | "boolean"
            | "blob"
            | "counter"
            | "smallint"
            | "tinyint"
    )
}

/// Verifica si un valor es del tipo correcto en una consulta
///
/// # Parámetros
///
/// * `sqm` - Indica si el valor fue insertado con comillas simples en la consulta
/// * `data_type` - Tipo de dato de la columna
/// * `value` - Valor a insertar
///
/// # Retorna
///
/// Ok(()) Si el valor es del tipo correcto,
/// Err(ErrorCQL) si el valor no coincide con el tipo de dato de la columna
pub fn ok_type_in_query(sqm: bool, data_type: &str, value: &String) -> Result<(), ErrorCQL> {
    if sqm && !needs_sqm(data_type) {
        return Err(ErrorCQL::InvalidSyntax(
            format!("El tipo de dato '{}' no es compatible con el valor '{}', que estaba entre comillas simples", data_type, value),
        ));
    }
    if !sqm && needs_sqm(data_type) {
        return Err(ErrorCQL::InvalidSyntax(
            format!("El tipo de dato '{}' no es compatible con el valor '{}', que no estaba entre comillas simples", data_type, value),
        ));
    }
    ok_parse_type(value, data_type)
}
