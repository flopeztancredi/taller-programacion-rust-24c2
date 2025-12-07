use native_protocol::{Frame, FrameAdapter, FrameBuilder};
use rustls::{
    pki_types::CertificateDer, ClientConfig, ClientConnection, RootCertStore, StreamOwned,
};
use std::{
    fs::File,
    io::{BufReader, Read, Write},
    net::TcpStream,
    str,
    sync::{Arc, Mutex},
    thread::sleep,
    time::Duration,
};

use crate::interface::{ask_for_option, interactive_interface, plain_interface};
use crate::simulator::DataClientCall;

pub fn safe_unwrap<T, U: std::fmt::Debug>(result: Result<T, U>) -> Result<T, ()> {
    result.map_err(|e| {
        println!("{:?}", e);
    })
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

pub fn tls_connection() -> Result<ClientConnection, Box<dyn std::error::Error>> {
    let mut root_store = RootCertStore::empty();
    root_store.add(load_certs("./credentials/cert.pem")?)?;

    let config = ClientConfig::builder()
        .with_root_certificates(root_store)
        .with_no_client_auth();

    let server_name = "localhost".try_into()?;
    let client_config = Arc::new(config);
    Ok(ClientConnection::new(client_config, server_name)?)
}

pub fn init_terminal(stream: StreamOwned<ClientConnection, TcpStream>) -> Result<(), ()> {
    let lock = Arc::new(Mutex::new(stream));
    try_to_connect_client(lock)?;
    Ok(())
}

fn try_to_connect_client(
    lock: Arc<Mutex<StreamOwned<ClientConnection, TcpStream>>>,
) -> Result<(), ()> {
    let startup = safe_unwrap(
        FrameBuilder::default()
            .startup_builder()
            .build()
            .serialize(),
    )?;
    std::panic::set_hook(Box::new(|_| {}));
    let frame = trade_with_server(Arc::clone(&lock), startup)?;
    match FrameAdapter::new(frame) {
        FrameAdapter::Ready(_) => {
            println!("Conexión con el servidor establecida.");
            #[cfg(not(feature = "script_mode"))]
            {
                interactive_interface(lock, DataClientCall::First);
            }
            #[cfg(feature = "script_mode")]
            {
                plain_interface(lock)?;
            }
        }
        FrameAdapter::Authenticate(_) => {
            #[cfg(not(feature = "script_mode"))]
            {
                println!("Conexión con el servidor establecida. Se requiere autenticación.\n");
            }
            ask_for_user_password(lock)?;
        }
        _ => {
            println!("Error: Unexpected frame.");
            return Err(());
        }
    }
    Ok(())
}

fn ask_for_user_password(
    lock: Arc<Mutex<StreamOwned<ClientConnection, TcpStream>>>,
) -> Result<(), ()> {
    let mut user: String;
    let mut password: String;
    #[cfg(not(feature = "script_mode"))]
    {
        user = ask_for_option("Usuario");
        password = ask_for_option("Contraseña");
    }
    #[cfg(feature = "script_mode")]
    {
        user = "admin".to_string();
        password = "wrapper_monke".to_string();
    }
    let Ok(auth_response) = FrameBuilder::default()
        .auth_response_builder()
        .set_token(format!("{}\n{}", user, password).as_bytes().to_vec())
        .build()
        .serialize()
    else {
        println!("Error al serializar usuario y contraseña");
        return ask_for_user_password(lock);
    };

    let frame = trade_with_server(Arc::clone(&lock), auth_response)?;
    match FrameAdapter::new(frame) {
        FrameAdapter::AuthSuccess(_) => {
            #[cfg(not(feature = "script_mode"))]
            {
                interactive_interface(lock, DataClientCall::First);
            }
            #[cfg(feature = "script_mode")]
            {
                plain_interface(lock)?;
            }
        }
        FrameAdapter::Error(error) => {
            println!(
                "\nCódigo de error: {:?}\nMensaje de error: {}",
                error.error_code(),
                error.error_message()
            );
            let _ = try_to_connect_client(lock);
        }
        _ => {
            println!("Error: Unexpected frame.");
            return Err(());
        }
    }
    Ok(())
}

pub fn trade_with_server<S: Write + Read>(
    lock: Arc<Mutex<S>>,
    request: Vec<u8>,
) -> Result<Frame, ()> {
    let mut stream;
    match lock.lock() {
        Ok(s) => {
            stream = s;
        }
        Err(e) => {
            println!("Error: {:?}", e);
            return Err(());
        }
    }
    let _ = (*stream).write(&request).unwrap();
    match native_protocol::deserialize(&mut *stream) {
        Ok(frame) => Ok(frame),
        Err(_) => {
            panic!();
        }
    }
}
