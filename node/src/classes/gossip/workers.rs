use std::{
    io::{Read, Write},
    thread,
};

use native_protocol::deserialize;

use crate::classes::{
    activeconnections::ActiveConnections,
    cluster::ClusterEndPointStates,
    debug,
    errors::NodeError,
    schema::DataBaseSchema,
    serialize_and_send,
    states::{EndPointState, Status},
};

use super::{
    messages::{
        Message, MessageType, SynMessage, CLIENT, DONT_RESPOND, EMPTY, END, ERR_FRAME, HASH_DIGEST,
        READ_REPAIR, READ_REPAIR_RESULT, RESPOND, SYN,
    },
    stream::WorkerStream,
};

// --------------------------------------- Gossip Send Worker -------------------------------------------

/// Gossip Send Worker
///
/// Este objeto crea un thread por el cual se va a estar escuchando que tipo de mensaje se quiere enviar, para luego pasarselo al
/// nodo asignado al mismo. La forma en la que se va a comunicar que tipo de mensaje se quiere mandar va a ser a traves del [ WorkerStream ]
/// el cual se va a insertar dentro del objeto [ ActiveConnections ]
///
/// # Parámetros
///
/// * ´stream´ : Stream por el cual se va a estar enviando los mensajes
/// * ´peer_address´ : IP del peer de la conexion
/// * ´active_connections´ : objeto ActiveConnections, se encarga de manejar las conexiones activas y de rotarlas
/// * ´cluster_endpointstates´ : objeto ClusterEndPointStates, se encarga de manejar los end point states del cluster
pub struct GossipSendWorker;
impl GossipSendWorker {
    pub fn create<S>(
        stream: S,
        peer_address: &String,
        active_connections: ActiveConnections,
        cluster_endpointstates: ClusterEndPointStates,
    ) where
        S: Read + Write + Send + 'static,
    {
        // Por esta conexion el nodo va a enviar su informacion
        let (worker, client) = WorkerStream::new();
        let ip = peer_address.to_string();
        let _: thread::JoinHandle<Result<(), NodeError>> = std::thread::Builder::new()
            .name(format!("Sender a {}", peer_address))
            .spawn(move || {
                let mut stream = stream;
                let mut lock = cluster_endpointstates.clone();
                lock.set_status(ip.to_string(), Status::Normal);
                loop {
                    if let Ok(message) = worker.read() {
                        match message[0] {
                            SYN => {
                                if GossipSendWorker::gossip(&mut stream, &mut lock).is_err() {
                                    lock.set_status(ip.to_string(), Status::Down);
                                    break;
                                }
                            }
                            CLIENT => {
                                if GossipSendWorker::handle_client(&mut stream, &worker, message)
                                    .is_err()
                                {
                                    lock.set_status(ip.to_string(), Status::Down);
                                    break;
                                }
                            }
                            READ_REPAIR => {
                                if GossipSendWorker::read_repair(&mut stream, &worker, message)
                                    .is_err()
                                {
                                    lock.set_status(ip.to_string(), Status::Down);
                                    break;
                                }
                            }
                            READ_REPAIR_RESULT => {
                                let _ = stream.write(&message);
                            }
                            END => break,
                            _ => break,
                        }
                    }
                }
                Ok(())
            })
            .unwrap();
        active_connections.insert(peer_address.to_string(), client);
    }

    fn gossip<S>(
        stream: &mut S,
        cluster_endpointstates: &mut ClusterEndPointStates,
    ) -> Result<(), NodeError>
    where
        S: Read + Write,
    {
        // Envio el SYN
        let values: Vec<EndPointState> = cluster_endpointstates.get_endpointstates();
        stream
            .write(&SynMessage::build(values))
            .map_err(|_e| NodeError::GossipConnectionError)?;

        // Recibo el ACK
        let ack = Message::from(stream, cluster_endpointstates.get_data_path())
            .map_err(|_e| NodeError::GossipConnectionError)?;

        // Envio el ACK2
        let Some(ack2) = cluster_endpointstates.update_endpoinstates(ack) else {
            return Err(NodeError::GossipProtocolError);
        };
        stream
            .write(&ack2)
            .map_err(|_e| NodeError::GossipConnectionError)?;
        Ok(())
    }

