mod auth_challenge;
mod auth_response;
mod auth_success;
mod authenticate;
mod error;
mod query;
mod ready;
mod result;
mod startup;

use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::body::Body;
use crate::frame::Frame;

use crate::adapter::auth_challenge::AuthChallengeAdapter;
pub use crate::adapter::auth_response::AuthResponseAdapter;
use crate::adapter::auth_success::AuthSuccessAdapter;
pub use authenticate::AuthenticateAdapter;
pub use error::ErrorAdapter;
pub use query::QueryAdapter;
pub use ready::ReadyAdapter;
pub use result::ResultAdapter;
pub use startup::StartupAdapter;
//use crate::adapter::options::OptionsAdapter;

/// Adaptador el frame
///
/// El adaptador es el encargado de transformar el frame en una estructura más
/// fácil de manipular.
///
/// # Tipos de adaptadores
///
/// - QueryAdapter: Adaptador para el cuerpo de una consulta.
/// - ResultAdapter: Adaptador para el cuerpo de un resultado.
/// - StartupAdapter: Adaptador para el cuerpo de inicio.
#[derive(Debug)]
pub enum FrameAdapter {
    Query(QueryAdapter),
    Result(ResultAdapter),
    Error(ErrorAdapter),
    Startup(StartupAdapter),
    Ready(ReadyAdapter),
    Authenticate(AuthenticateAdapter),
    AuthChallenge(AuthChallengeAdapter),
    AuthSuccess(AuthSuccessAdapter),
    AuthResponse(AuthResponseAdapter),
}

impl FrameAdapter {
    /// Crea un nuevo adaptador de frame.
    pub fn new(frame: Frame) -> Self {
        match frame.body {
            Body::Query(b) => FrameAdapter::Query(QueryAdapter::new(frame.header, b)),
            Body::Result(b) => FrameAdapter::Result(ResultAdapter::new(frame.header, b)),
            Body::Startup(b) => FrameAdapter::Startup(StartupAdapter::new(frame.header, b)),
            Body::Ready(b) => FrameAdapter::Ready(ReadyAdapter::new(frame.header, b)),
            Body::Error(b) => FrameAdapter::Error(ErrorAdapter::new(frame.header, b)),
            Body::Authenticate(b) => {
                FrameAdapter::Authenticate(AuthenticateAdapter::new(frame.header, b))
            }
            Body::AuthResponse(b) => {
                FrameAdapter::AuthResponse(AuthResponseAdapter::new(frame.header, b))
            }
            Body::AuthChallenge(b) => {
                FrameAdapter::AuthChallenge(AuthChallengeAdapter::new(frame.header, b))
            }
            Body::AuthSuccess(b) => {
                FrameAdapter::AuthSuccess(AuthSuccessAdapter::new(frame.header, b))
            }
            _ => unimplemented!(),
        }
    }

    pub fn new_query(frame: Frame) -> Result<QueryAdapter, ErrorBody> {
        if let Body::Query(b) = frame.body {
            Ok(QueryAdapter::new(frame.header, b))
        } else {
            Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid body: expected query",
            ))
        }
    }

    pub fn new_result(frame: Frame) -> Result<ResultAdapter, ErrorBody> {
        if let Body::Result(b) = frame.body {
            Ok(ResultAdapter::new(frame.header, b))
        } else {
            Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid body: expected result",
            ))
        }
    }

    pub fn new_startup(frame: Frame) -> Result<StartupAdapter, ErrorBody> {
        if let Body::Startup(b) = frame.body {
            Ok(StartupAdapter::new(frame.header, b))
        } else {
            Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid body: expected startup",
            ))
        }
    }

    pub fn new_ready(frame: Frame) -> Result<ReadyAdapter, ErrorBody> {
        if let Body::Ready(b) = frame.body {
            Ok(ReadyAdapter::new(frame.header, b))
        } else {
            Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid body: expected ready",
            ))
        }
    }
}
