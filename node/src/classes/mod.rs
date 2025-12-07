use std::fs::OpenOptions;
use std::io::{self, Cursor, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{
    fs::File,
    hash::{DefaultHasher, Hasher},
    io::{BufRead, BufReader},
};

use errors::Authentication;
use native_protocol::{deserialize, FrameAdapter};
use native_protocol::{
    errors::{ErrorBody, ErrorCode},
    Frame, FrameBuilder,
};
use node::DEBUG;
use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::query_handler::global_enums::columns::Line;
use crate::query_handler::QueryHandler;

mod activeconnections;
mod clienthandler;
mod cluster;
mod errors;
mod gossip;
mod hashring;
pub mod node;
mod schema;
pub mod states;

fn build_ready(stream: u16) -> Vec<u8> {
    FrameBuilder::default()
        .set_stream(stream)
        .ready_builder()
        .build()
        .serialize()
        .unwrap()
}

fn build_auth(stream: u16) -> Vec<u8> {
    FrameBuilder::default()
        .set_stream(stream)
        .authenticate_builder()
        .set_authenticator("PasswordAuthenticator".to_string())
        .build()
        .serialize()
        .unwrap()
}

fn build_auth_success(stream: u16) -> Vec<u8> {
    FrameBuilder::default()
        .set_stream(stream)
        .auth_success_builder()
        .build()
        .serialize()
        .unwrap()
}

fn build_svr_err(msg: &str, stream: u16) -> Frame {
    FrameBuilder::default()
        .set_stream(stream)
        .error_builder(ErrorCode::Server, msg)
        .build()
}

fn if_svr_err_throw(res: io::Result<usize>, stream: u16) -> Result<(), Frame> {
    res.map_err(|e| {
        build_svr_err(
            format!("Error interno del servidor: {}", e).as_str(),
            stream,
        )
    })?;
    Ok(())
}

fn map_srlz_err(res: Result<Vec<u8>, ErrorBody>, stream: u16) -> Result<Vec<u8>, Frame> {
    res.map_err(|e| {
        build_svr_err(
            format!("Error interno del servidor: {}", e).as_str(),
            stream,
        )
    })
}

// (role, password, superuser, login);
fn authenticate_user(
    usr: &str,
    psw: &str,
    data_path: &str,
    query_handler: &mut QueryHandler,
) -> Authentication {
    let path = format!("{}/system_auth/roles/{}.csv", data_path, usr);
    debug(&path);
    let file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return Authentication::UserDoesNotExist,
    };
    let mut reader = BufReader::new(file);
    let mut user = String::new();

    if reader.read_line(&mut user).is_err() {
        return Authentication::UserDoesNotExist;
    }

    let user_info = match serde_json::from_str::<Line>(&user) {
        Ok(info) => info,
        Err(_) => return Authentication::InvalidUser,
    };

    let info = match user_info.get_cell_values(1) {
        Some((v, _)) => v,
        None => return Authentication::InvalidUser,
    };
    if let Some(stored_value) = info {
        let result = verify_password(&stored_value, psw);
        if result == Authentication::Ok {
            let login = match user_info.get_cell(3) {
                Some(cell) => cell.value == Some("true".to_string()),
                None => return Authentication::InvalidUser,
            };
            if !login {
                return Authentication::CannotLogin;
            }
            let superuser = match user_info.get_cell(2) {
                Some(cell) => cell.value == Some("true".to_string()),
                None => return Authentication::InvalidUser,
            };
            query_handler.set_permissions(superuser);
            return Authentication::Ok;
        }
        result
    } else {
        Authentication::InvalidUser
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

fn from_hex(hex: &str) -> Result<Vec<u8>, Authentication> {
    if hex.len() % 2 != 0 {
        return Err(Authentication::IncorrectPassword);
    }

    (0..hex.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| Authentication::IncorrectPassword)
        })
        .collect()
}

fn verify_password(stored_value: &str, password: &str) -> Authentication {
    let parts: Vec<&str> = stored_value.split(" : ").collect();
    if parts.len() != 2 {
        return Authentication::IncorrectPassword;
    }

    let stored_salt_hex = parts[0];
    let stored_hash = parts[1];

    let salt = match from_hex(stored_salt_hex) {
        Ok(v) => v,
        Err(_) => return Authentication::IncorrectPassword,
    };
    let hash = hash_password(password, &salt);

    if hash == stored_hash {
        return Authentication::Ok;
    }
    Authentication::IncorrectPassword
}

