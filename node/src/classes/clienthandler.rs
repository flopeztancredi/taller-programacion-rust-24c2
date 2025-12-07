use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Cursor, Write},
    net::TcpStream,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use super::{
    activeconnections::ActiveConnections,
    authenticate_user, build_auth, build_auth_success, build_ready, build_svr_err,
    cluster::ClusterEndPointStates,
    debug,
    errors::Authentication,
    gossip::messages::{
        ClientResponse, CLIENT, DONT_RESPOND, HASH_DIGEST, READ_REPAIR, READ_REPAIR_RESULT, RESPOND,
    },
    if_svr_err_throw, log, log_err, map_srlz_err, response_is_err,
};
use crate::query_handler::{
    global_enums::{
        columns::{Line, TableData},
        coordinator::CoordinatorResult,
    },
    QueryHandler,
};
use native_protocol::{
    adapter::{AuthResponseAdapter, QueryAdapter},
    builder::ResultKind,
    deserialize,
    errors::ErrorCode,
    Frame, FrameBuilder,
};
use rustls::{ServerConnection, Stream};

/// Client Handler
///
/// Esta estructura representa al manejador de los clientes que se conectan al nodo. Se encarga de manejar las conexiones de los clientes y de procesar las consultas CQL que estos envían.
///
/// # Atributos
///
/// * `local_address` - Dirección del nodo
/// * `data_path` - Ruta de los datos del nodo
/// * `active_connections` - Conexiones activas
/// * `cluster_endpointstates` - Estados de los nodos del cluster
/// * `query_handler` - Manejador de consultas
/// * `stream` - Flujo de datos del cliente
/// * `logged` - Indica si el cliente está autenticado
/// * `ready` - Indica si el cliente está listo para recibir consultas
/// * `last_timestamp` - Último timestamp de la consulta
pub struct ClientHandler {
    active_connections: ActiveConnections,
    cluster_endpointstates: ClusterEndPointStates,
    query_handler: QueryHandler,
    stream: u16,
    logged: bool,
    ready: bool,
    last_timestamp: u64,
}

impl ClientHandler {
    /// Constructor de la estructura a partir de ip local, ruta de datos, conexiones activas, estados de los nodos del cluster y manejador de consultas
    pub fn new(
        active_connections: ActiveConnections,
        cluster_endpointstates: ClusterEndPointStates,
        query_handler: QueryHandler,
    ) -> Self {
        ClientHandler {
            active_connections,
            cluster_endpointstates,
            query_handler,
            logged: false,
            ready: false,
            stream: 0,
            last_timestamp: 0,
        }
    }

    /// Manejo de inicio de conexión
    pub fn startup(
        &mut self,
        stream: &mut Stream<ServerConnection, TcpStream>,
        stream_id: u16,
    ) -> Result<(), Frame> {
        self.stream = stream_id;
        let mut system_auth: PathBuf = self.cluster_endpointstates.get_data_path();
        system_auth.push("system_auth/roles/admin.csv");
        if system_auth.exists() {
            if_svr_err_throw(stream.write(&build_auth(self.stream)), self.stream)?;
        } else {
            if_svr_err_throw(stream.write(&build_ready(self.stream)), self.stream)?;
            self.ready = true;
            self.logged = true;
        }
        Ok(())
    }

