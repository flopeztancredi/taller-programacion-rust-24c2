use std::{
    fmt::{self, Display, Formatter},
    io::Read,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use super::errors::NodeError;

/// EndPointState
///
/// Esta estructura representa el endpoint-state del nodo
/// Sabe como serializarse y deserializarse
///
/// # Atributos
///
/// * `ip` - Dirección ip del nodo
/// * `heartbeatstate` - Estado del heartbeat del nodo
/// * `applicationstate` - Estado de la aplicación del nodo
///
/// # Métodos
///
/// * `new` - Constructor de la estructura
/// * `from` - Constructor de la estructura a partir de sus componentes
/// * `get_ip` - Retorna la dirección ip del nodo
/// * `get_status` - Retorna el estado del nodo
/// * `get_version` - Retorna la versión del nodo
/// * `get_digest` - Retorna el digest del nodo
/// * `update_version` - Actualiza la versión del nodo
/// * `set_status` - Actualiza el estado del nodo
/// * `serialize_digest` - Serializa el digest
/// * `deserialize_digest` - Deserializa el digest
/// * `serialize` - Serializa el estado completo
/// * `deserialize` - Deserializa el estado completo
/// * `serialize_endpoint` - Serializa la dirección ip
/// * `deserialize_endpoint` - Deserializa la dirección ip
/// * `serialize_endpoint` - Serializa la dirección ip
/// * `deserialize_endpoint` - Deserializa la dirección ip
/// * `serialize` - Serializa el estado completo
/// * `deserialize` - Deserializa el estado completo
#[derive(Debug, Serialize, Deserialize)]
pub struct EndPointState {
    ip: String,
    heartbeatstate: HeartBeatState,
    applicationstate: ApplicationState,
}

impl Clone for EndPointState {
    fn clone(&self) -> Self {
        Self {
            ip: self.ip.clone(),
            heartbeatstate: self.heartbeatstate.clone(),
            applicationstate: self.applicationstate.clone(),
        }
    }
}

impl EndPointState {
    /// Constructor de la estructura
    pub fn new(ip: String) -> EndPointState {
        EndPointState {
            ip,
            heartbeatstate: HeartBeatState::default(),
            applicationstate: ApplicationState::default(),
        }
    }

    /// Constructor de la estructura a partir de sus componentes
    pub fn from(
        ip: String,
        heartbeatstate: HeartBeatState,
        applicationstate: ApplicationState,
    ) -> EndPointState {
        EndPointState {
            ip,
            heartbeatstate,
            applicationstate,
        }
    }

    /// Retorna la dirección ip del nodo
    pub fn get_ip(&self) -> String {
        self.ip.to_string()
    }

    /// Retorna el estado del nodo
    pub fn get_status(&self) -> Status {
        self.applicationstate.status.clone()
    }

    /// Retorna la versión del nodo
    pub fn get_version(&self) -> u64 {
        self.heartbeatstate.get_version()
    }

    /// Retorna el digest del nodo
    pub fn get_digest(&self) -> Digest {
        Digest {
            ip: self.get_ip(),
            heartbeatstate: self.heartbeatstate.clone(),
        }
    }

    /// Actualiza la versión del nodo
    pub fn update_version(&mut self) {
        self.heartbeatstate.version += 1;
    }

    /// Actualiza el estado del nodo
    pub fn set_status(&mut self, status: Status) {
        self.applicationstate.status = status;
    }

    /// Serializa el digest
    pub fn serialize_digest(&self) -> Vec<u8> {
        let mut res = vec![];
        res.extend_from_slice(&self.serialize_endpoint());
        res.extend_from_slice(&self.heartbeatstate.serialize());
        res
    }

    /// Deserializa el digest
    pub fn deserialize_digest(stream: &mut dyn Read) -> Digest {
        let ip = EndPointState::deserialize_endpoint(stream);
        let heartbeatstate = HeartBeatState::deserialize(stream);
        Digest { ip, heartbeatstate }
    }

    /// Serializa el estado completo
    pub fn serialize(&self) -> Vec<u8> {
        let mut res = self.serialize_digest();
        res.extend_from_slice(&self.applicationstate.serialize());
        res
    }

    /// Deserializa el estado completo
    pub fn deserialize(stream: &mut dyn Read) -> EndPointState {
        let (ip, heartbeat) = EndPointState::deserialize_digest(stream).body();
        let application = ApplicationState::deserialize(stream).unwrap();
        EndPointState::from(ip, heartbeat, application)
    }

    /// Serializa la dirección ip
    fn serialize_endpoint(&self) -> Vec<u8> {
        let mut res = vec![];
        let ip_bytes = self.ip.as_bytes();
        res.push(ip_bytes.len() as u8);
        res.extend_from_slice(ip_bytes);
        res
    }

    /// Deserializa la dirección ip
    fn deserialize_endpoint(stream: &mut dyn Read) -> String {
        let mut byte_len = [0u8; 1];
        stream.read_exact(&mut byte_len).unwrap();
        let ip_len = byte_len[0] as usize;

        let mut new_addr = vec![0u8; ip_len];
        stream.read_exact(&mut new_addr).unwrap();
        let peer_address = String::from_utf8_lossy(&new_addr).to_string();
        peer_address
    }
}

/// HeartBeat State
///
/// Esta estructura representa el heartbeat state del nodo
/// Sabe como serializarse y deserializarse
///
/// # Atributos
///
/// * `generation` - Generación del nodo
/// * `version` - Versión del nodo
///
/// # Métodos
///
/// * `new` - Constructor de la estructura
/// * `from` - Constructor de la estructura a partir de sus componentes
/// * `get_version` - Retorna la versión del nodo
/// * `serialize` - Serializa el estado
/// * `deserialize` - Deserializa el estado
/// * `serialize_aux` - Serializador auxiliar del estado
/// * `deserialize_aux` - Deserializador auxiliar del estado
#[derive(Debug, Serialize, Deserialize)]
pub struct HeartBeatState {
    generation: u64,
    version: u64,
}

impl Clone for HeartBeatState {
    fn clone(&self) -> Self {
        Self {
            generation: self.generation,
            version: self.version,
        }
    }
}

impl Default for HeartBeatState {
    fn default() -> Self {
        HeartBeatState {
            generation: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            version: 1,
        }
    }
}

impl HeartBeatState {
    /// Retorna la versión del nodo
    pub fn get_version(&self) -> u64 {
        self.version
    }

    /// Constructor de la estructura a partir de sus componentes
    pub fn from(generation: u64, version: u64) -> HeartBeatState {
        HeartBeatState {
            generation,
            version,
        }
    }

    /// Serializa el estado
    pub fn serialize(&self) -> Vec<u8> {
        let mut res = vec![];
        HeartBeatState::serialize_aux(&mut res, self.generation);
        HeartBeatState::serialize_aux(&mut res, self.version);
        res
    }

    /// Serializador auxiliar del estado
    fn serialize_aux(res: &mut Vec<u8>, data: u64) {
        let data_bytes = data.to_le_bytes();
        res.push(data_bytes.len() as u8);
        res.extend_from_slice(&data_bytes);
    }

    /// Deserializa el estado
    pub fn deserialize(stream: &mut dyn Read) -> HeartBeatState {
        let generation = HeartBeatState::deserialize_aux(stream);
        let version = HeartBeatState::deserialize_aux(stream);
        HeartBeatState::from(generation, version)
    }

    /// Deserializador auxiliar del estado
    fn deserialize_aux(stream: &mut dyn Read) -> u64 {
        let mut len = [0u8; 1];
        stream.read_exact(&mut len).unwrap();
        let len = len[0] as usize;

        let mut data = vec![0u8; len];
        stream.read_exact(&mut data).unwrap();
        u64::from_le_bytes(data.try_into().unwrap())
    }
}

// -----------------------------------------------  ApplicationState  ---------------------------------------------------------

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub enum Status {
    Bootstrap,
    Normal,
    Down,
}

impl Display for Status {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Bootstrap => write!(f, "\x1b[33mBootstrap\x1b[0m"),
            Self::Normal => write!(f, "\x1b[32mNormal\x1b[0m"),
            Self::Down => write!(f, "\x1b[31mDown\x1b[0m"),
        }
    }
}