    fn handle_client<S>(
        stream: &mut S,
        worker_stream: &WorkerStream,
        message: Vec<u8>,
    ) -> Result<(), ()>
    where
        S: Read + Write,
    {
        stream.write_all(&message).map_err(|_| ())?;
        match message[1] {
            RESPOND => GossipSendWorker::respond(stream, worker_stream),
            HASH_DIGEST => GossipSendWorker::hash_digest(stream, worker_stream),
            DONT_RESPOND => Ok(()),
            _ => Err(()),
        }
    }

    fn respond<S>(stream: &mut S, worker_stream: &WorkerStream) -> Result<(), ()>
    where
        S: Read + Write,
    {
        let response = deserialize(stream)
            .map_err(|_| ())?
            .serialize()
            .map_err(|_| ())?;
        worker_stream.write(response).map_err(|_| ())?;
        Ok(())
    }

    fn read_repair<S>(
        stream: &mut S,
        worker_stream: &WorkerStream,
        message: Vec<u8>,
    ) -> Result<(), ()>
    where
        S: Read + Write,
    {
        stream.write_all(&message).map_err(|_| ())?;
        let mut buff_len = [0u8; 2];
        stream.read_exact(&mut buff_len).map_err(|_| ())?;
        let len = u16::from_be_bytes(buff_len);
        let mut table_data_bytes = vec![0u8; len as usize];
        stream.read_exact(&mut table_data_bytes).map_err(|_| ())?;
        worker_stream.write(table_data_bytes).map_err(|_| ())?;
        Ok(())
    }

    fn hash_digest<S>(stream: &mut S, worker_stream: &WorkerStream) -> Result<(), ()>
    where
        S: Read + Write,
    {
        let mut r#type = [0u8; 1];
        stream.read_exact(&mut r#type).map_err(|_| ())?;
        match r#type[0] {
            HASH_DIGEST => {
                let mut buff_len = [0u8; 1];
                stream.read_exact(&mut buff_len).map_err(|_| ())?;
                let len = buff_len[0] as usize;
                if len == 0 {
                    worker_stream.write(vec![EMPTY]).map_err(|_| ())?;
                    return Ok(());
                }
                let mut response = vec![0u8; len];
                stream.read_exact(&mut response).map_err(|_| ())?;
                response.insert(0, HASH_DIGEST);
                worker_stream.write(response).map_err(|_| ())?;
                Ok(())
            }
            ERR_FRAME => GossipSendWorker::hash_digest_err(stream, worker_stream),
            _ => Err(()),
        }
    }

    fn hash_digest_err<S>(stream: &mut S, worker_stream: &WorkerStream) -> Result<(), ()>
    where
        S: Read + Write,
    {
        let mut response = deserialize(stream)
            .map_err(|_| ())?
            .serialize()
            .map_err(|_| ())?;
        response.insert(0, ERR_FRAME);
        worker_stream.write(response).map_err(|_| ())?;
        Ok(())
    }
}

// --------------------------------------- Gossip Receive Worker -------------------------------------------

/// Gossip Receive Worker
///
/// Este objeto crea un thread por el cual se va a estar escuchando los mensajes del nodo al cual fue asignado, procesarlo y luego
/// enviar una respuesta
///
/// # Parámetros
///
/// * ´stream´ : Stream por el cual se va a estar escuchando los mensajes
/// * ´cluster_endpointstates´ : objeto ClusterEndPointStates, se encarga de manejar los end point states del cluster
pub struct GossipReceiveWorker;
impl GossipReceiveWorker {
    pub fn create<S>(stream: S, cluster_endpointstates: ClusterEndPointStates)
    where
        S: Read + Write + Send + 'static,
    {
        let mut cluster_endpointstates = cluster_endpointstates.clone();
        thread::spawn(move || {
            let mut stream = stream;
            loop {
                if GossipReceiveWorker::run(&mut stream, &mut cluster_endpointstates).is_err() {
                    break; // Aca se puede verificar si el nodo se cayó.
                }
            }
        });
    }

