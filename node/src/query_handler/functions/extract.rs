use crate::query_handler::functions::bools::*;
use crate::query_handler::functions::syntax::{
    concatenate, concatenate_in_array, ok_command, ok_input, ok_query_token,
};
use crate::query_handler::functions::type_validation::ok_type_in_query;
use crate::query_handler::global_enums::columns::Cell;
use crate::query_handler::global_enums::{
    columns::{ColType, ColumnData, Row},
    command::CommandCQL,
    errors::ErrorCQL,
    loop_enum::LoopCommand,
    LITERAL, PAR,
};

pub enum InputType {
    SingleColumnValue(ColumnData),
    Insert(Vec<ColumnData>),
    ColumnNames,
}

// ---------------------- i ----------------------

/// Obtención de valor
///
/// Esta función extrae un valor de la entrada. Se usa principalmente para obtener el nombre de un espacio de trabajo
///
/// # Parámetros
///
/// * `query` - Vector que representa el conjunto de comandos sin analizar hasta el momento
///
/// # Retorna
///
/// Ok(String) si se puede obtener el nombre correctamente
/// Err(ErrorCQL::InvalidSyntax) en caso contrario
pub fn get_single_value(query: &mut Vec<String>) -> Result<String, ErrorCQL> {
    let name = match query.first() {
        Some(name) => name.to_string(),
        None => {
            return Err(ErrorCQL::InvalidSyntax(String::from(
                "No se encontró el nombre del espacio de trabajo en la consulta",
            )))
        }
    };
    query.remove(0);
    Ok(name)
}

/// Obtención de valor
///
/// Esta función extrae un valor de la entrada que puede estar entre comillas simples
///
/// # Parámetros
///
/// * `query` - Vector que representa el conjunto de comandos sin analizar hasta el momento
/// * `column` - ColumnData que representa la metadata de la columna
///
/// # Retorna
///
/// Ok(String) si se puede obtener el valor correctamente, y este es válido,
/// Err(ErrorCQL) en caso contrario
pub fn get_value(query: &mut Vec<String>, column: &ColumnData) -> Result<String, ErrorCQL> {
    let (side, sqm) = match &query.first() {
        Some(s) => {
            if *s == "'" {
                let (s, i) = concatenate(query)?;
                query.drain(0..i);
                (s, true)
            } else {
                let s = s.to_string();
                query.remove(0);
                (s, false)
            }
        }
        None => {
            return Err(ErrorCQL::InvalidSyntax(String::from(
                "Error en la sintáxis de la condición de la consulta",
            )))
        }
    };
    ok_type_in_query(sqm, &column.data_type, &side)?;
    Ok(side)
}

// ---------------------- () ----------------------

/// Recuperación de valores entrada
///
/// Esta función obtiene una lista de valores desde la entrada, soportando múltiples valores.
/// Consume los valores de la entrada que analiza.
///
/// # Parámetros
///
/// * ´query´ - Vector que representa el conjunto de comandos sin analizar hasta el momento
/// * ´par´ - Booleano que indica si los valores están encerrados en paréntesis
/// * ´literal_values´ - Booleano que indica si pueden aparecer valores literales (con comillas simples)
/// * ´columns´ - InputType que determina el tipo de valores a recuperar, y si es necesario validarlos
///
/// # Retorna
///     
/// Ok(Vec<String>) si se pueden obtener los valores correctamente, y estos son válidos
/// Err(ErrorCQL::InvalydSintax) en caso contrario (por errores de sintáxis)
pub fn get_input(
    query: &mut Vec<String>,
    par: bool,
    literal_values: bool,
    columns: InputType,
) -> Result<Vec<String>, ErrorCQL> {
    let mut input_bools = InputBools::new();
    let mut input = Vec::new();
    let (mut total_tokens_in_literal, mut count, mut value_count) = (0, 0, 0);

    for q in &*query {
        match ok_query_token(
            q,
            par,
            &mut input_bools,
            &mut count,
            &mut total_tokens_in_literal,
        ) {
            Ok(LoopCommand::Continue) => continue,
            Ok(LoopCommand::Break) => break,
            Err(e) => return Err(e),
            Ok(LoopCommand::None) => (),
        }
        if q == "'" && literal_values {
            handle_sqm(
                query,
                &mut total_tokens_in_literal,
                &mut count,
                &mut input,
                &mut input_bools,
                &columns,
                &mut value_count,
            )?;
            continue;
        }
        if let Ok(c) = get_column_for_value(&columns, value_count) {
            ok_type_in_query(false, &c.data_type, q)?;
        }

        input.push(q.to_string());
        input_bools.comma = true;
        value_count += 1;
    }
    match ok_input(par, input_bools, input) {
        Ok(i) => {
            query.drain(0..count);
            Ok(i)
        }
        Err(e) => Err(e),
    }
}

fn get_column_for_value(column: &InputType, value_count: usize) -> Result<&ColumnData, ()> {
    match column {
        InputType::SingleColumnValue(c) => Ok(c),
        InputType::Insert(c) => match c.get(value_count) {
            Some(col) => Ok(col),
            None => Err(()),
        },
        _ => Err(()),
    }
}

fn handle_sqm(
    query: &[String],
    total_tokens_in_literal: &mut usize,
    count: &mut usize,
    input: &mut Vec<String>,
    input_bools: &mut InputBools,
    column: &InputType,
    value_count: &mut usize,
) -> Result<(), ErrorCQL> {
    let (s, mut i) = concatenate_in_array(query, &(*count - 1))?;
    input_bools.comma = true;
    i -= 1;
    *count += i;
    *total_tokens_in_literal = i;
    if let Ok(c) = get_column_for_value(column, *value_count) {
        ok_type_in_query(true, &c.data_type, &s)?;
    }
    *value_count += 1;
    input.push(s);
    Ok(())
}

