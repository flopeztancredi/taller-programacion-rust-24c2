use crate::query_handler::functions::bools::MapBools;
use crate::query_handler::functions::syntax::{ok_map, ok_map_openkeys, some_sqm};
use crate::query_handler::global_enums::errors::ErrorCQL;
use crate::query_handler::global_enums::loop_enum::LoopCommand;

use std::collections::HashMap;

/// Obtiene un mapa de valores
///
/// Esta función analiza y devuelve un mapa de valores de la consulta
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los comandos de la consulta
///
/// # Retorna
///
/// Ok(HashMap<String, String>) si se puede obtener el mapa correctamente
/// Err(ErrorCQL) en caso contrario
pub fn get_map(query: &mut Vec<String>) -> Result<HashMap<String, String>, ErrorCQL> {
    let mut map = HashMap::new();
    let mut mapbools = MapBools::new();
    let (mut count, mut seen) = (0, 0);

    for q in &*query {
        match ok_map_openkeys(q, &mut mapbools, &mut count, &mut seen) {
            Ok(LoopCommand::Continue) => continue,
            Ok(LoopCommand::Break) => break,
            Err(e) => return Err(e),
            Ok(LoopCommand::None) => (),
        }
        let (key, value, mut i) = get_map_kv(&*query, &(count - 1))?;
        map.insert(key, value);
        mapbools.comma = true;
        i -= 1;
        count += i;
        seen = i;
    }

    match ok_map(mapbools) {
        Ok(_) => {
            query.drain(0..count);
            Ok(map)
        }
        Err(e) => Err(e),
    }
}

fn get_map_kv(query: &[String], index: &usize) -> Result<(String, String, usize), ErrorCQL> {
    let mut i = *index;
    let key = get_single_map_kv(query, &mut i)?;
    match query.get(i) {
        Some(value) => {
            if value == ":" {
                i += 1;
            } else {
                return Err(ErrorCQL::InvalidSyntax(String::from("Se esperaba un ':'")));
            }
        }
        None => return Err(ErrorCQL::InvalidSyntax(String::from("Se esperaba un ':'"))),
    }
    let value = get_single_map_kv(query, &mut i)?;
    Ok((key, value, i - *index))
}

fn get_single_map_kv(query: &[String], index: &mut usize) -> Result<String, ErrorCQL> {
    some_sqm(query, index)?;
    let key = match query.get(*index) {
        Some(value) => value.to_string(),
        None => {
            return Err(ErrorCQL::InvalidSyntax(String::from(
                "No se encontró la llave del mapa",
            )))
        }
    };
    *index += 1;
    some_sqm(query, index)?;
    Ok(key)
}