/// Serializa y envía un objeto a través de un flujo de datos.
///
/// # Parámetros
///
/// * `stream` - Flujo de datos
/// * `data` - Objeto a serializar y enviar
pub fn serialize_and_send<T: Serialize, S: Write>(stream: &mut S, data: &T) {
    let json_data = serde_json::to_string(data).unwrap();
    stream.write_all(json_data.as_bytes()).unwrap();
    stream.write_all(b"\n").unwrap();
}

/// Deserializa un objeto a partir de un flujo de datos.
///
/// # Parámetros
///
/// * `stream` - Flujo de datos
///
/// # Retorna
///
/// * `T` - Objeto deserializado
pub fn deserialize_from_stream<T: for<'de> Deserialize<'de>, S: io::Read>(stream: &mut S) -> T {
    let mut reader = BufReader::new(stream);
    let mut buffer = String::new();
    reader.read_line(&mut buffer).unwrap();
    let deserialized = serde_json::from_str(buffer.trim()).unwrap();
    deserialized
}

/// Loguea una acción del servidor
///
/// Esta función guarda la acción realizada por el servidor en un archivo de log, incluyendo la hora en la que se realizó, es decir, la hora actual.
///
/// # Parámetros
///
/// * `message` - Mensaje a guardar en el log
pub fn log(message: &str, data_path: &Path) {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let total_secs = now.as_secs();
    let nanos = now.subsec_nanos();
    let millis = nanos / 1_000_000;

    let hours = ((total_secs / 3600) as i64 % 24) - 3;
    let hours = if hours < 0 { hours + 24 } else { hours };
    let minutes = (total_secs / 60) % 60;
    let seconds = total_secs % 60;

    println!(
        "\x1b[36m<{:02}:{:02}:{:02}:{:03}> \x1b[0m- {}",
        hours, minutes, seconds, millis, message
    );
    write_log(
        format!(
            "<{:02}:{:02}:{:02}:{:03}> - {}",
            hours, minutes, seconds, millis, message
        )
        .as_str(),
        data_path.to_path_buf(),
    );
}

pub fn log_err(message: &str, data_path: &Path) {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let total_secs = now.as_secs();
    let nanos = now.subsec_nanos();
    let millis = nanos / 1_000_000;

    let hours = ((total_secs / 3600) as i64 % 24) - 3;
    let hours = if hours < 0 { hours + 24 } else { hours };
    let minutes = (total_secs / 60) % 60;
    let seconds = total_secs % 60;

    println!(
        "\x1b[31m<{:02}:{:02}:{:02}:{:03}> \x1b[0m- {}",
        hours, minutes, seconds, millis, message
    );
    write_log(
        format!(
            "<{:02}:{:02}:{:02}:{:03}> - {}",
            hours, minutes, seconds, millis, message
        )
        .as_str(),
        data_path.to_path_buf(),
    );
}

fn write_log(msg: &str, mut data_path: PathBuf) {
    data_path.push("log");
    data_path.set_extension("txt");
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(&data_path)
        .unwrap();
    writeln!(file, "{}", msg).unwrap();
}

pub fn debug(message: &str) {
    if !DEBUG {
        return;
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let total_secs = now.as_secs();
    let nanos = now.subsec_nanos();
    let millis = nanos / 1_000_000;

    let hours = ((total_secs / 3600) as i64 % 24) - 3;
    let hours = if hours < 0 { hours + 24 } else { hours };
    let minutes = (total_secs / 60) % 60;
    let seconds = total_secs % 60;

    println!(
        "\x1b[32m<{:02}:{:02}:{:02}:{:03}> \x1b[0m- {}",
        hours, minutes, seconds, millis, message
    );
}

fn response_is_err(frame: &mut Frame) -> bool {
    let clone = frame.serialize().unwrap();
    let response = deserialize(&mut Cursor::new(clone)).unwrap();
    if let FrameAdapter::Error(_) = FrameAdapter::new(response) {
        return true;
    }
    false
}
