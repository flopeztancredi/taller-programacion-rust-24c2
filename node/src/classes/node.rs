use crate::{
    classes::{clienthandler::ClientHandler, map_srlz_err},
    query_handler::QueryHandler,
};
use native_protocol::{adapter::FrameAdapter, deserialize};
use rustls::{
    pki_types::{CertificateDer, PrivateKeyDer},
    ServerConfig, ServerConnection, Stream,
};

use super::{
    activeconnections::ActiveConnections,
    cluster::ClusterEndPointStates,
    deserialize_from_stream,
    errors::NodeError,
    gossip::{handler::GossipHandler, messages::NEW_NODE},
    log, log_err,
    schema::DataBaseSchema,
};

use std::{
    fs::{create_dir_all, File},
    io::{BufReader, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::Arc,
    thread::sleep,
    time::Duration,
};

pub const DEBUG: bool = true;

/// Node
///
/// Esta estructura representa al nodo de la base de datos distribuida. Se encarga de manejar las conexiones con los otros nodos del cluster y de los clientes que se conecten a él.
///
/// # Atributos
///
/// * `local_address` - Dirección del nodo
/// * `node_listener` - Listener del nodo
/// * `client_listener` - Listener del cliente
/// * `active_connections` - Conexiones activas
/// * `cluster_endpointstates` - Estados de los nodos del cluster
///
/// # Métodos
///
/// * `new` - Constructor de la estructura
/// * `run` - Inicia el nodo
/// * `handle_client` - Maneja las conexiones de los clientes
pub struct Node {
    local_address: String,
    node_listener: TcpListener,
    client_listener: TcpListener,
    active_connections: ActiveConnections,
    cluster_endpointstates: ClusterEndPointStates,
}

impl Node {
    fn load_certs(
        filename: &str,
    ) -> Result<Vec<CertificateDer<'static>>, Box<dyn std::error::Error>> {
        let certfile = File::open(filename)?;
        let mut reader = BufReader::new(certfile);
        let certs: Result<Vec<_>, _> = rustls_pemfile::certs(&mut reader).collect();
        let certs = certs?;

        if certs.is_empty() {
            return Err("No certificates found".into());
        }
        Ok(certs)
    }

    fn load_private_key(
        filename: &str,
    ) -> Result<PrivateKeyDer<'static>, Box<dyn std::error::Error>> {
        let keyfile = File::open(filename)?;
        let mut reader = BufReader::new(keyfile);
        let key = rustls_pemfile::private_key(&mut reader)?.ok_or("no private key found")?;
        Ok(key)
    }

    fn tls_config() -> Result<ServerConfig, Box<dyn std::error::Error>> {
        let certs = Node::load_certs("./credentials/cert.pem")?;
        let key = Node::load_private_key("./credentials/key.pem")?;

        Ok(ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(certs, key)?)
    }

    /// Constructor
    ///
    /// Crea una nueva instancia de 'Nodo' con la dirección del nodo y la dirección del cliente.
    ///
    /// # Parámetros
    ///
    /// * `node_address` - Dirección del nodo
    /// * `client_address` - Dirección del cliente
    /// * `data_path` - Ruta de los datos
    ///
    /// # Retorna
    ///
    /// * `Node` - Instancia de 'Nodo'
    pub fn new(node_address: &str, client_address: &str, data_path: &str) -> Node {
        let node_listener = TcpListener::bind(node_address.to_string()).unwrap();
        let client_listener = TcpListener::bind(client_address.to_string()).unwrap();
        let data_path = format!("{}/data_{}", data_path, node_address);
        super::debug(&data_path);
        if !Path::new(&data_path).exists() {
            create_dir_all(&data_path).unwrap();
        }
        let cluster_hash =
            ClusterEndPointStates::new(node_address.to_string(), PathBuf::from(&data_path));
        Node {
            local_address: node_address.to_string(),
            node_listener,
            client_listener,
            active_connections: ActiveConnections::new(),
            cluster_endpointstates: cluster_hash,
        }
    }

    /// Run
    ///
    /// Se inicia una instancia 'Nodo', se inicia el 'GossipHandler' y se manejan las conexiones de los clientes. Además, se crea un directorio para almacenar los datos del nodo.
    ///
    /// # Parámetros
    ///
    /// * `self` - Nodo
    /// * `seeds` - Direcciones de los nodos semilla
    ///
    ///
    pub fn run(self, seeds: Option<Vec<&str>>) -> Result<(), NodeError> {
        if let Some(seed_nodes) = &seeds {
            if !seed_nodes.contains(&self.local_address.as_str()) {
                self.join_cluster(
                    seed_nodes.to_vec(),
                    &PathBuf::from(
                        self.cluster_endpointstates
                            .get_data_path()
                            .to_string_lossy()
                            .to_string(),
                    ),
                );
            }
        }

        log(
            format!("ESCUCHANDO NODOS EN: {}", self.local_address).as_str(),
            &self.cluster_endpointstates.get_data_path(),
        );
        log(
            format!(
                "ESCUCHANDO CLIENTES EN: {}",
                self.client_listener.local_addr().unwrap()
            )
            .as_str(),
            &self.cluster_endpointstates.get_data_path(),
        );

        let handle = GossipHandler::run(
            self.node_listener,
            seeds,
            self.active_connections.clone(),
            self.cluster_endpointstates.clone(),
        );

        let tls_config = Arc::new(Node::tls_config().unwrap());
        for stream in self.client_listener.incoming().flatten() {
            let tls = Arc::clone(&tls_config);
            let svr_conn = ServerConnection::new(tls).unwrap();
            let active_connections = self.active_connections.clone();
            let cluster_ep = self.cluster_endpointstates.clone();
            let query_handler: QueryHandler =
                QueryHandler::new(self.cluster_endpointstates.get_data_path());
            let mut clienthandler = ClientHandler::new(
                active_connections,
                self.cluster_endpointstates.clone(),
                query_handler,
            );
            std::thread::spawn(move || {
                Node::handle_client(
                    svr_conn,
                    stream,
                    &mut clienthandler,
                    &cluster_ep.get_data_path(),
                )
            });
        }
        handle.join().unwrap();
        Ok(())
    }

    /// Handle Client
    ///
    /// Esta funcion se encarga de manejar las peticiones de los clientes de forma concurrente. Lee los mensajes de los clientes y llama a los métodos correspondientes del `ClientHandler` para procesarlos.
    /// Al final, devuelve la respuesta de los métodos del `ClientHandler` al cliente.
    ///  
    /// # Parámetros
    ///
    /// * `tls_config` - Configuración del servidor
    /// * `tcp_stream` - Stream de la conexión
    /// * `clienthandler` - Handler del cliente
    fn handle_client(
        mut tls_config: ServerConnection,
        mut tcp_stream: TcpStream,
        clienthandler: &mut ClientHandler,
        data_path: &Path,
    ) {
        let peer_address = tcp_stream.peer_addr().unwrap();
        let mut stream = Stream::new(&mut tls_config, &mut tcp_stream);
        log(
            format!("CONEXIÓN DE CLIENTE RECIBIDA: {}", &peer_address).as_str(),
            data_path,
        );
        loop {
            let frame = deserialize(&mut stream);
            if frame.is_err() {
                log(
                    format!("SE TERMINO LA CONEXIÓN CON EL CLIENTE: {}", &peer_address).as_str(),
                    data_path,
                );
                return;
            }
            let frame = frame.unwrap();
            clienthandler.set_timestamp_now();
            if let Err(response) = match FrameAdapter::new(frame) {
                FrameAdapter::Startup(startup_adapter) => {
                    log(
                        format!("MENSAJE STARTUP DE: {}", &peer_address).as_str(),
                        data_path,
                    );
                    clienthandler.startup(&mut stream, startup_adapter.get_stream())
                }
                FrameAdapter::AuthResponse(auth_adapter) => {
                    log(
                        format!("MENSAJE AUTH RESPONSE DE: {}", &peer_address).as_str(),
                        data_path,
                    );
                    clienthandler.auth_response(&mut stream, auth_adapter)
                }
                FrameAdapter::Query(query_adapter) => {
                    log(format!("QUERY DE: {}", &peer_address).as_str(), data_path);
                    clienthandler.query(&mut stream, query_adapter)
                }
                _ => Ok(()),
            } {
                let mut response = response;
                log_err(format!("{:?}", response.body()).as_str(), data_path);
                stream
                    .write_all(&map_srlz_err(response.serialize(), 0).unwrap())
                    .unwrap();
            }
        }
    }

    fn join_cluster(&self, seeds: Vec<&str>, data_path: &Path) {
        log(
            "PIDIENDO LA INFO DE LA BASE DE DATOS A LOS NODOS SEMILLA",
            data_path,
        );
        let mut index = 0;
        while self.request_cluster_data(seeds[index]).is_err() {
            log_err(
                format!(
                    "NO SE PUDO PEDIR LA INFO DE LA BASE DE DATOS A: {:?}",
                    seeds[index]
                )
                .as_str(),
                data_path,
            );
            sleep(Duration::from_millis(500));
            index = if index < seeds.len() - 1 {
                index + 1
            } else {
                0
            };
        }
        log("INFO DE LA BASE DE DATOS CONSEGUIDA", data_path);
    }

    fn request_cluster_data(&self, addr: &str) -> Result<(), ()> {
        if addr == self.local_address {
            return Err(());
        }
        let mut stream = TcpStream::connect(addr).map_err(|_| ())?;
        stream.write(&[NEW_NODE]).map_err(|_| ())?;
        let schema: DataBaseSchema = deserialize_from_stream(&mut stream);
        schema.create(&mut self.cluster_endpointstates.get_data_path());
        Ok(())
    }
}