impl Clone for Status {
    fn clone(&self) -> Self {
        match self {
            Self::Bootstrap => Self::Bootstrap,
            Self::Normal => Self::Normal,
            Self::Down => Self::Down,
        }
    }
}

/// Application State
///
/// Esta estructura representa el application state del nodo
/// Sabe como serializarse y deserializarse
///
/// # Atributos
///
/// * `status` - Estado del nodo
///
/// # Métodos
///
/// * `new` - Constructor de la estructura
/// * `serialize` - Serializa el estado
/// * `deserialize` - Deserializa el estado
#[derive(Debug, Serialize, Deserialize)]
pub struct ApplicationState {
    pub status: Status,
}

impl Clone for ApplicationState {
    fn clone(&self) -> Self {
        Self {
            status: self.status.clone(),
        }
    }
}

impl Default for ApplicationState {
    fn default() -> Self {
        ApplicationState {
            status: Status::Bootstrap,
        }
    }
}

impl ApplicationState {
    // Constructor de la estructura a partir de sus componentes
    pub fn serialize(&self) -> Vec<u8> {
        let mut res = vec![];
        match self.status {
            Status::Bootstrap => res.push(0x00),
            Status::Normal => res.push(0x01),
            Status::Down => res.push(0x02),
        }
        res
    }

