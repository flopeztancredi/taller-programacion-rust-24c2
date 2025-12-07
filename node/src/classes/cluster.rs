use crate::classes::states::EndPointState;
use std::{
    collections::{HashMap, HashSet},
    io::Write,
    net::TcpStream,
    path::PathBuf,
    process,
    sync::{Arc, Mutex},
};

use super::{
    debug,
    gossip::messages::{Ack2Message, AckMessage, MessageType, KILL_NODE, PARTITIONS},
    hashring::HashRing,
    log, log_err,
    schema::{DataBaseSchema, PartitionInfo},
    serialize_and_send,
    states::{Digest, Status},
};

/// Cluster EndPoint States
///
/// Esta estructura permite almacenar los EndPoint State del cluster y actualizarlos mediante el procesamiento de los mensajes
/// del protocolo Gossip
///
/// # Atributos
///
/// * `local_address` - Dirección del nodo local
/// * `hash` - Mapa que almacena los EndPoint State
/// * `hashring` - Anillo de hash que almacena los nodos del cluster
///
/// # Métodos
///
/// * `new` - Constructor de la estructura
/// * `_contains` - Verifica si un EndPoint State está contenido en el mapa
/// * `set_status` - Setea el status de un EndPoint State
/// * `get_endpointstates` - Obtiene los EndPoint State del cluster
/// * `update_local_version` - Actualiza la versión del EndPoint State local
/// * `insert` - Inserta un EndPoint State en el mapa
/// * `update_endpoinstates` - Actualiza los EndPoint State del cluster
/// * `digest_syn` - Procesa un mensaje Syn
/// * `digest_ack` - Procesa un mensaje Ack
/// * `digest_ack2` - Procesa un mensaje Ack2
/// * `get_nodes_by_pk` - Obtiene los nodos que contienen una clave de partición
/// * `send_cluster` - Envía los EndPoint State del cluster mediante un flujo de datos
/// * `send_hashring` - Envía el anillo de hash del cluster mediante un flujo de datos
pub struct ClusterEndPointStates {
    local_address: String,
    data_path: PathBuf,
    hash: Arc<Mutex<HashMap<String, EndPointState>>>,
    hashring: Arc<Mutex<HashRing>>,
}

impl Clone for ClusterEndPointStates {
    fn clone(&self) -> Self {
        Self {
            local_address: self.local_address.clone(),
            data_path: self.data_path.clone(),
            hash: Arc::clone(&self.hash),
            hashring: Arc::clone(&self.hashring),
        }
    }
}

impl ClusterEndPointStates {
    /// Constructor de la estructura
    pub fn new(local_address: String, data_path: PathBuf) -> Self {
        let mut hashring = HashRing::new();
        let mut hash = HashMap::new();
        hash.insert(
            local_address.to_string(),
            EndPointState::new(local_address.to_string()),
        );
        hashring.add_node(&local_address, "INICIANDO CLUSTER", &data_path);
        ClusterEndPointStates {
            local_address,
            data_path,
            hash: Arc::new(Mutex::new(hash)),
            hashring: Arc::new(Mutex::new(hashring)),
        }
    }

    pub fn get_data_path(&self) -> PathBuf {
        self.data_path.clone()
    }

    pub fn get_local_address(&self) -> String {
        self.local_address.to_string()
    }

    /// Verifica si un EndPoint State está contenido en el mapa
    pub fn _contains(&self, k: &String) -> bool {
        let lock = self.hash.lock().unwrap();
        lock.contains_key(k)
    }

    pub fn remove_node(&mut self, k: &String) {
        let mut hash = self.hash.lock().unwrap();
        let mut hashring = self.hashring.lock().unwrap();
        hash.remove(k);
        hashring.remove_node(k, "REMOVIENDO DEFINITIVAMENTE AL NODO", &self.data_path);
    }

    /// Setea el status de un EndPoint State
    pub fn set_status(&self, ip: String, status: Status) {
        let mut lock = self.hash.lock().unwrap();
        if let Some(node) = lock.get_mut(&ip) {
            node.set_status(status);
        }
    }

    /// Obtiene los EndPoint State del cluster
    pub fn get_endpointstates(&self) -> Vec<EndPointState> {
        let lock = self.hash.lock().unwrap();
        lock.values().cloned().collect()
    }

