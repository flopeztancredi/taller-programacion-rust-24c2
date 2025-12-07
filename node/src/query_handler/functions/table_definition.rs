use crate::query_handler::functions::type_validation::ok_type;
use crate::query_handler::global_enums::columns::PrimaryKey;
use crate::query_handler::global_enums::command::CommandCQL;
use crate::query_handler::global_enums::errors::ErrorCQL;
use crate::query_handler::global_enums::loop_enum::LoopCommand;

/// Define las columnas de una tabla
///
/// Se definen las columnas de una tabla en la creación de la misma, se verifica que estén correctamente definidas
/// y se extraen los datos de las columnas
///
/// # Parámetros
///
/// * `query` - Vector de strings que contiene los comandos de la consulta
///
/// # Retorna
///
/// Ok((Vec<(String, String)>, PrimaryKey)) Si la función se ejecuta correctamente, retorna un vector de tuplas con el nombre y tipo de las columnas y la clave primaria de la tabla
/// Err(ErrorCQL) Si hay un error en la definición de las columnas
pub fn get_new_columns(
    query: &mut Vec<String>,
) -> Result<(Vec<(String, String)>, PrimaryKey), ErrorCQL> {
    let mut columns = Vec::new();
    let (mut i, mut count) = (0, 0);
    let (mut left_par, mut right_par, mut comma_next, mut is_pk) = (false, false, false, false);
    let mut pk: PrimaryKey = PrimaryKey {
        partition_key: Vec::new(),
        clustering_key: Vec::new(),
    };

    for q in &*query {
        count += 1;
        match analyze_col_tok(q, &mut left_par, &mut right_par, &mut comma_next, &mut i)? {
            LoopCommand::Continue => continue,
            LoopCommand::Break => break,
            _ => (),
        }
        if CommandCQL::new(q) == CommandCQL::Primary {
            (pk, i) = get_primary_key(query, &count)?;
            check_primary_key(&pk, &columns)?;
            count = i + 1;
            right_par = true;
            is_pk = true;
            break;
        }
        let (col, col_type) = get_col(query, &(count - 1))?;
        comma_next = true;
        i += 1;
        columns.push((col, col_type));
    }
    if !left_par || !right_par || !comma_next || !is_pk {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "Error en la definición de las columnas",
        )));
    }
    query.drain(0..count);
    Ok((columns, pk))
}

fn check_primary_key(pk: &PrimaryKey, columns: &[(String, String)]) -> Result<(), ErrorCQL> {
    for col in &pk.partition_key {
        if !columns.iter().any(|(name, _)| name == col) {
            return Err(ErrorCQL::InvalidColumn(format!(
                "La columna '{}' no está definida",
                col
            )));
        }
    }
    for col in &pk.clustering_key {
        if !columns.iter().any(|(name, _)| name == col) {
            return Err(ErrorCQL::InvalidColumn(format!(
                "La columna '{}' no está definida",
                col
            )));
        }
    }
    Ok(())
}

fn analyze_col_tok(
    q: &String,
    left_par: &mut bool,
    right_par: &mut bool,
    comma_next: &mut bool,
    i: &mut usize,
) -> Result<LoopCommand, ErrorCQL> {
    if *i > 0 {
        *i -= 1;
        return Ok(LoopCommand::Continue);
    }
    match ok_parentheses(q, left_par, right_par)? {
        LoopCommand::Continue => return Ok(LoopCommand::Continue),
        LoopCommand::Break => return Ok(LoopCommand::Break),
        _ => (),
    }
    if let LoopCommand::Continue = ok_comma(q, comma_next)? {
        return Ok(LoopCommand::Continue);
    }
    Ok(LoopCommand::None)
}

fn ok_parentheses(
    q: &String,
    left_par: &mut bool,
    right_par: &mut bool,
) -> Result<LoopCommand, ErrorCQL> {
    if q == "(" {
        if *left_par {
            return Err(ErrorCQL::InvalidSyntax(String::from(
                "Se esperaba un nombre de columna",
            )));
        }
        *left_par = true;
        return Ok(LoopCommand::Continue);
    }
    if !*left_par {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "Se esperaba un paréntesis izquierdo",
        )));
    }
    if q == ")" {
        if *right_par {
            return Err(ErrorCQL::InvalidSyntax(String::from(
                "Se esperaba un nombre de columna",
            )));
        }
        *right_par = true;
        return Ok(LoopCommand::Break);
    }
    Ok(LoopCommand::None)
}

