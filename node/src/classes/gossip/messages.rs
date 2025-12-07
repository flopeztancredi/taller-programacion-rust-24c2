use native_protocol::{
    adapter::QueryAdapter,
    builder::{CQLValue, ResultKind},
    deserialize, Frame, FrameAdapter, FrameBuilder,
};
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    io::{Cursor, Read},
    path::PathBuf,
};

use crate::{
    classes::{
        debug, deserialize_from_stream,
        errors::NodeError,
        schema::PartitionInfo,
        states::{Digest, EndPointState},
    },
    query_handler::{
        global_enums::{columns::TableData, Keyspace},
        QueryHandler,
    },
};

// ----------------------------------------  Message Type -----------------------------------------------------------

pub const SYN: u8 = 0x00;
pub const ACK: u8 = 0x01;
pub const ACK2: u8 = 0x02;
pub const CLIENT: u8 = 0x03;
pub const END: u8 = 0x04;
pub const RESPOND: u8 = 0x05;
pub const DONT_RESPOND: u8 = 0x06;
pub const HASH_DIGEST: u8 = 0x07;
pub const ERR_FRAME: u8 = 0x08;
pub const READ_REPAIR: u8 = 0x09;
pub const READ_REPAIR_RESULT: u8 = 0x0A;
pub const EMPTY: u8 = 0x0B;
pub const NEW_NODE: u8 = 0x0C;
pub const PARTITIONS: u8 = 0x0D;
pub const KILL_NODE: u8 = 0x0E;
pub const NODE_TOOL: u8 = 0xFF;

/// Message Type
///
/// Este enum representa los tipos de mensajes que se pasan en el protocolo GOSSIP
#[derive(Debug)]
pub enum MessageType {
    Syn(Vec<Digest>),
    Ack((Vec<EndPointState>, Vec<Digest>)),
    Ack2(Vec<EndPointState>),
    Client(Vec<u8>),
    NodeTool(Vec<u8>),
    NewNode,
    KillNode(String),
    Partitions(Vec<PartitionInfo>),
    Empty,
}

/// Message
///
/// Esta estructura deserializa mensajes que son transimidos por el protocolo GOSSIP y devuelve una variante
/// del enum MessageType según el tipo de mensaje
pub struct Message;
impl Message {
    /// Deserializa un mensaje
    pub fn from<S>(stream: &mut S, data_path: PathBuf) -> Result<MessageType, NodeError>
    where
        S: Read,
    {
        let mut connection_type = [0u8; 1];
        stream
            .read_exact(&mut connection_type)
            .map_err(|_e| NodeError::GossipConnectionError)?;
        match connection_type[0] {
            SYN => Ok(MessageType::Syn(SynMessage::deserialize(stream)?)),
            ACK => Ok(MessageType::Ack(AckMessage::deserialize(stream)?)),
            ACK2 => Ok(MessageType::Ack2(Ack2Message::deserialize(stream)?)),
            CLIENT => Message::client(stream, data_path),
            READ_REPAIR => Message::read_repair(stream, data_path),
            READ_REPAIR_RESULT => Message::read_repair_result(stream, data_path),
            NODE_TOOL => Message::node_tool(stream),
            NEW_NODE => Ok(MessageType::NewNode),
            KILL_NODE => Ok(MessageType::KillNode(deserialize_from_stream(stream))),
            PARTITIONS => Message::get_partitions(stream),
            _ => Err(NodeError::GossipProtocolError),
        }
    }

    fn get_partitions<S: Read>(stream: &mut S) -> Result<MessageType, NodeError> {
        let partitions: Vec<PartitionInfo> = deserialize_from_stream(stream);
        Ok(MessageType::Partitions(partitions))
    }

    fn node_tool<S>(stream: &mut S) -> Result<MessageType, NodeError>
    where
        S: Read,
    {
        let mut command = [0u8; 1];
        stream.read_exact(&mut command).unwrap();
        Ok(MessageType::NodeTool(command.to_vec()))
    }