    /// Manejo de respuesta de autenticación
    pub fn auth_response(
        &mut self,
        stream: &mut Stream<ServerConnection, TcpStream>,
        auth_adapter: AuthResponseAdapter,
    ) -> Result<(), Frame> {
        let token = auth_adapter.get_token();
        let mut cursor = Cursor::new(token);
        let mut reader = BufReader::new(&mut cursor);
        let mut user = String::new();
        let mut password = String::new();
        reader.read_line(&mut user).map_err(|e| {
            log_err(
                e.to_string().as_str(),
                &self.cluster_endpointstates.get_data_path(),
            );
            build_svr_err(
                format!("Error interno del servidor: {}", e).as_str(),
                self.stream,
            )
        })?;
        reader.read_line(&mut password).map_err(|e| {
            log_err(
                e.to_string().as_str(),
                &self.cluster_endpointstates.get_data_path(),
            );
            build_svr_err(
                format!("Error interno del servidor: {}", e).as_str(),
                self.stream,
            )
        })?;
        let user = match user.strip_suffix("\n") {
            Some(u) => u,
            None => user.as_str(),
        };
        let result = authenticate_user(
            user,
            &password,
            &self
                .cluster_endpointstates
                .get_data_path()
                .to_string_lossy(),
            &mut self.query_handler,
        );
        if result == Authentication::Ok {
            if_svr_err_throw(stream.write(&build_auth_success(self.stream)), self.stream)?;
            self.ready = true;
            self.logged = true;
        } else {
            let mut error_frame = FrameBuilder::default()
                .error_builder(
                    ErrorCode::Authentication,
                    format!("Error al autenticarse: {:?}", result.message()).as_str(),
                )
                .build();
            stream.write_all(&error_frame.serialize().unwrap()).unwrap();
        }
        Ok(())
    }

    /// Manejo de consulta
    pub fn query(
        &mut self,
        stream: &mut Stream<ServerConnection, TcpStream>,
        query_adapter: QueryAdapter,
    ) -> Result<(), Frame> {
        let query = query_adapter.get_query();
        if !self.logged {
            let mut error_frame = FrameBuilder::default()
                .error_builder(ErrorCode::Authentication, "Error al autenticarse")
                .build();
            stream.write_all(&error_frame.serialize().unwrap()).unwrap();
            return Ok(());
        }
        self.query_handler
            .set_query(query_adapter.get_query().to_string());
        let query_res = self.query_handler.handle_query_as_coordinator();
        match query_res {
            Ok(res) => match res {
                CoordinatorResult::Use => self.coordinator_use(stream)?,
                CoordinatorResult::SchemaChange(mut frame) => {
                    self.coordinator_schema_change(stream, &mut frame, query_adapter)?
                }
                CoordinatorResult::PartitionKeys(partition_keys) => {
                    self.coordinator_partition_key(stream, query_adapter, partition_keys)?
                }
            },
            Err(mut e) => {
                stream
                    .write(&e.serialize().map_err(|e| {
                        build_svr_err(
                            format!("Error interno del servidor: {}", e).as_str(),
                            self.stream,
                        )
                    })?)
                    .map_err(|e| {
                        log_err(
                            e.to_string().as_str(),
                            &self.cluster_endpointstates.get_data_path(),
                        );
                        build_svr_err(
                            format!("Error interno del servidor: {}", e).as_str(),
                            self.stream,
                        )
                    })?;
            }
        }
        log(
            format!("Query '{}' ejecutada correctamente", query).as_str(),
            &self.cluster_endpointstates.get_data_path(),
        );
        Ok(())
    }

    fn coordinator_use(
        &mut self,
        stream: &mut Stream<ServerConnection, TcpStream>,
    ) -> Result<(), Frame> {
        let builder = FrameBuilder::default().result_builder(ResultKind::SetKeyspace);
        let mut result = if let Some(ks) = self.query_handler.get_session_keyspace() {
            builder.set_keyspace(ks).unwrap().build()
        } else {
            builder.build()
        };
        if_svr_err_throw(
            stream.write(&map_srlz_err(result.serialize(), self.stream)?),
            self.stream,
        )
    }

    fn coordinator_schema_change(
        &mut self,
        stream: &mut Stream<ServerConnection, TcpStream>,
        frame: &mut Frame,
        query_adapter: QueryAdapter,
    ) -> Result<(), Frame> {
        let new_query_adapter = match self.query_handler.get_session_keyspace() {
            Some(ks) => query_adapter.set_keyspace(ks),
            _ => query_adapter,
        };
        let _nodes_responses = self.active_connections.send_to_all_nodes(
            map_srlz_err(new_query_adapter.build().serialize(), self.stream)?,
            &self.cluster_endpointstates.get_local_address(),
            &self.cluster_endpointstates,
        );

        if_svr_err_throw(
            stream.write(&map_srlz_err(frame.serialize(), self.stream)?),
            self.stream,
        )
    }

