use crate::app::AviationApp;
use crate::connections::messenger::{Messenger, CONSISTENCY_ERR};
use native_protocol::builder::ConsistencyLvl;
use native_protocol::{FrameAdapter, FrameBuilder};
use rustls::pki_types::CertificateDer;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use std::fs::File;
use std::io::{BufReader, Write};
use std::net::TcpStream;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Estructura para almacenar las consultas a realizar
///
/// # Variantes
///
/// - `Airports`: Consulta para obtener los aeropuertos
/// - `Flights(String, chrono::NaiveDate)`: Consulta para obtener los vuelos de un aeropuerto en una fecha
pub enum Query {
    _Airports,
    Flights(String, chrono::NaiveDate, ConsistencyLvl),
    UpdateFlight(String, chrono::NaiveDate, String, i32, String, String),
    CreateFlight(
        chrono::NaiveDate,
        String,
        String,
        String,
        String,
        String,
        i32,
        f64,
        f64,
        f64,
        f64,
        String,
    ),
}

/// Estructura para manejar las conexiones
///
/// # Campos
///
/// - `addresses`: Direcciones de los servidores
/// - `airports`: Aeropuertos
pub struct Manager {
    addresses: Vec<String>,
    airports: Arc<Mutex<AviationApp>>,
}

impl Manager {
    /// Crea un nuevo manejador de conexiones
    pub fn new(addresses: Vec<String>, airports: Arc<Mutex<AviationApp>>) -> Self {
        Manager {
            addresses,
            airports,
        }
    }

    /// Devuelve la dirección en la posición `counter`
    fn get_address(&self, counter: usize) -> &str {
        &self.addresses[counter]
    }

    /// Inicia el hilo de conexiones
    pub fn run(self) -> mpsc::Sender<Query> {
        let (tx, rx) = mpsc::channel::<Query>();
        thread::spawn(move || {
            let mut counter = 0;
            loop {
                println!("Connecting to {}", &self.get_address(counter));
                let mut stream = self.establish(self.get_address(counter));
                while stream.is_err() {
                    println!("Failed to connect to {}", &self.get_address(counter));
                    counter = if counter < self.addresses.len() - 1 {
                        counter + 1
                    } else {
                        0
                    };
                    thread::sleep(Duration::from_secs(1));
                    println!("Connecting to {}", &self.get_address(counter));
                    stream = self.establish(self.get_address(counter));
                }
                println!("Connected to {}", &self.get_address(counter));

                let lock = Arc::new(Mutex::new(stream.unwrap()));
                if let Err(e) =
                    Messenger::new(Arc::clone(&lock), Arc::clone(&self.airports)).get_airports()
                {
                    if e != CONSISTENCY_ERR {
                        println!("{}", e);
                        continue;
                    }
                };

                while let Ok(query) = rx.recv() {
                    match query {
                        Query::_Airports => {
                            if let Err(e) =
                                Messenger::new(Arc::clone(&lock), Arc::clone(&self.airports))
                                    .get_airports()
                            {
                                if e != CONSISTENCY_ERR {
                                    println!("{}", e);
                                    break;
                                }
                            };
                        }
                        Query::Flights(airport, date, consistency) => {
                            if let Err(e) =
                                Messenger::new(Arc::clone(&lock), Arc::clone(&self.airports))
                                    .set_consistency(consistency)
                            {
                                println!("{}", e);
                                break;
                            }
                            if let Err(e) =
                                Messenger::new(Arc::clone(&lock), Arc::clone(&self.airports))
                                    .get_flights(airport, date)
                            {
                                if e != CONSISTENCY_ERR {
                                    println!("{}", e);
                                    break;
                                }
                            };
                        }
                        Query::UpdateFlight(
                            airport,
                            date,
                            airline,
                            flight_number,
                            time,
                            status,
                        ) => {
                            if let Err(e) =
                                Messenger::new(Arc::clone(&lock), Arc::clone(&self.airports))
                                    .update_flight(
                                        airport,
                                        status,
                                        date,
                                        time,
                                        airline,
                                        flight_number,
                                    )
                            {
                                if e != CONSISTENCY_ERR {
                                    println!("{}", e);
                                    break;
                                }
                            };
                        }
                        Query::CreateFlight(
                            date,
                            airport,
                            airport_2,
                            time,
                            time_2,
                            air_code,
                            flight_num,
                            speed,
                            lat,
                            long,
                            fuel,
                            status,
                        ) => {
                            if let Err(e) =
                                Messenger::new(Arc::clone(&lock), Arc::clone(&self.airports))
                                    .insert_flight(
                                        date, airport, airport_2, time, time_2, air_code,
                                        flight_num, speed, lat, long, fuel, status,
                                    )
                            {
                                if e != CONSISTENCY_ERR {
                                    println!("{}", e);
                                    break;
                                }
                            };
                        }
                    }
                }
                thread::sleep(Duration::from_secs(3));
            }
        });
        tx
    }

