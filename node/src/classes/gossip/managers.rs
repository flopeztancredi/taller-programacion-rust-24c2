use std::{
    net::{TcpListener, TcpStream},
    thread::{self, JoinHandle},
    time::Duration,
};

use crate::classes::{
    activeconnections::ActiveConnections, cluster::ClusterEndPointStates, errors::NodeError,
    gossip::workers::GossipReceiveWorker,
};

use super::workers::GossipSendWorker;

const GOSSIP_ROUNDS: usize = 2;
const GOSSIP_ROUND_INTERVAL_MILLIS: u64 = 1000;

/// Gossip Send Manager
///
/// Este estructura se encarga de crear un thread por el cual se van a ir creando conexiones entre nodos y rotandolas
///
/// # Parámetros
///
/// * ´active_connections´ : objeto ActiveConnections, se encarga de manejar las conexiones activas y de rotarlas
/// * ´local_address´ : Direccion IP del nodo local
/// * ´cluster_endpointstates´ : objeto ClusterEndPointStates, se encarga de manejar los end point states del cluster
pub struct GossipSendManager;
impl GossipSendManager {
    pub fn create(
        active_connections: ActiveConnections,
        local_address: String,
        cluster_endpointstates: ClusterEndPointStates,
    ) {
        std::thread::spawn(move || {
            let mut round = 1;
            loop {
                if round == GOSSIP_ROUNDS {
                    // Roto las conexiones
                    let cluster_endpointstates_clone = cluster_endpointstates.clone();
                    active_connections
                        .rotate_connections(&local_address, cluster_endpointstates_clone);
                    round = 0;
                } else {
                    active_connections.initiate_gossip();
                }
                // Actualizo la version del nodo
                cluster_endpointstates.update_local_version();
                round += 1;
                thread::sleep(Duration::from_millis(GOSSIP_ROUND_INTERVAL_MILLIS));
            }
        });
    }

    pub fn add_new_worker(
        address: &String,
        active_connections: ActiveConnections,
        cluster_endpointstates_clone: &ClusterEndPointStates,
    ) -> Result<(), NodeError> {
        let stream = TcpStream::connect(address).map_err(|_e| NodeError::GossipConnectionError)?;
        let endpoints = cluster_endpointstates_clone.clone();
        GossipSendWorker::create(stream, address, active_connections, endpoints);
        Ok(())
    }
}

/// Gossip Receive Manager
///
/// Este estructura se encarga de crear un thread por el cual se van a ir escuchando las conexiones entre
/// los nodos. A cada conexion se le asigna un 'worker'.
///
/// # Parámetros
///
/// * ´cluster_endpointstates´ : objeto ClusterEndPointStates, se encarga de manejar los end point states del cluster
/// * ´listener´ : Listener por el cual se van a ir escuchando las conexiones entrantes de nodos
///
/// # Retorna
///
/// * JoinHandle<()> : handle del thread principal
pub struct GossipReceiveManager;
impl GossipReceiveManager {
    pub fn create(
        cluster_endpointstates: ClusterEndPointStates,
        listener: TcpListener,
    ) -> JoinHandle<()> {
        let cluster_endpointstates_clone = cluster_endpointstates.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                GossipReceiveWorker::create(stream, cluster_endpointstates_clone.clone());
            }
        })
    }
}
