use std::{net::TcpListener, thread::JoinHandle};

use crate::classes::{
    activeconnections::ActiveConnections, cluster::ClusterEndPointStates, states::EndPointState,
};

use super::managers::{GossipReceiveManager, GossipSendManager};

/// Gossip Handler
///
/// Este estructura se encarga de crear tanto el GossipSendManager como el
/// GossipReceiveManager
///
/// # Parámetros
///
/// * ´listener´ : Listener por el cual se van a escuchar las conexiones entre nodos
/// * ´seeds´ : Vector de direcciones de los nodos semillas del cluster
/// * ´active_connections´ : objeto ActiveConnections, se encarga de manejar las conexiones activas y de rotarlas
/// * ´cluster_endpointstates´ : objeto ClusterEndPointStates, se encarga de manejar los end point states del cluster
///
/// # Retorna
///
/// * JoinHandle<()> : handle del GossipReceiveManager
pub struct GossipHandler;
impl GossipHandler {
    pub fn run(
        listener: TcpListener,
        seeds: Option<Vec<&str>>,
        active_connections: ActiveConnections,
        cluster_endpointstates: ClusterEndPointStates,
    ) -> JoinHandle<()> {
        if let Some(vec_ip) = seeds {
            for ip in vec_ip {
                cluster_endpointstates.insert(
                    ip.to_string(),
                    EndPointState::new(ip.to_string()),
                    "NODO SEMILLA",
                );
            }
        }
        let address = format!("{}", listener.local_addr().unwrap());

        // Thread receiver
        let cluster_ep = cluster_endpointstates.clone();
        let handle = GossipReceiveManager::create(cluster_ep, listener);

        // Thread sender
        GossipSendManager::create(active_connections, address, cluster_endpointstates);
        handle
    }
}
