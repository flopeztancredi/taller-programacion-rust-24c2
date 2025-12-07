use crate::query_handler::functions::bools::*;
use crate::query_handler::global_enums::{
    command::CommandCQL, errors::ErrorCQL, loop_enum::LoopCommand,
};
const FIRST: usize = 0;

/// Verificación de comando
///
/// Esta función verifica que el comando apuntado el indicado
///
/// # Parámetros
///
/// * ´query´ - Vector que representa el conjunto de comandos sin analizar hasta el momento
/// * ´command´ - Comando al que se quiere comparar
///
/// # Retorna
///     
/// Ok(()) si el comando en el primer lugar de la consulta es igual a command
/// Err(ErrorCQL::InvalydSintax) en caso contrario, o en caso que no exista comando en la consulta
pub fn ok_command(query: &mut Vec<String>, command: CommandCQL) -> Result<(), ErrorCQL> {
    match query.first() {
        Some(value) => {
            if CommandCQL::new(value) == command {
                query.remove(FIRST);
                Ok(())
            } else {
                Err(ErrorCQL::InvalidSyntax(format!(
                    "Escritura de comando errónea. Se esperaba '{:?}' pero se encontró '{}'",
                    command, value
                )))
            }
        }
        None => Err(ErrorCQL::InvalidSyntax(format!(
            "Escritura de comando errónea. Se esperaba '{:?}' pero no se encontró nada",
            command
        ))),
    }
}

/// Verificación de finalización del comando
///
/// Esta función verifica que el comando finalice correctamente, sin que haya más elementos a analizar
///
/// # Parámetros
///
/// * ´query´ - Vector que representa el conjunto de comandos sin analizar hasta el momento
///
/// # Retorna
///     
/// Ok(()) si ya no quedan elementos por analizar
/// Err(ErrorCQL::InvalydSintax) en caso contrario
pub fn ok_ending(query: &[String]) -> Result<(), ErrorCQL> {
    if !query.is_empty() {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "Error en la terminación de la consulta. El problema puede aparecer por error de sintáxis previo.",
        )));
    }
    Ok(())
}

/// Análisis de token de consulta
///
/// Esta función analiza un token de la consulta, verificando si es un token válido y correspondiente
///
/// # Parámetros
///
/// * `q` - Token a analizar
/// * `par` - Booleano que indica si hay paréntesis encerrando los valores
/// * `input_bools` - Estructura que contiene booleanos para manejar el flujo de la consulta
/// * `count` - Contador de tokens
/// * `ttil` - Contador de tokens que se deben ignorar
///
/// # Retorna
///
/// Ok(LoopCommand) si el token es válido, indicando si se debe continuar o romper el ciclo
/// Err(ErrorCQL) en caso de error de sintáxis
pub fn ok_query_token(
    q: &String,
    par: bool,
    input_bools: &mut InputBools,
    count: &mut usize,
    ttil: &mut usize,
) -> Result<LoopCommand, ErrorCQL> {
    if *ttil > 0 {
        *ttil -= 1;
        return Ok(LoopCommand::Continue);
    }
    *count += 1;
    match ok_parentheses(q, &par, input_bools) {
        Ok(LoopCommand::Continue) => return Ok(LoopCommand::Continue),
        Ok(LoopCommand::Break) => return Ok(LoopCommand::Break),
        Ok(LoopCommand::None) => (),
        Err(e) => return Err(e),
    }
    if let LoopCommand::Break = ok_end_command(q, input_bools, count) {
        return Ok(LoopCommand::Break);
    }
    match ok_separator(q, input_bools) {
        LoopCommand::Continue => return Ok(LoopCommand::Continue),
        LoopCommand::Break => return Ok(LoopCommand::Break),
        LoopCommand::None => (),
    }
    Ok(LoopCommand::None)
}