/// Recuperación de valores de inserción
///
/// Esta función obtiene los valores a insertar en una consulta de inserción, ordenados por columnas de la tabla para facilitar
/// la inserción en la base de datos
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los tokens de la consulta sin analizar
/// * `columns` - Vector de ColumnData que contiene la metadata de la tabla
/// * `insert_columns` - Vector de ColumnData que contiene la metadata de las columnas a insertar
///
/// # Retorna
///
/// Ok(Row) si se pueden obtener los valores a insertar correctamente. La Row contiene las tuplas de la metadata de la columna y el valor a insertar. Si no se inserta un valor en una columna, se especifica como None.
///
/// Err(ErrorCQL) en caso contrario
pub fn get_insert_values(
    query: &mut Vec<String>,
    columns: &Vec<ColumnData>,
    insert_columns: &[ColumnData],
    timestamp: i64,
) -> Result<Row, ErrorCQL> {
    let values = get_input(
        query,
        PAR,
        LITERAL,
        InputType::Insert(insert_columns.to_owned()),
    )?;
    if insert_columns.len() != values.len() {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "No coinciden la cantidad de columnas con los valores a insertar",
        )));
    }
    let mut row = get_row(columns, insert_columns, values)?;
    row.sort_by(|a, b| a.0.index.cmp(&b.0.index));
    let mut i = 0;
    let mut complete_row: Row = Vec::with_capacity(columns.len());
    for (col_data, val) in &row {
        while i < col_data.index {
            complete_row.push((columns.get(i).unwrap().clone(), Cell::new_empty(timestamp)));
            i += 1;
        }
        complete_row.push((col_data.clone(), Cell::new(val.to_string(), timestamp)));
        i += 1;
    }
    while i < columns.len() {
        complete_row.push((columns.get(i).unwrap().clone(), Cell::new_empty(timestamp)));
        i += 1;
    }
    Ok(complete_row)
}

fn get_row(
    table_columns: &Vec<ColumnData>,
    insert_columns: &[ColumnData],
    values: Vec<String>,
) -> Result<Vec<(ColumnData, String)>, ErrorCQL> {
    let mut new_values = Vec::with_capacity(table_columns.len());
    let mut count = 0;
    for (i, column) in insert_columns.iter().enumerate() {
        let mut found = false;
        for col in table_columns {
            if col.name == *column.name {
                if !found {
                    found = true;
                    count += 1;
                    let value_to_insert = values.get(i).ok_or(ErrorCQL::InvalidSyntax(String::from("Error en la sintaxis de los valores a insertar. No se encontró el valor a insertar")))?;
                    new_values.push((col.clone(), value_to_insert.to_string()));
                    break;
                } else {
                    return Err(ErrorCQL::InvalidSyntax(String::from(
                        "No se puede insertar un valor en una columna más de una vez",
                    )));
                }
            }
        }
        if !found {
            return Err(ErrorCQL::InvalidSyntax(format!(
                "La columna '{}' no existe en la tabla",
                column.name
            )));
        }
    }

    if count == values.len() {
        return Ok(new_values);
    }
    Err(ErrorCQL::InvalidSyntax(String::from("No se pudo formatear los datos a insertar. Esto puede suceder porque al menos una de las columnas mencionadas no existen en la tabla o no coinciden la cantidad de valores con las columnas")))
}

// ---------------------- = ----------------------

/// Recuperación de valores de actualización
///
/// Esta función obtiene los valores a actualizar en una consulta de actualización
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los tokens de la consulta sin analizar
/// * `metadata` - Vector de ColumnData que contiene la metadata de la tabla
///
/// # Retorna
///
/// Ok(Vec<(ColumnData, String)>) si se pueden obtener los valores a actualizar correctamente. La tupla contiene la metadata de la columna a actualizar y el valor a actualizar
/// Err(ErrorCQL) en caso contrario
pub fn get_updates(
    query: &mut Vec<String>,
    metadata: &mut [ColumnData],
) -> Result<Vec<(ColumnData, String)>, ErrorCQL> {
    let mut updates = Vec::new();
    loop {
        let data = get_update_column_data(query, metadata)?;
        if data.col_type != ColType::Regular {
            return Err(ErrorCQL::InvalidSyntax(String::from(
                "No se puede modificar una clave primaria",
            )));
        }
        ok_command(query, CommandCQL::Equal)?;
        let update_value = get_value(query, &data)?;

        updates.push((data, update_value));
        match query.first() {
            Some(c) => {
                if CommandCQL::new(c) == CommandCQL::Where {
                    break;
                } else if c == "," {
                    query.remove(0);
                } else {
                    return Err(ErrorCQL::InvalidSyntax(String::from(
                        "Los valores a actualizar deben estar separados por comas",
                    )));
                }
            }
            None => break,
        }
    }
    Ok(updates)
}

fn get_update_column_data(
    query: &mut Vec<String>,
    columns: &[ColumnData],
) -> Result<ColumnData, ErrorCQL> {
    let column_to_update = match query.first() {
        Some(c) => c,
        None => {
            return Err(ErrorCQL::InvalidSyntax(String::from(
                "No se indico una columna a modificar",
            )))
        }
    };
    let data = match columns.iter().find(|x| *x.name == *column_to_update) {
        Some(d) => d.clone(),
        None => {
            return Err(ErrorCQL::InvalidColumn(String::from(
                "La columna a modificar no es valida",
            )))
        }
    };
    query.remove(0);
    Ok(data)
}