    fn run<S>(
        stream: &mut S,
        cluster_endpointstates: &mut ClusterEndPointStates,
    ) -> Result<(), NodeError>
    where
        S: Read + Write + Send + 'static,
    {
        let message = Message::from(stream, cluster_endpointstates.get_data_path())?;
        match message {
            MessageType::Client(frame) => {
                stream
                    .write(&frame)
                    .map_err(|_e| NodeError::GossipProtocolError)?;
                Ok(())
            }
            MessageType::NewNode => {
                let mut data_path = cluster_endpointstates.get_data_path();
                let schema = DataBaseSchema::from(&mut data_path);
                serialize_and_send(stream, &schema);
                Ok(())
            }
            MessageType::Partitions(partitions) => {
                for partition in partitions {
                    debug(
                        format!(
                            "CREANDO PARTICION: {:?} == {:?}",
                            partition.name(),
                            cluster_endpointstates
                                .get_nodes_by_pk(partition.name().as_str(), partition.get_rf())
                                .unwrap()
                        )
                        .as_str(),
                    );
                    partition.create_partition(&cluster_endpointstates.get_data_path());
                }
                Ok(())
            }
            MessageType::NodeTool(command) => {
                match command[0] {
                    0x01 => cluster_endpointstates.send_cluster(stream),
                    0x02 => cluster_endpointstates.send_hashring(stream),
                    0x03 => cluster_endpointstates.kill_self("Desvinculandose del cluster"),
                    _ => {}
                }
                Ok(())
            }
            MessageType::Empty => Ok(()),
            MessageType::KillNode(k) => {
                cluster_endpointstates.remove_node(&k);
                Ok(())
            }
            _ => {
                let Some(response) = cluster_endpointstates.update_endpoinstates(message) else {
                    return Ok(());
                };
                stream
                    .write(&response)
                    .map_err(|_e| NodeError::GossipProtocolError)?;
                Ok(())
            }
        }
    }
}

// --------------------------------------------------------------- TEST -----------------------------------------------------------------

#[cfg(test)]
mod test {
    use super::GossipSendWorker;
    use crate::classes::{
        activeconnections::ActiveConnections,
        cluster::ClusterEndPointStates,
        gossip::messages::{Message, MessageType, SYN},
        states::EndPointState,
    };
    use std::{
        io::{self, Cursor, Read, Write},
        path::PathBuf,
        sync::{Arc, Mutex},
        thread::sleep,
        time::Duration,
    };
    struct TcpStreamMock {
        sender: Arc<Mutex<Cursor<Vec<u8>>>>,
        receiver: Arc<Mutex<Cursor<Vec<u8>>>>,
    }

    impl TcpStreamMock {
        fn new() -> (Self, Self) {
            // Creo el mock del stream
            let client = Arc::new(Mutex::new(Cursor::new(vec![])));
            let svr = Arc::new(Mutex::new(Cursor::new(vec![])));
            // Creo un wrapper para mandar un puntero a un Cursor que cumpla con los traits Read + Write + Send + 'static
            // para que luego pueda leer ese stream
            let send_stream = TcpStreamMock {
                sender: Arc::clone(&svr),
                receiver: Arc::clone(&client),
            };
            let recieve_stream = TcpStreamMock {
                sender: Arc::clone(&client),
                receiver: Arc::clone(&svr),
            };
            (send_stream, recieve_stream)
        }
    }

