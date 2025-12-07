use crate::builder::ResultKind;
use crate::errors::{ErrorBody, ErrorCode};
pub use crate::frame::body::{
    auth_challenge::AuthChallengeBody, auth_response::AuthResponseBody,
    auth_success::AuthSuccessBody, authenticate::AuthenticateBody, execute::ExecuteBody,
    options::OptionsBody, prepare::PrepareBody, query::QueryBody, ready::ReadyBody,
    register::RegisterBody, result::ResultBody, startup::StartupBody, supported::SupportedBody,
};
use event::EventBody;

use super::header::opcode::Opcode;

mod auth_challenge;
mod auth_response;
mod auth_success;
mod authenticate;
mod batch;
mod error;
mod event;
mod execute;
mod options;
mod prepare;
pub mod query;
mod ready;
mod register;
pub mod result;
pub mod startup;
mod supported;

#[derive(Debug, PartialEq)]
pub enum Body {
    Startup(StartupBody),
    AuthResponse(AuthResponseBody),
    Options(OptionsBody),
    Query(QueryBody),
    Prepare(PrepareBody),
    Execute(ExecuteBody),
    // Batch(BatchBody),
    Register(RegisterBody),
    Error(ErrorBody),
    Ready(ReadyBody),
    Authenticate(AuthenticateBody),
    Supported(SupportedBody),
    Result(ResultBody),
    Event(EventBody),
    AuthChallenge(AuthChallengeBody),
    AuthSuccess(AuthSuccessBody),
}

impl Body {
    pub fn serialize(&self, opcode: &Opcode) -> Result<Vec<u8>, ErrorBody> {
        match (opcode, self) {
            (Opcode::Startup, Body::Startup(startup)) => startup.serialize(),
            (Opcode::AuthResponse, Body::AuthResponse(auth_response)) => auth_response.serialize(),
            (Opcode::Options, Body::Options(_)) => Ok(vec![]),
            (Opcode::Query, Body::Query(query)) => query.serialize(),
            (Opcode::Prepare, Body::Prepare(prepare)) => prepare.serialize(),
            (Opcode::Execute, Body::Execute(execute)) => execute.serialize(),
            // (Opcode::Batch, Body::Batch(_)) => Ok(vec![]),
            (Opcode::Register, Body::Register(register)) => register.serialize(),
            (Opcode::Error, Body::Error(error)) => error.serialize(),
            (Opcode::Ready, Body::Ready(_)) => Ok(vec![]),
            (Opcode::Authenticate, Body::Authenticate(authenticate)) => authenticate.serialize(),
            (Opcode::Supported, Body::Supported(supported)) => supported.serialize(),
            (Opcode::Result, Body::Result(result)) => result.serialize(),
            (Opcode::Event, Body::Event(event_body)) => event_body.serialize(),
            (Opcode::AuthChallenge, Body::AuthChallenge(auth_challenge)) => {
                auth_challenge.serialize()
            }
            (Opcode::AuthSuccess, Body::AuthSuccess(auth_success)) => auth_success.serialize(),
            _ => Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Serialize not yet implemented",
            )),
        }
    }

    pub fn deserialize(buffer: &mut Vec<u8>, opcode: &Opcode) -> Result<Body, ErrorBody> {
        match *opcode {
            Opcode::Startup => StartupBody::deserialize(buffer),
            Opcode::AuthResponse => AuthResponseBody::deserialize(buffer),
            Opcode::Options => OptionsBody::deserialize(buffer),
            Opcode::Query => QueryBody::deserialize(buffer),
            Opcode::Prepare => PrepareBody::deserialize(buffer),
            Opcode::Execute => ExecuteBody::deserialize(buffer),
            // Opcode::Batch => BatchBody::deserialize(buffer),
            Opcode::Register => RegisterBody::deserialize(buffer),
            Opcode::Error => ErrorBody::deserialize(buffer),
            Opcode::Ready => ReadyBody::deserialize(buffer),
            Opcode::Authenticate => AuthenticateBody::deserialize(buffer),
            Opcode::Supported => SupportedBody::deserialize(buffer),
            Opcode::Result => ResultBody::deserialize(buffer),
            //Opcode::Event => EventBody::deserialize(buffer),
            Opcode::AuthChallenge => AuthChallengeBody::deserialize(buffer),
            Opcode::AuthSuccess => AuthSuccessBody::deserialize(buffer),
            _ => Err(ErrorBody::new(ErrorCode::Protocol, "Not yet implemented")),
        }
    }
}

impl From<ErrorBody> for Body {
    fn from(body: ErrorBody) -> Self {
        Body::Error(body)
    }
}

// Constructors
impl Body {
    /**********\
    | Requests |
    \**********/

    pub fn startup() -> StartupBody {
        StartupBody::default()
    }

    pub fn auth_response() -> AuthResponseBody {
        AuthResponseBody::default()
    }

    pub fn options() -> OptionsBody {
        OptionsBody
    }

    pub fn query() -> QueryBody {
        QueryBody::default()
    }

    pub fn prepare() -> PrepareBody {
        PrepareBody::default()
    }

    pub fn execute() -> ExecuteBody {
        ExecuteBody::default()
    }

    // pub fn batch() -> BatchBody {
    //     BatchBody::default()
    // }

    pub fn register() -> RegisterBody {
        RegisterBody::default()
    }

    /***********\
    | Responses |
    \***********/

    pub fn error(code: ErrorCode, message: &str) -> ErrorBody {
        ErrorBody::new(code, message)
    }

    pub fn ready() -> ReadyBody {
        ReadyBody::new()
    }

    pub fn authenticate() -> AuthenticateBody {
        AuthenticateBody::default()
    }

    pub fn supported() -> SupportedBody {
        SupportedBody::default()
    }

    pub fn result(kind: ResultKind) -> ResultBody {
        match kind {
            ResultKind::Void => ResultBody::Void,
            ResultKind::Rows => ResultBody::Rows(Default::default()),
            ResultKind::SetKeyspace => ResultBody::SetKeyspace(Default::default()),
            ResultKind::Prepared => ResultBody::Prepared(Default::default()),
            ResultKind::SchemaChange => ResultBody::SchemaChange(Default::default()),
        }
    }

    pub fn event() -> EventBody {
        EventBody::default()
    }

    pub fn auth_challenge() -> AuthChallengeBody {
        AuthChallengeBody::default()
    }

    pub fn auth_success() -> AuthSuccessBody {
        AuthSuccessBody::default()
    }
}