fn ok_end_command(q: &str, input_bools: &mut InputBools, count: &mut usize) -> LoopCommand {
    let comm = CommandCQL::new(q);
    if !input_bools.end_command && (comm == CommandCQL::From || comm == CommandCQL::Values) {
        input_bools.end_command = true;
        *count -= 1;
        return LoopCommand::Break;
    }
    LoopCommand::None
}

fn ok_parentheses(
    q: &String,
    par: &bool,
    input_bools: &mut InputBools,
) -> Result<LoopCommand, ErrorCQL> {
    if *par && !input_bools.left_par && q == "(" {
        input_bools.left_par = true;
        return Ok(LoopCommand::Continue);
    }
    if *par && !input_bools.left_par {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "Error de escritura de paréntesis. Los valores a obtener deben estar encerrados en paréntesis",
        )));
    }
    if *par && !input_bools.right_par && q == ")" {
        input_bools.right_par = true;
        return Ok(LoopCommand::Break);
    }
    Ok(LoopCommand::None)
}

fn ok_separator(q: &String, input_bools: &mut InputBools) -> LoopCommand {
    if q == "," {
        if input_bools.comma {
            input_bools.comma = false;
            return LoopCommand::Continue;
        }
        return LoopCommand::Break;
    }
    LoopCommand::None
}

pub fn ok_input(
    par: bool,
    input_bools: InputBools,
    input: Vec<String>,
) -> Result<Vec<String>, ErrorCQL> {
    if !input_bools.comma {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "No se pudo obtener la informacion de la consulta correctamente debido a un error de sintaxis con las comas",
        )));
    }
    if par && input_bools.is_both_pars() {
        return Ok(input);
    }
    if input_bools.end_command {
        return Ok(input);
    }
    Err(ErrorCQL::InvalidSyntax(String::from(
        "No se pudo obtener la informacion de la consulta correctamente",
    )))
}

/// Concatenación de valores literales
///
/// Esta función concatena los valores literales que se encuentran entre comillas simples
///
/// # Parámetros
///
/// * `query` - Vector que representa el conjunto de comandos sin analizar hasta el momento
///
/// # Retorna
///
/// Ok((String, usize)) si se puede concatenar el valor correctamente, siendo el primer valor el valor concatenado y el segundo el número de tokens que se usaron para concatenar
/// Err(ErrorCQL::InvalidSyntax) en caso contrario
pub fn concatenate(query: &Vec<String>) -> Result<(String, usize), ErrorCQL> {
    let mut result = String::new();
    let mut start = true;
    let mut end = false;
    let mut count = 0;
    for q in query {
        count += 1;
        if q == "'" && start {
            start = false;
            continue;
        }
        if q == "'" && !start {
            end = true;
            break;
        }
        result.push_str(q.as_str());
        result.push(' ');
    }
    result.pop();
    if !end {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "Error en la escritura de los valores. No se cierran las comillas del valor literal",
        )));
    }

    Ok((result, count))
}

/// Concatenación de valores literales en un array
///
/// Esta función concatena los valores literales que se encuentran entre comillas simples en un array, indicando el primer índice del vector a partir del cual se concatenarán los valores
///
/// # Parámetros
///
/// * `query` - Vector que representa el conjunto de comandos sin analizar hasta el momento
/// * `index` - Índice a partir del cual se concatenarán los valores
///
/// # Retorna
///
/// Ok((String, usize)) si se puede concatenar el valor correctamente, siendo el primer valor el valor concatenado y el segundo el número de tokens que se usaron para concatenar
/// Err(ErrorCQL::InvalidSyntax) en caso contrario
pub fn concatenate_in_array(query: &[String], index: &usize) -> Result<(String, usize), ErrorCQL> {
    concatenate(&query[*index..].to_vec())
}

