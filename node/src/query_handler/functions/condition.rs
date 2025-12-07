use super::extract::get_value;
use crate::query_handler::functions::syntax::ok_command;
use crate::query_handler::functions::type_validation::is_numeric_type;
use crate::query_handler::global_enums::columns::{ColType, ColumnData};
use crate::query_handler::global_enums::{command::CommandCQL, errors::ErrorCQL};

/// Tipo de dato que representa una función evaluadora
pub type Evaluator = Box<dyn Fn(&Vec<String>) -> bool>;

type PKsAndInfo = (String, ColumnData);
type WhereClauseInfo = (Vec<Evaluator>, Vec<PKsAndInfo>);

/// Enumerador que representa las operaciones de comparación
#[derive(PartialEq)]
pub enum OpToken {
    Greater,
    NoLess,
    Equal,
    NoGreater,
    Less,
    NotEqual,
}

/// Obtención de las funciones de condición en la clausula WHERE
///
/// Esta función analiza la condición de una consulta y devuelve las funciones evaluadoras que se encuentran en la misma
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los comandos de la consulta que aún no han sido analizados
/// * `metadata` - Metadata de la tabla
///
/// # Retorna
///
/// Ok((Vec<Evaluator>, Vec<(Vec<String, ColumnData)>)) Con la lista de funciones evaluadoras que se buscan en la condición y las columnas de la clave de partición con sus valores indicados,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función o la consulta no es válida
pub fn where_clause(
    query: &mut Vec<String>,
    metadata: &mut [ColumnData],
    all_primary_keys: bool,
) -> Result<WhereClauseInfo, ErrorCQL> {
    if ok_command(query, CommandCQL::Where).is_err() {
        return Err(ErrorCQL::InvalidSyntax(String::from("Debido a lo costoso de la operación, se requiere definir una clave de partición en la consulta")));
    }
    let mut partition_keys = Vec::new();
    let mut conditions = Vec::new();
    let mut column_count: usize = 0;
    let mut next_expression = true;
    while !query.is_empty() {
        match query.first() {
            Some(s) => match s.to_uppercase().as_str() {
                "AND" => {
                    if next_expression {
                        return Err(ErrorCQL::InvalidSyntax(String::from("Error en la sintaxis de la condición de la consulta. Se esperaba una condición, pero se encontró un 'AND'")));
                    }
                    query.remove(0);
                    next_expression = true;
                }
                "IF" => break,
                _ => {
                    if !next_expression {
                        return Err(ErrorCQL::InvalidSyntax(String::from("Error en la sintaxis de la condición de la consulta. Se esperaba un 'AND'")));
                    };
                    let ev = generate_evaluator(
                        query,
                        metadata,
                        &column_count,
                        &mut partition_keys,
                        all_primary_keys,
                    )?;
                    conditions.push(ev);
                    next_expression = false;
                    column_count += 1;
                }
            },
            None => break,
        };
    }
    if let Some(c) = metadata.get(column_count) {
        if c.col_type == ColType::PartitionKey {
            return Err(ErrorCQL::InvalidColumn(String::from("Se debe incluir todas las columnas de la clave de partición en la condición de la consulta")));
        }
    }
    Ok((conditions, partition_keys))
}

fn generate_evaluator(
    query: &mut Vec<String>,
    columns: &mut [ColumnData],
    column_count: &usize,
    pk: &mut Vec<PKsAndInfo>,
    all_primary_keys: bool,
) -> Result<Evaluator, ErrorCQL> {
    let column_to_compare = get_column_to_compare(query, columns, column_count)?;
    let operator = get_operator(query, &column_to_compare)?;
    let value = get_value(query, &column_to_compare)?;
    if column_to_compare.col_type == ColType::PartitionKey
        || (all_primary_keys && column_to_compare.col_type == ColType::ClusteringColumn)
    {
        pk.push((value.to_string(), column_to_compare.clone()));
    }
    Ok(generate_fn(column_to_compare, value, operator))
}

fn get_column_to_compare(
    query: &mut Vec<String>,
    columns: &mut [ColumnData],
    index: &usize,
) -> Result<ColumnData, ErrorCQL> {
    let c = query.first().ok_or(ErrorCQL::InvalidSyntax(String::from(
        "Error en la sintaxis de la condición de la consulta. No se encuentra columna a comparar",
    )))?;
    let should_be_next = columns
        .get(*index)
        .ok_or(ErrorCQL::InvalidColumn(String::from(
            "Las columnas en la condicion deben ser parte de la clave primaria",
        )))?;
    if *c != should_be_next.name {
        return Err(ErrorCQL::InvalidColumn(format!("Se debe mantener el orden de las columnas en la clave primaria de la tabla para las condiciones. '{}' deberia ir antes que '{}'", should_be_next.name, c)));
    }
    query.remove(0);
    let next_column = should_be_next.clone();
    Ok(next_column)
}

fn get_operator(query: &mut Vec<String>, column: &ColumnData) -> Result<OpToken, ErrorCQL> {
    let operator = match query.first() {
        Some(op) => {
            match op.to_uppercase().as_str() {
                "=" => OpToken::Equal,
                "<" => OpToken::Less,
                ">" => OpToken::Greater,
                "<=" => OpToken::NoGreater,
                ">=" => OpToken::NoLess,
                _ => return Err(ErrorCQL::InvalidSyntax(String::from("Operador no válido en la condición de la consulta"))),
            }
        }
        None => return Err(ErrorCQL::InvalidSyntax(String::from("Error en la sintaxis de la condición de la consulta. No se encuentra operador de la condicion"))),
    };
    if operator != OpToken::Equal && column.col_type == ColType::PartitionKey {
        return Err(ErrorCQL::InvalidColumn(String::from("Las columnas de la clave de partición no pueden ser comparadas con operadores distintos a '='")));
    }
    query.remove(0);
    Ok(operator)
}