    fn coordinator_partition_key(
        &mut self,
        stream: &mut Stream<ServerConnection, TcpStream>,
        query_adapter: QueryAdapter,
        partition_key: Vec<String>,
    ) -> Result<(), Frame> {
        let new_query_adapter = match self.query_handler.get_session_keyspace() {
            Some(ks) => query_adapter.set_keyspace(ks),
            _ => query_adapter,
        };
        let new_query_adapter = new_query_adapter.set_timestamp(self.get_last_timestamp() as i64);
        let mut frame_query = new_query_adapter.build();
        let pr_joined = partition_key.join("_");
        let partition_nodes = match self
            .cluster_endpointstates
            .get_nodes_by_pk(&pr_joined, self.query_handler.get_rf())
        {
            Some(pn) => pn,
            _ => {
                log_err(
                    "No se encontró la partition key",
                    &self.cluster_endpointstates.get_data_path(),
                );
                return Err(build_svr_err(
                    "No se encontró la partition key",
                    self.stream,
                ));
            }
        };
        match self.query_by_pk(&mut frame_query, partition_nodes) {
            Ok(mut frame) => {
                let _ = stream.write(&map_srlz_err(frame.serialize(), self.stream)?);
            }
            Err(mut e) => {
                let _ = stream.write(&map_srlz_err(e.serialize(), self.stream)?);
            }
        }
        Ok(())
    }

    fn query_by_pk(
        &mut self,
        frame: &mut Frame,
        partition_nodes: Vec<String>,
    ) -> Result<Frame, Frame> {
        let mut consistency_lvl = self.query_handler.get_consistency();
        if partition_nodes.len() < consistency_lvl as usize {
            log_err(
                "No se puede cumplir con el nivel de consistencia",
                &self.cluster_endpointstates.get_data_path(),
            );
            return Err(build_svr_err(
                "No se puede cumplir con el nivel de consistencia",
                self.stream,
            ));
        }
        let mut found_tabla = false;
        let mut client_response = ClientResponse::new();
        if partition_nodes.contains(&self.cluster_endpointstates.get_local_address()) {
            if let Ok(frame) = self.query_handler.handle_query() {
                consistency_lvl -= 1;
                found_tabla = true;
                client_response.set_frame(frame);
            }
        }
        let partition_nodes = if partition_nodes.is_empty() {
            self.cluster_endpointstates
                .get_endpointstates()
                .iter_mut()
                .map(|x| x.get_ip())
                .collect()
        } else {
            partition_nodes
        };

        let message = map_srlz_err(frame.serialize(), self.stream)?;
        for ep in partition_nodes.iter().clone() {
            if ep.eq(&self.cluster_endpointstates.get_local_address()) {
                continue;
            }
            if consistency_lvl == 0 {
                self.dont_respond(ep.to_string(), message.clone());
                continue;
            }
            if !found_tabla {
                self.request_table(
                    ep.to_string(),
                    message.clone(),
                    &mut client_response,
                    &mut consistency_lvl,
                    &mut found_tabla,
                )?;
                continue;
            }
            self.request_hash_digest(
                ep.to_string(),
                message.clone(),
                &mut client_response,
                &mut consistency_lvl,
            )?;
        }

        if consistency_lvl > 0 {
            log_err(
                "No se cumplió el nivel de consistencia",
                &self.cluster_endpointstates.get_data_path(),
            );
            return Err(build_svr_err(
                "No se cumplió el nivel de consistencia",
                self.stream,
            ));
        }
        if client_response.needs_repair() {
            debug(
                format!(
                    "SE NECESITA HACER UN READ REPAIR EN LOS NODOS: {:?}",
                    partition_nodes
                )
                .as_str(),
            );
            self.read_repair(frame, partition_nodes.to_vec());
            return self.query_by_pk(frame, partition_nodes);
        }
        Ok(client_response.frame())
    }