    /// Establece la conexión con la dirección `address` y envía el mensaje de inicio
    fn establish(&self, address: &str) -> Result<StreamOwned<ClientConnection, TcpStream>, ()> {
        // Establish connection
        let client_conn = Manager::tls_connection().map_err(|_| ())?;
        let stream = TcpStream::connect(address).map_err(|_| ())?;
        let mut tls_stream = StreamOwned::new(client_conn, stream);

        // Send STARTUP
        let mut frame = FrameBuilder::default().startup_builder().build();
        let serialized = frame.serialize().map_err(|_| {
            println!("Couldn't serialize");
        })?;
        let _ = tls_stream.write(&serialized);

        // Receive READY or AUTHENTICATE
        let response = native_protocol::deserialize(&mut tls_stream).map_err(|_| {
            println!("Couldn't deserialize");
        })?;
        match FrameAdapter::new(response) {
            FrameAdapter::Ready(_) => self.handle_ready(&mut tls_stream)?,
            FrameAdapter::Authenticate(_) => self.handle_authenticate(&mut tls_stream)?,
            FrameAdapter::Error(e) => {
                println!("{:?}", e);
                return Err(());
            }
            _ => return Err(()),
        }

        Ok(tls_stream)
    }

    fn handle_ready(
        &self,
        stream: &mut StreamOwned<ClientConnection, TcpStream>,
    ) -> Result<(), ()> {
        // Use KEYSPACE
        let mut frame = FrameBuilder::default()
            .query_builder()
            .set_query("USE airlines;")
            .unwrap()
            .build();
        let serialized = frame.serialize().map_err(|_| ())?;
        let _ = stream.write(&serialized);

        // Receive RESULT
        let response = native_protocol::deserialize(stream).map_err(|_| ())?;
        match FrameAdapter::new(response) {
            FrameAdapter::Result(_) => (),
            FrameAdapter::Error(e) => {
                println!("{:?}", e);
                return Err(());
            }
            _ => return Err(()),
        }

        Ok(())
    }

    fn handle_authenticate(
        &self,
        stream: &mut StreamOwned<ClientConnection, TcpStream>,
    ) -> Result<(), ()> {
        // Send AUTH_RESPONSE
        let mut frame = FrameBuilder::default()
            .auth_response_builder()
            .set_token("app\ncontrasena".as_bytes().to_vec())
            .build();
        let serialized = frame.serialize().map_err(|_| ())?;
        let _ = stream.write(&serialized);

        // Receive READY
        let response = native_protocol::deserialize(stream).map_err(|_| ())?;
        match FrameAdapter::new(response) {
            FrameAdapter::Ready(_) => self.handle_ready(stream),
            FrameAdapter::AuthSuccess(_) => self.handle_ready(stream),
            FrameAdapter::Error(e) => {
                println!("{:?}", e);
                self.handle_authenticate(stream)
            }
            _ => Err(()),
        }
    }

    fn load_certs(filename: &str) -> Result<CertificateDer<'static>, Box<dyn std::error::Error>> {
        let certfile = File::open(filename)?;
        let mut reader = BufReader::new(certfile);
        let certs: Result<Vec<_>, _> = rustls_pemfile::certs(&mut reader).collect();
        let certs = certs?;

        certs
            .into_iter()
            .next()
            .ok_or_else(|| "no certificate found".into())
    }

    fn tls_connection() -> Result<ClientConnection, Box<dyn std::error::Error>> {
        let mut root_store = RootCertStore::empty();
        root_store.add(Manager::load_certs("./credentials/cert.pem")?)?;

        let config = ClientConfig::builder()
            .with_root_certificates(root_store)
            .with_no_client_auth();

        let server_name = "localhost".try_into()?;
        let client_config = Arc::new(config);
        Ok(ClientConnection::new(client_config, server_name)?)
    }
}