    /// Deserializa el estado
    pub fn deserialize(stream: &mut dyn Read) -> Result<ApplicationState, NodeError> {
        let mut status = [0u8; 1];
        stream
            .read_exact(&mut status)
            .map_err(|_e| NodeError::GossipProtocolError)?;
        let status = match status[0] {
            0x00 => Status::Bootstrap,
            0x01 => Status::Normal,
            0x02 => Status::Down,
            _ => return Err(NodeError::GossipProtocolError),
        };
        Ok(ApplicationState { status })
    }
}

// -----------------------------------------------  DIGEST  -------------------------------------------------------

/// Digest
///
/// Esta estructura representa el endpointstate empaquetado
/// Sabe como serializarse y deserializarse
#[derive(Debug)]
pub struct Digest {
    ip: String,
    heartbeatstate: HeartBeatState,
}

impl Digest {
    /// Devuelve el cuerpo del digest
    pub fn body(self) -> (String, HeartBeatState) {
        (self.ip, self.heartbeatstate)
    }

    /// Devuelve la dirección ip del nodo
    pub fn get_ip(&self) -> String {
        self.ip.to_string()
    }

    /// Devuelve la versión del nodo
    pub fn get_version(&self) -> u64 {
        self.heartbeatstate.get_version()
    }

    /// Serializa el endpoint
    fn serialize_endpoint(&self) -> Vec<u8> {
        let mut res = vec![];
        let ip_bytes = self.ip.as_bytes();
        res.push(ip_bytes.len() as u8);
        res.extend_from_slice(ip_bytes);
        res
    }

    /// Deserializa el endpoint
    fn deserialize_endpoint(stream: &mut dyn Read) -> String {
        let mut byte_len = [0u8; 1];
        stream.read_exact(&mut byte_len).unwrap();
        let ip_len = byte_len[0] as usize;

        let mut new_addr = vec![0u8; ip_len];
        stream.read_exact(&mut new_addr).unwrap();
        let peer_address = String::from_utf8_lossy(&new_addr).to_string();
        peer_address
    }

    /// Serializa el digest
    pub fn serialize(&self) -> Vec<u8> {
        let mut res = vec![];
        res.extend_from_slice(&self.serialize_endpoint());
        res.extend_from_slice(&self.heartbeatstate.serialize());
        res
    }

    /// Deserializa el digest
    pub fn deserialize(stream: &mut dyn Read) -> Digest {
        let ip = Digest::deserialize_endpoint(stream);
        let heartbeatstate = HeartBeatState::deserialize(stream);
        Digest { ip, heartbeatstate }
    }
}

// -----------------------------------------------  TEST  ---------------------------------------------------------

#[cfg(test)]
mod test {
    use crate::classes::states::EndPointState;
    use std::io::{Cursor, Read};
    #[test]
    fn test_deserialize_data() {
        let mut test: Vec<u8> = vec![3u8];
        test.extend_from_slice(
            &EndPointState::new("127.0.0.1:8080".to_string()).serialize_endpoint(),
        );
        test.extend_from_slice(
            &EndPointState::new("127.0.0.2:8082".to_string()).serialize_endpoint(),
        );
        test.extend_from_slice(
            &EndPointState::new("127.0.0.3:8084".to_string()).serialize_endpoint(),
        );

        let mut cursor = Cursor::new(test);
        let vec_compare = ["127.0.0.1:8080", "127.0.0.2:8082", "127.0.0.3:8084"];
        let mut length = [0u8; 1];
        cursor.read_exact(&mut length).unwrap();
        for i in 0..(length[0] as usize) {
            let ip = EndPointState::deserialize_endpoint(&mut cursor);
            assert_eq!(vec_compare[i], ip);
        }
        assert_eq!(cursor.position(), cursor.get_ref().len() as u64);
    }
}