fn generate_fn(left: ColumnData, right: String, op: OpToken) -> Evaluator {
    Box::new(move |col: &Vec<String>| {
        let left_side = &col[left.index];
        compare_sides(left_side, &right, &op, &left.data_type)
    })
}

fn compare_sides(left: &str, right: &str, op: &OpToken, col_type: &str) -> bool {
    if is_numeric_type(col_type) {
        let left = left.parse::<f64>().unwrap();
        let right = right.parse::<f64>().unwrap();
        compare(left, right, op)
    } else {
        compare(left, right, op)
    }
}

fn compare<T>(left: T, right: T, op: &OpToken) -> bool
where
    T: PartialOrd + PartialEq,
{
    match op {
        OpToken::Equal => left == right,
        OpToken::Less => left < right,
        OpToken::Greater => left > right,
        OpToken::NoGreater => left <= right,
        OpToken::NoLess => left >= right,
        OpToken::NotEqual => left != right,
    }
}

/// Obtención de las funciones de condición en la clausula IF
///
/// Esta función analiza la condición de una consulta y devuelve las funciones evaluadoras que se encuentran en la misma
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los comandos de la consulta que aún no han sido analizados
/// * `metadata` - Metadata de la tabla
///
/// # Retorna
///
/// Ok((Vec<Evaluator>, bool)) Con la lista de funciones evaluadoras que se buscan en la condición y un booleano que indica si hay que ejecutar el comando IF EXISTS,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función o la consulta no es válida
pub fn if_clause(
    query: &mut Vec<String>,
    metadata: &mut Vec<ColumnData>,
) -> Result<(Vec<Evaluator>, bool), ErrorCQL> {
    if ok_command(query, CommandCQL::If).is_err() {
        return Ok((Vec::new(), false));
    }
    let (mut next_condition, mut do_if_exists) = (true, false);
    let mut conditions = Vec::new();
    while !query.is_empty() {
        match query.first() {
            Some(s) => match s.to_uppercase().as_str() {
                "AND" => {
                    if next_condition {
                        return Err(ErrorCQL::InvalidSyntax(String::from("Error en la sintaxis de la condición de la consulta, se esperaba una condición, pero se encontró un 'AND'")));
                    }
                    query.remove(0);
                    next_condition = true;
                }
                "EXISTS" => {
                    if !next_condition {
                        return Err(ErrorCQL::InvalidSyntax(String::from("Error en la sintaxis de la condición de la consulta. Las condiciones deben estar anidadas con 'AND'")));
                    }
                    do_if_exists = true;
                    query.remove(0);
                }
                _ => {
                    if !next_condition {
                        return Err(ErrorCQL::InvalidSyntax(String::from("Error en la sintaxis de la condición de la consulta. Se esperaba un 'AND'")));
                    }
                    let ev = generate_if_evaluator(query, metadata)?;
                    conditions.push(ev);
                    next_condition = false;
                    do_if_exists = true;
                }
            },
            None => break,
        }
    }
    Ok((conditions, do_if_exists))
}

fn generate_if_evaluator(
    query: &mut Vec<String>,
    columns: &Vec<ColumnData>,
) -> Result<Evaluator, ErrorCQL> {
    let column = get_column_to_compare_data(query, columns)?;
    let (value, op) = define_comparison(query, &column)?;
    Ok(Box::new(move |col: &Vec<String>| {
        let left_side = &col[column.index];
        compare_sides(left_side, &value, &op, &column.data_type)
    }))
}

fn define_comparison(
    query: &mut Vec<String>,
    column: &ColumnData,
) -> Result<(String, OpToken), ErrorCQL> {
    if let Some(s) = query.first() {
        return match CommandCQL::new(s) {
            CommandCQL::Equal => {
                query.remove(0);
                let value = get_value(query, column)?;
                Ok((value, OpToken::Equal))
            }
            CommandCQL::Is => {
                query.remove(0);
                let (value, op) = check_null_value(query)?;
                Ok((value, op))
            }
            _ => Err(ErrorCQL::InvalidSyntax(String::from("Error en la sintaxis de la condición de la consulta. Se esperaba un operador de comparación"))),
        };
    }
    Err(ErrorCQL::InvalidSyntax(String::from(
        "Error en la sintaxis de la condición de la consulta. Se esperaba un valor a comparar",
    )))
}

fn get_column_to_compare_data(
    query: &mut Vec<String>,
    columns: &Vec<ColumnData>,
) -> Result<ColumnData, ErrorCQL> {
    let c = query.first().ok_or(ErrorCQL::InvalidSyntax(String::from(
        "Error en la sintaxis de la condición de la consulta. No se encuentra columna a comparar",
    )))?;
    for col in columns {
        if col.name == *c {
            query.remove(0);
            return Ok(col.clone());
        }
    }
    Err(ErrorCQL::InvalidColumn(String::from(
        "La columna a comparar no es válida",
    )))
}

fn check_null_value(query: &mut Vec<String>) -> Result<(String, OpToken), ErrorCQL> {
    let null = ok_command(query, CommandCQL::Not).is_err();
    ok_command(query, CommandCQL::Null)?;
    if null {
        Ok((String::from(""), OpToken::Equal))
    } else {
        Ok((String::from(""), OpToken::NotEqual))
    }
}