    fn client<S>(stream: &mut S, data_path: PathBuf) -> Result<MessageType, NodeError>
    where
        S: Read,
    {
        let mut expect_response = [0u8; 1];
        stream
            .read_exact(&mut expect_response)
            .map_err(|_e| NodeError::GossipConnectionError)?;
        let frame = deserialize(stream).unwrap();
        match FrameAdapter::new(frame) {
            FrameAdapter::Query(query_adapter) => {
                let mut response = get_response(query_adapter, data_path);
                match expect_response[0] {
                    RESPOND => {
                        debug("ENVIANDO RESPUESTA");
                        Ok(MessageType::Client(response.serialize().unwrap()))
                    }
                    HASH_DIGEST => {
                        debug("ENVIANDO HASH DIGEST");
                        let mut if_err = response.serialize().unwrap();
                        if let Some(res) = hash_digest(response) {
                            return Ok(MessageType::Client(res));
                        }
                        if_err.insert(0, ERR_FRAME);
                        Ok(MessageType::Client(if_err))
                    }
                    _ => {
                        debug("NO SE PIDIO RESPUESTA");
                        Ok(MessageType::Empty)
                    }
                }
            }
            _ => Err(NodeError::GossipProtocolError),
        }
    }

    /// Realiza la reparación de una tabla luego de una lectura fallida
    fn read_repair<S>(stream: &mut S, data_path: PathBuf) -> Result<MessageType, NodeError>
    where
        S: Read,
    {
        let frame = deserialize(stream).unwrap();
        if let FrameAdapter::Query(query_adapter) = FrameAdapter::new(frame) {
            let mut query_handler = QueryHandler::new(data_path);
            if let Some(ks) = query_adapter.get_keyspace() {
                let keyspace = Keyspace::new(ks.to_string(), 0);
                query_handler.set_session_keyspace(Some(keyspace));
            }
            query_handler.set_query(query_adapter.get_query().to_string());
            let table_data = query_handler.get_partition().unwrap();
            let mut bytes = serde_json::to_vec(&table_data)
                .map_err(|_| NodeError::ReadRepairError)
                .unwrap();
            let len = bytes.len() as u16;
            let be_bytes = len.to_be_bytes();
            bytes.insert(0, be_bytes[0]);
            bytes.insert(1, be_bytes[1]);
            return Ok(MessageType::Client(bytes));
        }
        Err(NodeError::GossipProtocolError)
    }

    /// Devuelve el resultado de la reparación de una tabla
    fn read_repair_result<S>(stream: &mut S, data_path: PathBuf) -> Result<MessageType, NodeError>
    where
        S: Read,
    {
        let mut buff_len = [0u8; 2];
        stream.read_exact(&mut buff_len).unwrap();
        let len = u16::from_be_bytes(buff_len);
        let mut table_data_bytes = vec![0u8; len as usize];
        stream.read_exact(&mut table_data_bytes).unwrap();
        let table_data: TableData = serde_json::from_slice(&table_data_bytes).unwrap();
        debug(format!("REPARANDO TABLA: {} ...", table_data.get_path()).as_str());
        QueryHandler::repair_partition(table_data, &data_path).unwrap();
        debug("TABLA REPARADA DE FORMA EXITOSA");
        Ok(MessageType::Empty)
    }
}

fn get_response(query_adapter: QueryAdapter, data_path: PathBuf) -> Frame {
    let mut query_handler = QueryHandler::new(data_path);
    if let Some(ks) = query_adapter.get_keyspace() {
        let keyspace = Keyspace::new(ks.to_string(), 0);
        query_handler.set_session_keyspace(Some(keyspace));
    }
    query_handler.set_query(query_adapter.get_query().to_string());
    query_handler.set_timestamp(query_adapter.get_timestamp());
    match query_handler.handle_query() {
        Ok(frame) => frame,
        Err(frame) => frame,
    }
}