    /// Actualiza la versión del EndPoint State local
    pub fn update_local_version(&self) {
        let mut lock = self.hash.lock().unwrap();
        if let Some(local) = lock.get_mut(&self.local_address) {
            local.update_version();
        }
    }

    /// Inserta un EndPoint State en el mapa
    pub fn insert(&self, k: String, v: EndPointState, msg: &str) {
        if k == self.local_address {
            return;
        }
        let mut lock = self.hash.lock().unwrap();
        let mut ring = self.hashring.lock().unwrap();
        ring.add_node(&k, msg, &self.data_path);
        lock.insert(k, v);
    }

    /// Actualiza los EndPoint State del cluster
    pub fn update_endpoinstates(&mut self, message: MessageType) -> Option<Vec<u8>> {
        match message {
            MessageType::Syn(vec) => Some(self.digest_syn(vec)),
            MessageType::Ack((updates, requests)) => Some(self.digest_ack(updates, requests)),
            MessageType::Ack2(updates) => {
                self.digest_ack2(updates);
                None
            }
            _ => None,
        }
    }

    fn digest_syn(&self, vec: Vec<Digest>) -> Vec<u8> {
        let mut send_update = vec![];
        let mut request_update = vec![];
        let mut visited: HashMap<String, bool> = HashMap::new();
        let hash = self.hash.lock().unwrap();
        for digest in vec {
            visited.insert(digest.get_ip(), true);
            if let Some(actual_ep) = hash.get(&digest.get_ip()) {
                match actual_ep.get_version().cmp(&digest.get_version()) {
                    std::cmp::Ordering::Less => {
                        request_update.push(actual_ep.get_digest());
                    }
                    std::cmp::Ordering::Greater => {
                        send_update.push(actual_ep.clone());
                    }
                    _ => (),
                }
            } else {
                request_update.push(digest);
            }
        }
        for (ip, endpoint) in hash.clone().into_iter() {
            if !visited.contains_key(&ip) {
                send_update.push(endpoint.clone());
            }
        }
        AckMessage::build(send_update, request_update)
    }

    fn digest_ack(&mut self, updates: Vec<EndPointState>, requests: Vec<Digest>) -> Vec<u8> {
        let res: Vec<EndPointState> = {
            let mut result = vec![];
            let mut hash = self.hash.lock().unwrap();
            for dig in requests {
                if let Some(actual_ep) = hash.get_mut(&dig.get_ip()) {
                    result.push(actual_ep.clone());
                }
            }
            result
        };
        let new_nodes = {
            let mut res = vec![];
            let mut hash = self.hash.lock().unwrap();
            for ep in updates {
                if hash.get_mut(&ep.get_ip()).is_some() {
                    hash.insert(ep.get_ip(), ep);
                } else {
                    hash.insert(ep.get_ip(), ep.clone());
                    res.push(ep.get_ip());
                }
            }
            res
        };
        for new_node in new_nodes {
            self.add_new_node(&new_node, "ACK");
        }
        Ack2Message::build(res)
    }

    fn digest_ack2(&mut self, updates: Vec<EndPointState>) {
        let new_nodes = {
            let mut res = vec![];
            let mut hash = self.hash.lock().unwrap();
            for ep in updates {
                if hash.get_mut(&ep.get_ip()).is_some() {
                    hash.insert(ep.get_ip(), ep);
                } else {
                    hash.insert(ep.get_ip(), ep.clone());
                    res.push(ep.get_ip());
                }
            }
            res
        };
        for new_node in new_nodes {
            self.add_new_node(&new_node, "ACK2");
        }
    }

    /// Obtiene los nodos que contienen una clave de partición
    pub fn get_nodes_by_pk(&self, k: &str, rf: i32) -> Option<Vec<String>> {
        let ring = self.hashring.lock().unwrap();
        ring.get_nodes(k, rf)
    }

    /// Envía los EndPoint State del cluster mediante un flujo de datos
    pub fn send_cluster<S>(&self, stream: &mut S)
    where
        S: Write,
    {
        let hash = self.hash.lock().unwrap();
        let mut res: Vec<EndPointState> = vec![];
        for (_, ep) in hash.clone().into_iter() {
            res.push(ep);
        }
        serialize_and_send(stream, &res);
    }

    /// Envía el anillo de hash del cluster mediante un flujo de datos
    pub fn send_hashring<S>(&self, stream: &mut S)
    where
        S: Write,
    {
        let ring = self.hashring.lock().unwrap();
        let mut res: HashSet<String> = HashSet::new();
        for value in ring._iter() {
            res.insert(value.1.to_string());
        }
        serialize_and_send(stream, &res);
    }

