use std::hash::{DefaultHasher, Hasher};
use std::path::PathBuf;

use native_protocol::Frame;
use rand::Rng;

use crate::query_handler::commands::process::process_instruction;
use crate::query_handler::global_enums::command::CommandCQL;
use crate::query_handler::global_enums::consistency::Consistency;
use crate::query_handler::global_enums::errors::ErrorCQL;
use crate::query_handler::global_enums::SUPERUSER;

use super::extract::get_single_value;
use super::syntax::{concatenate, ok_command};

/// Inserción de un rol
///
/// Se guarda el nombre del rol, la contraseña (con un procesamiento para mayor seguridad), si es superusuario y si puede hacer login. Se implementa mediante
/// un insert en la tabla system_auth.roles
///
/// # Parámetros
///
/// * `role_name` - Nombre del rol
/// * `password` - Contraseña del rol
/// * `superuser` - Si el rol es superusuario
/// * `login` - Si el rol puede hacer login
/// * `handle_error` - Si se debe manejar el error de rol existente
/// * `data_folder` - Identificador del nodo
///
/// # Retorna
///
/// Ok(Frame) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn insert_role(
    role_name: String,
    password: String,
    superuser: bool,
    login: bool,
    handle_error: bool,
    data_folder: &PathBuf,
) -> Result<Frame, ErrorCQL> {
    let password = salt_password(password.as_str());
    let if_not_exists = if handle_error { " IF NOT EXISTS" } else { "" };
    let insert_query = format!(
        "INSERT INTO system_auth.roles (role, salted_password, superuser, login) VALUES ('{}', '{}', {}, {}){};",
        role_name, password, superuser, login, if_not_exists
    );
    process_instruction(
        insert_query.as_str(),
        &mut None,
        &mut Consistency::All,
        data_folder,
        &SUPERUSER,
        &0,
    )
}

/// Obtención de la contraseña
///
/// Se obtiene la contraseña de la instrucción CQL, concatenando los valores entre comillas simples
///
/// # Parámetros
///
/// * `query` - Instrucción CQL
///
/// * Retorna
///
/// Ok(String) Si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn get_password(query: &mut Vec<String>) -> Result<String, ErrorCQL> {
    ok_command(query, CommandCQL::Password)?;
    ok_command(query, CommandCQL::Equal)?;
    let (password, i) = concatenate(query)?;
    query.drain(0..i);
    Ok(password)
}

/// Obtención de los permisos de un rol
///
/// Se obtienen los permisos de un rol de la instrucción CQL. Los permisos pueden ser superusuario y login. El valor por defecto es false
///
/// # Parámetros
///
/// * `query` - Instrucción CQL
///
/// # Retorna
///
/// Ok((bool, bool)) Representando si el usuario es superusuario y si tiene permisos de login respectivamente si la función se ejecuta correctamente,
/// Err(ErrorCQL) Si ocurre un error en la ejecución de la función
pub fn get_roles_permissions(query: &mut Vec<String>) -> Result<(bool, bool), ErrorCQL> {
    let (mut superuser, mut login, mut and_next) = (false, false, false);
    let (mut superuser_set, mut login_set) = (false, false);
    if ok_command(query, CommandCQL::And).is_err() {
        return Ok((superuser, login));
    }

    loop {
        let val = if !query.is_empty() {
            query.remove(0)
        } else {
            break;
        };
        match CommandCQL::new(&val) {
            CommandCQL::Superuser => {
                set_permission(query, &mut superuser, &mut superuser_set, &mut and_next)?
            }
            CommandCQL::Login => set_permission(query, &mut login, &mut login_set, &mut and_next)?,
            CommandCQL::And => {
                if !and_next {
                    return Err(ErrorCQL::InvalidSyntax(String::from(
                        "Se esperaba una opción de ro (superuser o login)",
                    )));
                }
                and_next = false;
                continue;
            }
            _ => {
                if and_next {
                    return Err(ErrorCQL::InvalidSyntax(String::from(
                        "La definición de permisos debe estar anidada con AND",
                    )));
                }
                return Err(ErrorCQL::InvalidSyntax(format!(
                    "{} no es una opción de rol válida. ",
                    val
                )));
            }
        }
    }
    Ok((superuser, login))
}

fn set_permission(
    query: &mut Vec<String>,
    permission: &mut bool,
    permission_set: &mut bool,
    and_next: &mut bool,
) -> Result<(), ErrorCQL> {
    if *permission_set {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "Permiso definido dos veces",
        )));
    }
    if *and_next {
        return Err(ErrorCQL::InvalidSyntax(String::from(
            "La definición de permisos debe estar anidada con AND",
        )));
    }
    *permission = get_bool(query)?;
    *permission_set = true;
    *and_next = true;
    Ok(())
}

fn get_bool(query: &mut Vec<String>) -> Result<bool, ErrorCQL> {
    ok_command(query, CommandCQL::Equal)?;
    let bool = get_single_value(query)?;
    match bool.to_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(ErrorCQL::InvalidSyntax(format!(
            "{} no es un valor booleano válido",
            bool
        ))),
    }
}

fn hash_password(input: &str, salt: &[u8]) -> String {
    let mut hasher = DefaultHasher::new();
    hasher.write(input.as_bytes());
    hasher.write(salt);
    hasher.finish().to_string()
}

fn salt() -> [u8; 16] {
    let mut rng = rand::thread_rng();
    let mut salt = [0u8; 16];
    rng.fill(&mut salt);
    salt
}

pub fn salt_password(password: &str) -> String {
    let salt = salt();
    let hash = hash_password(password, &salt);
    format!("{}:{}", to_hex(&salt), hash)
}

fn to_hex(bytes: &[u8; 16]) -> String {
    bytes.iter().map(|byte| format!("{:02x}", byte)).collect()
}