fn hash_digest(frame: Frame) -> Option<Vec<u8>> {
    let mut result = vec![];
    let mut hasher = DefaultHasher::new();
    if let FrameAdapter::Result(result_adapter) = FrameAdapter::new(frame) {
        if result_adapter.kind() != ResultKind::Rows {
            return Some(vec![HASH_DIGEST, 0x00]);
        }
        let rows = result_adapter.get_rows().unwrap();
        for row in rows {
            for value in row {
                match value {
                    CQLValue::Ascii(value) => value.hash(&mut hasher),
                    CQLValue::Bigint(value) => value.hash(&mut hasher),
                    CQLValue::Blob(vec) => vec.hash(&mut hasher),
                    CQLValue::Boolean(value) => value.hash(&mut hasher),
                    CQLValue::Counter(value) => value.hash(&mut hasher),
                    CQLValue::Decimal(value) => format!("{}", value).hash(&mut hasher),
                    CQLValue::Double(value) => format!("{}", value).hash(&mut hasher),
                    CQLValue::Float(value) => format!("{}", value).hash(&mut hasher),
                    CQLValue::Int(value) => value.hash(&mut hasher),
                    CQLValue::Text(value) => value.hash(&mut hasher),
                    CQLValue::Timestamp(date_time) => date_time.hash(&mut hasher),
                    CQLValue::Uuid(value) => value.hash(&mut hasher),
                    CQLValue::Varchar(value) => value.hash(&mut hasher),
                    CQLValue::Varint(value) => value.hash(&mut hasher),
                    CQLValue::Timeuuid(value) => value.hash(&mut hasher),
                    CQLValue::Inet(vec) => vec.hash(&mut hasher),
                    CQLValue::Date(naive_date) => naive_date.hash(&mut hasher),
                    CQLValue::Time(naive_time) => naive_time.hash(&mut hasher),
                    CQLValue::Smallint(value) => value.hash(&mut hasher),
                    CQLValue::Tinyint(value) => value.hash(&mut hasher),
                    CQLValue::Duration(value) => value.hash(&mut hasher),
                    CQLValue::List(vec) => format!("{:?}", vec).hash(&mut hasher),
                    CQLValue::Set(vec) => format!("{:?}", vec).hash(&mut hasher),
                    CQLValue::Udt(hash_map) => format!("{:?}", hash_map).hash(&mut hasher),
                    CQLValue::Tuple(vec) => format!("{:?}", vec).hash(&mut hasher),
                    CQLValue::Null => (),
                }
            }
        }
    } else {
        return None;
    }
    result.push((hasher.finish() % 256) as u8);
    result.insert(0, result.len() as u8);
    result.insert(0, HASH_DIGEST);
    Some(result)
}

/// Client Response
///
/// Esta estructura permite armar una respuesta a un cliente
///
/// # Atributos
///
/// * `frame` - Frame de la respuesta
/// * `hash_digest` - Hash de la respuesta
///
/// # Métodos
///
/// * `new` - Constructor de la estructura
/// * `set_frame` - Setea el frame de la respuesta
/// * `push_hash_digest` - Agrega un hash digest a la respuesta
/// * `needs_repair` - Verifica si la respuesta necesita reparación
#[derive(Debug)]
pub struct ClientResponse {
    frame: Frame,
    hash_digest: Vec<Vec<u8>>,
}

impl ClientResponse {
    /// Constructor de la estructura
    pub fn new() -> Self {
        ClientResponse {
            frame: FrameBuilder::default()
                .result_builder(native_protocol::builder::ResultKind::Void)
                .build(),
            hash_digest: vec![],
        }
    }

    /// Setea el frame de la respuesta
    pub fn set_frame(&mut self, frame: Frame) {
        self.frame = frame;
    }

    /// Agrega un hash digest a la respuesta
    pub fn push_hash_digest(&mut self, value: Vec<u8>) {
        self.hash_digest.push(value);
    }