    fn add_new_node(&mut self, new_node: &str, msg: &str) {
        match TcpStream::connect(new_node) {
            Ok(mut stream) => {
                stream
                    .write(&[PARTITIONS])
                    .map_err(|_| self.set_status(new_node.to_string(), Status::Down))
                    .unwrap();
                serialize_and_send(&mut stream, &self.get_partitions_info(new_node, msg))
            }
            Err(_) => self.set_status(new_node.to_string(), Status::Down),
        };
    }

    fn get_partitions_info(&mut self, new_node: &str, msg: &str) -> Vec<PartitionInfo> {
        let mut hashring = self.hashring.lock().unwrap();
        hashring.add_node(new_node, msg, &self.data_path);
        let schema = DataBaseSchema::from(&mut self.data_path.clone());
        let mut total_partitions: Vec<PartitionInfo> = vec![];
        for partition in schema.iter_partitions(&mut self.data_path.clone()) {
            let partition_nodes = hashring
                .get_nodes(&partition.name(), partition.get_rf())
                .unwrap();
            if !partition_nodes.contains(&self.local_address)
                && partition_nodes.contains(&new_node.to_string())
            {
                debug(
                    format!(
                        "{} => {}, PASANDOLE LA PARTITON: {}",
                        self.local_address,
                        new_node,
                        partition.name()
                    )
                    .as_str(),
                );
                let mut data_path = self.data_path.clone();
                data_path.push(partition.get_relative_path());
                if let Err(e) = std::fs::remove_file(&data_path) {
                    log_err(
                        format!("ERROR AL ELIMINAR LA TABLA EN {:?}: {}", data_path, e).as_str(),
                        &self.get_data_path(),
                    );
                } else {
                    log(
                        format!("TABLA ELIMINADA EN {:?}", data_path).as_str(),
                        &self.data_path,
                    );
                }
                total_partitions.push(partition);
            }
        }
        total_partitions
    }

    pub fn kill_self(&mut self, msg: &str) {
        let mut hashring = self.hashring.lock().unwrap();
        let cluster = self.hash.lock().unwrap();
        let schema = DataBaseSchema::from(&mut self.data_path.clone());
        let mut partition_nodes_before_kill: Vec<Vec<String>> = vec![];
        let partitions = schema.iter_partitions(&mut self.data_path.clone());
        for partition in &partitions {
            partition_nodes_before_kill.push(
                hashring
                    .get_nodes(&partition.name(), partition.get_rf())
                    .unwrap(),
            );
        }
        hashring.remove_node(&self.local_address, msg, &self.data_path);
        for (i, partition) in partitions.iter().enumerate() {
            let partition_nodes = hashring
                .get_nodes(&partition.name(), partition.get_rf())
                .unwrap();
            for node_after_kill in partition_nodes {
                if !partition_nodes_before_kill[i].contains(&node_after_kill) {
                    debug(
                        format!(
                            "{} => {}, PASANDOLE LA PARTITON: {}",
                            self.local_address,
                            &node_after_kill,
                            partition.name()
                        )
                        .as_str(),
                    );
                    let mut data_path = self.data_path.clone();
                    data_path.push(partition.get_relative_path());
                    if let Err(e) = std::fs::remove_file(&data_path) {
                        log_err(
                            format!("ERROR AL ELIMINAR LA TABLA EN {:?}: {}", data_path, e)
                                .as_str(),
                            &self.get_data_path(),
                        );
                    } else {
                        log(
                            format!("TABLA ELIMINADA EN {:?}", data_path).as_str(),
                            &self.data_path,
                        );
                    }
                    if let Ok(mut stream) = TcpStream::connect(&node_after_kill) {
                        let _ = stream.write(&[PARTITIONS]).unwrap();
                        serialize_and_send(&mut stream, &vec![partition])
                    };
                }
            }
        }
        let ip = self.local_address.to_string();
        for ep in cluster.values() {
            if let Ok(mut stream) = TcpStream::connect(ep.get_ip()) {
                let _ = stream.write(&[KILL_NODE]).unwrap();
                serialize_and_send(&mut stream, &ip.to_string());
            };
        }
        std::fs::remove_dir_all(self.get_data_path()).unwrap();
        process::exit(0);
    }
}