    fn dont_respond(&mut self, ep: String, message: Vec<u8>) {
        let mut mnsj = vec![CLIENT, DONT_RESPOND];
        mnsj.extend(message);
        let _ = self.active_connections.send_message(
            ep.to_string(),
            mnsj.to_vec(),
            false,
            &self.cluster_endpointstates.clone(),
        );
    }

    fn request_table(
        &mut self,
        ep: String,
        message: Vec<u8>,
        client_response: &mut ClientResponse,
        consistency_lvl: &mut i32,
        found_table: &mut bool,
    ) -> Result<(), Frame> {
        let mut mnsj = vec![CLIENT, RESPOND];
        mnsj.extend(message);
        if let Err(()) = self.active_connections.send_message(
            ep.to_string(),
            mnsj.to_vec(),
            true,
            &self.cluster_endpointstates,
        ) {
            log_err(
                "ERROR INTERNO",
                &self.cluster_endpointstates.get_data_path(),
            );
            return Ok(());
        }

        if let Ok(vec) = self.active_connections.read_message(ep.to_string()) {
            let mut frame = deserialize(&mut Cursor::new(vec)).unwrap();
            if response_is_err(&mut frame) {
                log_err(
                    format!("FRAME ERR: {:?}", frame).as_str(),
                    &self.cluster_endpointstates.get_data_path(),
                );
                // No nos interesa el error
                return Ok(());
            }
            client_response.set_frame(frame);
            *consistency_lvl -= 1;
            *found_table = true;
        } else {
            log_err(
                format!("NO SE PUDO LEER EL MENSAJE DE {}", ep).as_str(),
                &self.cluster_endpointstates.get_data_path(),
            );
        }
        Ok(())
    }

    fn request_hash_digest(
        &mut self,
        ep: String,
        message: Vec<u8>,
        client_response: &mut ClientResponse,
        consistency_lvl: &mut i32,
    ) -> Result<(), Frame> {
        let mut mnsj = vec![CLIENT, HASH_DIGEST];
        mnsj.extend(message);
        if let Err(()) = self.active_connections.send_message(
            ep.to_string(),
            mnsj.to_vec(),
            true,
            &self.cluster_endpointstates,
        ) {
            return Ok(());
        }

        if let Ok(vec) = self.active_connections.read_message(ep.to_string()) {
            debug(
                format!(
                    "RESPUESTA ESPERADA HASHDIGEST: {:?} ; {:?}",
                    vec,
                    ep.to_string()
                )
                .as_str(),
            );
            if let HASH_DIGEST = vec[0] {
                *consistency_lvl -= 1;
                client_response.push_hash_digest(vec[1..].to_vec());
                return Ok(());
            }
            return Err(deserialize(&mut Cursor::new(vec[1..].to_vec())).unwrap());
        } else {
            log_err(
                format!("NO SE PUDO LEER EL MENSAJE DE {}", ep).as_str(),
                &self.cluster_endpointstates.get_data_path(),
            );
        }
        Ok(())
    }