/// Verificación de comando IF NOT EXISTS
///
/// Esta función verifica si el comando IF NOT EXISTS está presente en la consulta
///
/// # Parámetros
///
/// * `query` - Vector que representa el conjunto de comandos sin analizar hasta el momento
///
/// # Retorna
///
/// Ok(bool) si el comando está o no presente
/// Err(ErrorCQL::InvalidSyntax) si el comando está mal escrito
pub fn do_if_not_exist(query: &mut Vec<String>) -> Result<bool, ErrorCQL> {
    if ok_command(query, CommandCQL::If).is_err() {
        return Ok(false);
    }
    ok_command(query, CommandCQL::Not)?;
    ok_command(query, CommandCQL::Exists)?;
    Ok(true)
}

/// Verificación de comando IF EXISTS
///
/// Esta función verifica si el comando IF EXISTS está presente en la consulta
///
/// # Parámetros
///
/// * `query` - Vector que representa el conjunto de comandos sin analizar hasta el momento
///
/// # Retorna
///
/// Ok(bool) si el comando está o no presente
/// Err(ErrorCQL::InvalidSyntax) si el comando está mal escrito
pub fn if_exists(query: &mut Vec<String>) -> Result<bool, ErrorCQL> {
    if ok_command(query, CommandCQL::If).is_err() {
        return Ok(false);
    }
    ok_command(query, CommandCQL::Exists)?;
    Ok(true)
}

pub(crate) fn ok_map(mapbools: MapBools) -> Result<(), ErrorCQL> {
    if mapbools.is_both_seps() && mapbools.comma {
        return Ok(());
    }
    Err(ErrorCQL::InvalidSyntax(String::from(
        "Error en la escritura del mapa",
    )))
}

pub(crate) fn ok_map_openkeys(
    q: &str,
    mapbools: &mut MapBools,
    count: &mut usize,
    seen: &mut usize,
) -> Result<LoopCommand, ErrorCQL> {
    if *seen > 0 {
        *seen -= 1;
        return Ok(LoopCommand::Continue);
    }
    *count += 1;
    if !mapbools.left_sep && q == "{" {
        mapbools.left_sep = true;
        return Ok(LoopCommand::Continue);
    }
    if !mapbools.left_sep {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "Error de escritura de paréntesis. Los valores a obtener deben estar encerrados en paréntesis",
        )));
    }
    if !mapbools.right_sep && q == "}" {
        mapbools.right_sep = true;
        return Ok(LoopCommand::Break);
    }
    if q == "," {
        if mapbools.comma {
            mapbools.comma = false;
            return Ok(LoopCommand::Continue);
        }
        return Ok(LoopCommand::Break);
    }
    Ok(LoopCommand::None)
}

pub(crate) fn some_sqm(query: &[String], index: &mut usize) -> Result<(), ErrorCQL> {
    return match query.get(*index) {
        Some(value) => {
            if value == "'" {
                *index += 1;
                return Ok(());
            }
            Err(ErrorCQL::InvalidSyntax(String::from(
                "Los valores del mapa deben estar entre comillas simples",
            )))
        }
        None => Err(ErrorCQL::InvalidSyntax(String::from(
            "Los valores del mapa deben estar entre comillas simples",
        ))),
    };
}

pub(crate) fn ok_start_options(query: &mut Vec<String>) -> Result<(), ErrorCQL> {
    match query.first() {
        Some(name) => match CommandCQL::new(name.as_str()) {
            CommandCQL::Replication => {
                query.remove(0);
                ok_command(query, CommandCQL::Equal)
            }
            _ => Err(ErrorCQL::InvalidSyntax(String::from(
                "Error al indicar las especificaciones del keyspace",
            ))),
        },
        None => Err(ErrorCQL::InvalidSyntax(String::from(
            "Error al indicar las especificaciones del keyspace",
        ))),
    }
}

pub fn is_all_columns(query: &mut Vec<String>) -> Result<bool, ErrorCQL> {
    let all_columns = match query.first() {
        Some(c) => c == "*",
        None => {
            return Err(ErrorCQL::InvalidSyntax(String::from(
                "No se encontraron columnas a mostrar",
            )))
        }
    };
    if all_columns {
        query.remove(FIRST);
    }
    Ok(all_columns)
}