    /// Verifica si la respuesta necesita reparación
    pub fn needs_repair(&mut self) -> bool {
        let aux_frame = deserialize(&mut Cursor::new(self.frame.serialize().unwrap())).unwrap();
        if let Some(frame_hashed) = hash_digest(aux_frame) {
            debug(format!("HASH DIGEST: {:?}", frame_hashed).as_str());
            for hash in &self.hash_digest {
                debug(format!("HASH: {:?}", hash).as_str());
                if *hash != frame_hashed[2..] {
                    return true;
                }
            }
        }
        false
    }

    /// Devuelve el frame de la respuesta
    pub fn frame(self) -> Frame {
        self.frame
    }
}

// ----------------------------------------  SYN  -----------------------------------------------------------

/// Syn Message
///
/// Esta estructura permite tanto armar un mensaje de tipo SYN como deserializarlo
pub struct SynMessage;
impl SynMessage {
    pub fn build(body: Vec<EndPointState>) -> Vec<u8> {
        let mut res: Vec<u8> = vec![SYN, body.len() as u8];
        for endpointstate in body {
            res.extend_from_slice(&endpointstate.serialize_digest());
        }
        res
    }
    pub fn deserialize<S>(stream: &mut S) -> Result<Vec<Digest>, NodeError>
    where
        S: Read,
    {
        let mut len = [0u8; 1];
        let mut res: Vec<Digest> = vec![];
        stream
            .read_exact(&mut len)
            .map_err(|_e| NodeError::GossipConnectionError)?;
        let len = len[0] as usize;
        for _ in 0..len {
            res.push(EndPointState::deserialize_digest(stream));
        }
        Ok(res)
    }
}

// ----------------------------------------  ACK  -----------------------------------------------------------

/// Ack Message
///
/// Esta estructura permite tanto armar un mensaje de tipo ACK como deserializarlo
pub struct AckMessage;
impl AckMessage {
    pub fn build(update: Vec<EndPointState>, request: Vec<Digest>) -> Vec<u8> {
        let mut res: Vec<u8> = vec![ACK, update.len() as u8];
        for ep in update {
            res.extend_from_slice(&ep.serialize());
        }
        res.push(request.len() as u8);
        for dig in request {
            res.extend_from_slice(&dig.serialize());
        }
        res
    }

    pub fn deserialize(
        stream: &mut dyn Read,
    ) -> Result<(Vec<EndPointState>, Vec<Digest>), NodeError> {
        let mut len = [0u8; 1];
        let mut update: Vec<EndPointState> = vec![];
        let mut send: Vec<Digest> = vec![];
        stream
            .read_exact(&mut len)
            .map_err(|_e| NodeError::GossipConnectionError)?;
        let len_update = len[0] as usize;
        for _ in 0..len_update {
            let ep = EndPointState::deserialize(stream);
            update.push(ep);
        }
        let mut len = [0u8; 1];
        stream
            .read_exact(&mut len)
            .map_err(|_e| NodeError::GossipConnectionError)?;
        let len_send = len[0] as usize;
        for _ in 0..len_send {
            let dig = Digest::deserialize(stream);
            send.push(dig);
        }
        Ok((update, send))
    }
}

// ----------------------------------------  ACK2  ----------------------------------------------------------

/// Ack2 Message
///
/// Esta estructura permite tanto armar un mensaje de tipo ACK2 como deserializarlo
pub struct Ack2Message;
impl Ack2Message {
    pub fn build(body: Vec<EndPointState>) -> Vec<u8> {
        let mut res: Vec<u8> = vec![ACK2, body.len() as u8];
        for endpointstate in body {
            res.extend_from_slice(&endpointstate.serialize());
        }
        res
    }
    pub fn deserialize(stream: &mut dyn Read) -> Result<Vec<EndPointState>, NodeError> {
        let mut len = [0u8; 1];
        let mut res: Vec<EndPointState> = vec![];
        stream
            .read_exact(&mut len)
            .map_err(|_e| NodeError::GossipConnectionError)?;
        let len = len[0] as usize;
        for _ in 0..len {
            res.push(EndPointState::deserialize(stream));
        }
        Ok(res)
    }
}