    impl Read for TcpStreamMock {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let mut cursor = self.sender.lock().unwrap();
            cursor.read(buf)
        }
    }

    impl Write for TcpStreamMock {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let mut cursor = self.receiver.lock().unwrap();
            let current_pos = cursor.position();
            let bytes_written = cursor.write(buf)?;
            cursor.set_position(current_pos);
            Ok(bytes_written)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn test_send_worker() {
        // Mockeo las conexion TCP
        let (send_stream, mut receive_stream) = TcpStreamMock::new();
        // Mockeo un address
        let peer_address: String = String::from("127.0.0.2:8081");
        // Mockeo unas conexiones activas
        let active_connections: ActiveConnections = ActiveConnections::new();

        // Mockeo los endpointstates del cluster
        let cluster_ep = ClusterEndPointStates::new(String::from("127.0.0.1:8080"), PathBuf::new());
        cluster_ep.insert(
            peer_address.clone(),
            EndPointState::new(peer_address.clone()),
            "",
        );

        // Creo el worker que se encarga de mandar mensajes por el stream
        GossipSendWorker::create(
            send_stream,
            &peer_address,
            active_connections.clone(),
            cluster_ep.clone(),
        );
        {
            // Como el worker solo bloquea las conexiones activas para agregar la nueva conexion se que el lock va a estar libre
            // Obtengo el WorkerStream, un channel bidireccional por el cual el 'Manager' (que puede ser tanto el GossipSendManager para
            // las conexiones gossip como Node para las conexiones como el cliente) se comunica con el worker
            active_connections
                .send_message(peer_address, vec![SYN], true, &cluster_ep)
                .unwrap();
            // Espero un segundo para asegurarme que recibio correctamente la señal
            sleep(Duration::from_secs(1));
        }
        // Mockeo la llegada del SYN
        {
            let message = Message::from(&mut receive_stream, cluster_ep.get_data_path()).unwrap();
            match &message {
                MessageType::Syn(syn) => {
                    for dig in syn {
                        assert_eq!(0, dig.get_version());
                    }
                }
                _ => panic!("Secuencia incorrecta de mensajes en el gossip"),
            }
        }
    }

    // #[test]
    // fn test_receive_worker() {
    //     // Mockeo las conexion TCP
    //     let (mut send, receive) = TcpStreamMock::new();
    //
    //     // Mockeo los endpointstates del cluster
    //     // Inicialmente vacío, luego veremos como recibe nueva informacion
    //     let cluster_ep = ClusterEndPointStates::new("127.0.0.1:8080".to_string());
    //
    //     // Creo el worker que se encarga de mandar por el stream
    //     GossipReceiveWorker::create(receive, cluster_ep.clone(), String::from("127.0.0.1:8080"));
    //
    //     // Mockeo el envio de un mensaje de tipo SYN
    //     {
    //         let peer_cluster_ep = ClusterEndPointStates::new("127.0.0.2:8081".to_string());
    //         peer_cluster_ep.insert(
    //             String::from("127.0.0.2:8081"),
    //             EndPointState::new(String::from("127.0.0.2:8081")),
    //         );
    //         let ep = peer_cluster_ep.get_endpointstates();
    //         let syn = SynMessage::build(ep);
    //         let mes = Message::from(&mut Cursor::new(&syn), None).unwrap();
    //         println!("{:?}", mes);
    //         let _ = send.write(&syn);
    //         sleep(Duration::from_secs(1));
    //     }
    //
    //     // Mockeo de la llegada del mensaje ACK
    //     {
    //         let message = Message::from(&mut send, None).unwrap();
    //         match &message {
    //             MessageType::Ack(update, request) => {
    //                 assert_eq!(0, update.len());
    //                 assert_eq!(1, request.len());
    //             }
    //             _ => panic!("Secuencia incorrecta de mensajes en el gossip"),
    //         }
    //         for ep in cluster_ep.get_endpointstates() {
    //             assert_eq!("127.0.0.1:8080", ep.get_ip());
    //             assert_eq!(0, ep.get_version());
    //         }
    //     }
    // }
}