fn ok_comma(q: &String, comma_next: &mut bool) -> Result<LoopCommand, ErrorCQL> {
    if q == "," {
        if *comma_next {
            return Ok(LoopCommand::Continue);
        }
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "Debe haber una coma separando las columnas",
        )));
    }
    Ok(LoopCommand::None)
}

fn get_col(query: &[String], index: &usize) -> Result<(String, String), ErrorCQL> {
    let mut i = *index;
    let col = get_col_data(query, &mut i)?;
    let col_type = get_col_data(query, &mut i)?;
    ok_type(&col_type)?;
    Ok((col, col_type))
}

fn get_col_data(query: &[String], i: &mut usize) -> Result<String, ErrorCQL> {
    let col_data = match query.get(*i) {
        Some(col_data) => {
            *i += 1;
            col_data.to_lowercase().to_string()
        }
        None => {
            return Err(ErrorCQL::InvalidSyntax(String::from(
                "Se esperaba un tipo de dato para la columna",
            )))
        }
    };
    Ok(col_data)
}

fn get_primary_key(query: &[String], index: &usize) -> Result<(PrimaryKey, usize), ErrorCQL> {
    match query.get(*index) {
        Some(q) => {
            if CommandCQL::new(q) != CommandCQL::Key {
                return Err(ErrorCQL::InvalidSyntax(String::from(
                    "Se esperaba la palabra clave KEY",
                )));
            }
        }
        None => {
            return Err(ErrorCQL::InvalidSyntax(String::from(
                "Se esperaba la palabra clave KEY",
            )))
        }
    }
    let mut i = *index + 1;
    if query.get(i) != Some(&"(".to_string()) {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "Se esperaba un paréntesis izquierdo",
        )));
    }
    i += 1;
    analyze_columns_in_pk(query, &i)
}

fn analyze_columns_in_pk(query: &[String], index: &usize) -> Result<(PrimaryKey, usize), ErrorCQL> {
    let mut i = *index;
    let (mut part_key, mut compound_part_k, mut comma_next) = (true, false, false);
    let mut primary_key = PrimaryKey {
        partition_key: Vec::new(),
        clustering_key: Vec::new(),
    };
    if query.get(i) == Some(&"(".to_string()) {
        compound_part_k = true;
    } else {
        i -= 1;
    }
    loop {
        i += 1;
        let q = query.get(i).ok_or(ErrorCQL::InvalidSyntax(String::from(
            "Error en la definición de las claves de partición",
        )))?;
        match ok_pk_token(q, &mut compound_part_k, &mut comma_next) {
            LoopCommand::Continue => continue,
            LoopCommand::Break => break,
            _ => (),
        }
        get_pk_col_name(
            q,
            &mut primary_key,
            &mut part_key,
            &mut compound_part_k,
            &mut comma_next,
        );
    }
    if part_key || compound_part_k || !comma_next || query.get(i + 1) != Some(&")".to_string()) {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "Error en la definición de las claves de partición",
        )));
    }
    Ok((primary_key, i + 1))
}

fn ok_pk_token(q: &str, compound_part_k: &mut bool, comma_next: &mut bool) -> LoopCommand {
    match check_par(q, compound_part_k) {
        LoopCommand::Continue => return LoopCommand::Continue,
        LoopCommand::Break => return LoopCommand::Break,
        _ => (),
    }
    check_comma(q, comma_next)
}

fn check_par(q: &str, compound_part_k: &mut bool) -> LoopCommand {
    if q == ")" {
        if *compound_part_k {
            *compound_part_k = false;
            return LoopCommand::Continue;
        }
        return LoopCommand::Break;
    }
    LoopCommand::None
}

fn check_comma(q: &str, comma_next: &mut bool) -> LoopCommand {
    if q == "," {
        if *comma_next {
            return LoopCommand::Continue;
        }
        return LoopCommand::Break;
    }
    LoopCommand::None
}

fn get_pk_col_name(
    q: &String,
    primary_key: &mut PrimaryKey,
    part_key: &mut bool,
    compound_part_k: &mut bool,
    comma_next: &mut bool,
) {
    if *part_key || *compound_part_k {
        primary_key.partition_key.push(q.to_string());
        if *part_key {
            *part_key = false;
        }
    } else {
        primary_key.clustering_key.push(q.to_string());
    }
    *comma_next = true;
}