    fn read_repair(&mut self, frame: &mut Frame, partition_nodes: Vec<String>) {
        let mut total_table_data: Vec<TableData> = vec![];
        if partition_nodes.contains(&self.cluster_endpointstates.get_local_address()) {
            if let Ok(table_data) = self.query_handler.get_partition() {
                total_table_data.push(table_data);
            }
        }
        let mut peers_table_data = vec![];
        for ep in partition_nodes.clone() {
            if ep.eq(&self.cluster_endpointstates.get_local_address()) {
                continue;
            }
            let mut msg = vec![READ_REPAIR];
            msg.extend(frame.serialize().unwrap());
            let _ = self.active_connections.send_message(
                ep.to_string(),
                msg,
                true,
                &self.cluster_endpointstates,
            );
            if let Ok(table_data_bytes) = self.active_connections.read_message(ep) {
                let table_data: TableData = serde_json::from_slice(&table_data_bytes).unwrap();
                peers_table_data.push(table_data);
            }
        }

        total_table_data.extend(peers_table_data);

        let (primary_key_indexes, mut order_by_indexes) = match total_table_data.first() {
            Some(table) => (table.get_indexes(), table.get_order_by_indexes()),
            None => (Vec::new(), Vec::new()), // ErrorFrame
        };

        let mut hash_lines: HashMap<String, Line> = HashMap::new();
        let final_lines = ClientHandler::merge_table_changes(
            &total_table_data,
            &mut order_by_indexes,
            primary_key_indexes,
            &mut hash_lines,
        );
        for table in &mut total_table_data {
            table.set_data(final_lines.clone());
        }

        for (i, ep) in partition_nodes.iter().enumerate() {
            if ep.eq(&self.cluster_endpointstates.get_local_address()) {
                let _ = QueryHandler::repair_partition(
                    total_table_data[i].clone(),
                    &self.cluster_endpointstates.get_data_path(),
                );
                continue;
            }
            let mut msg = serde_json::to_vec(&total_table_data[i]).unwrap();
            let len = msg.len() as u16;
            let be_bytes = len.to_be_bytes();
            msg.insert(0, be_bytes[0]);
            msg.insert(1, be_bytes[1]);
            msg.insert(0, READ_REPAIR_RESULT);
            self.active_connections
                .send_message(ep.to_string(), msg, false, &self.cluster_endpointstates)
                .unwrap();
        }
    }

    fn get_last_timestamp(&self) -> u64 {
        self.last_timestamp
    }

    pub fn set_timestamp_now(&mut self) {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.last_timestamp = timestamp;
        self.query_handler.set_timestamp(timestamp as i64);
    }

    fn merge_table_changes(
        total_table_data: &[TableData],
        order_by_indexes: &mut Vec<usize>,
        primary_key_indexes: Vec<usize>,
        hash_lines: &mut HashMap<String, Line>,
    ) -> Vec<Line> {
        for t in total_table_data {
            let table = t.clone(); // Table
            let data = table.get_data(); // Vec<Line>
            for l in &data {
                let line = l.clone(); // Line
                let cells = line.get_cells(); // Vec<Cell>
                let primary = primary_key_indexes
                    .iter()
                    .map(|k| cells[*k].value.clone().unwrap_or("".to_string()))
                    .collect::<Vec<String>>()
                    .join("_");
                match hash_lines.get(&primary) {
                    Some(current_line) => {
                        if line.is_dead() && line.time_of_death() >= current_line.last_update() {
                            hash_lines.insert(primary, line);
                            continue;
                        } else if current_line.is_dead()
                            && current_line.time_of_death() >= line.last_update()
                        {
                            continue;
                        }
                        let current_cells = current_line.get_cells();
                        let mut updated_line = Line::new();
                        for q in 0..cells.len() {
                            let cell_q = &cells[q];
                            let curr_cell_q = &current_cells[q];
                            if (cell_q.timestamp > curr_cell_q.timestamp) && !line.is_dead() {
                                updated_line.add_cell(cell_q.clone());
                            } else if (cell_q.timestamp <= curr_cell_q.timestamp)
                                && !current_line.is_dead()
                            {
                                updated_line.add_cell(curr_cell_q.clone());
                            }
                        }
                        hash_lines.insert(primary, updated_line);
                    }
                    None => {
                        hash_lines.insert(primary, line);
                    }
                }
            }
        }
        let mut final_lines: Vec<Line> = (*hash_lines
            .clone()
            .into_values()
            .filter(|l| !l.is_dead())
            .collect::<Vec<Line>>())
        .to_vec();
        order_by_indexes.reverse();
        for i in order_by_indexes {
            final_lines.sort_by(|a, b| a.get_values()[*i].cmp(&b.get_values()[*i]));
        }
        final_lines
    }
}
