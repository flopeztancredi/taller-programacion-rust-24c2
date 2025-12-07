use native_protocol::{deserialize, Frame};
use rand::{seq::SliceRandom, thread_rng};

use crate::classes::gossip::messages::CLIENT;

use super::{
    cluster::ClusterEndPointStates,
    gossip::{
        managers::GossipSendManager,
        messages::{END, RESPOND, SYN},
        stream::WorkerStream,
    },
    states::Status,
};
use std::{
    collections::HashMap,
    io::Cursor,
    sync::{Arc, Mutex},
};

const ACTIVE_CONNECTIONS: usize = 3;

/// Active Connections
///
/// Esta estructura permite de almacenar las conexiones activas, rotarlas y pasar mensajes a los 'workers' ( [WorkerStream ]) para que estos
/// se lo comuniquen al nodo correspondiente
#[derive(Debug)]
pub struct ActiveConnections {
    hash: Arc<Mutex<HashMap<String, (i32, WorkerStream)>>>,
}

impl Clone for ActiveConnections {
    fn clone(&self) -> Self {
        Self {
            hash: Arc::clone(&self.hash),
        }
    }
}

impl ActiveConnections {
    pub fn new() -> Self {
        ActiveConnections {
            hash: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn insert(&self, k: String, v: WorkerStream) {
        let mut lock = self.hash.lock().unwrap();
        lock.insert(k, (0, v));
    }

    pub fn send_message(
        &self,
        k: String,
        message: Vec<u8>,
        expect_response: bool,
        cluster_endpointstates_clone: &ClusterEndPointStates,
    ) -> Result<(), ()> {
        {
            let mut lock = self.hash.lock().unwrap();
            if let Some((locked, worker_stream)) = lock.get_mut(&k) {
                if expect_response {
                    *locked += 1;
                }
                worker_stream.write(message).map_err(|_| ())?;
                return Ok(());
            }
        }
        if GossipSendManager::add_new_worker(&k, self.clone(), cluster_endpointstates_clone)
            .is_err()
        {
            cluster_endpointstates_clone.set_status(k.to_string(), Status::Down);
        }
        let mut lock = self.hash.lock().unwrap();
        if let Some((locked, worker_stream)) = lock.get_mut(&k) {
            if expect_response {
                *locked += 1;
            }
            worker_stream.write(message).map_err(|_| ())?;
            Ok(())
        } else {
            Err(())
        }
    }

    pub fn read_message(&self, k: String) -> Result<Vec<u8>, ()> {
        let mut lock = self.hash.lock().unwrap();
        if let Some((locked, worker_stream)) = lock.get_mut(&k) {
            *locked -= 1;
            worker_stream.read().map_err(|_| ())
        } else {
            Err(())
        }
    }

    pub fn send_to_all_nodes(
        &self,
        message: Vec<u8>,
        local_address: &String,
        cluster_endpointstates_clone: &ClusterEndPointStates,
    ) -> Vec<Frame> {
        let nodes = cluster_endpointstates_clone.get_endpointstates();
        let mut res = vec![];
        for ep in nodes {
            if ep.get_ip().eq(local_address) {
                continue;
            }
            let mut mnsj = vec![CLIENT, RESPOND];
            mnsj.extend_from_slice(&message);
            if let Ok(()) = self.send_message(
                ep.get_ip(),
                mnsj.to_vec(),
                true,
                cluster_endpointstates_clone,
            ) {
                if let Ok(vec) = self.read_message(ep.get_ip()) {
                    res.push(deserialize(&mut Cursor::new(vec)).unwrap())
                }
            }
        }
        res
    }

    pub fn initiate_gossip(&self) {
        let active_connections_lock = self.hash.lock().unwrap();
        for (_address, (_, node)) in active_connections_lock.iter() {
            if let Ok(()) = node.write(vec![SYN]) {}
        }
    }

    pub fn rotate_connections(
        &self,
        local_address: &String,
        cluster_endpointstates_clone: ClusterEndPointStates,
    ) {
        {
            let mut active_connections_lock = self.hash.lock().unwrap();
            let mut remove = vec![];
            for (address, (locked, sender)) in active_connections_lock.iter_mut() {
                if *locked > 0 {
                    continue;
                }
                if let Ok(()) = sender.write(vec![END]) {
                    remove.push(address.clone());
                }
            }
            for address in remove {
                active_connections_lock.remove(&address);
            }
        }
        cluster_endpointstates_clone.set_status(local_address.to_string(), Status::Normal);
        let cluster = cluster_endpointstates_clone.get_endpointstates();
        let mut connections = vec![];
        for ep in &cluster {
            if ep.get_ip().eq(local_address) {
                continue;
            }
            connections.push(ep);
            if ep.get_status() == Status::Down
                && GossipSendManager::add_new_worker(
                    &ep.get_ip(),
                    self.clone(),
                    &cluster_endpointstates_clone,
                )
                .is_ok()
            {
                cluster_endpointstates_clone.set_status(ep.get_ip(), Status::Normal);
            }
        }
        let mut rng = thread_rng();
        let selected = connections
            .as_mut_slice()
            .choose_multiple(&mut rng, ACTIVE_CONNECTIONS);
        for node in selected {
            {
                let active_connections_lock = self.hash.lock().unwrap();
                if active_connections_lock.contains_key(&node.get_ip()) {
                    continue;
                }
            }
            if GossipSendManager::add_new_worker(
                &node.get_ip(),
                self.clone(),
                &cluster_endpointstates_clone,
            )
            .is_err()
            {
                cluster_endpointstates_clone.set_status(node.get_ip(), Status::Down);
            }
        }
    }
}
