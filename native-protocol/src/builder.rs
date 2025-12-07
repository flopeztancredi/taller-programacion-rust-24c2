use crate::builder::auth_challenge::AuthChallengeBuilder;
use crate::builder::auth_response::AuthResponseBuilder;
use crate::builder::auth_success::AuthSuccessBuilder;
use crate::builder::authenticate::AuthenticateBuilder;
use crate::builder::execute::ExecuteBuilder;
use crate::builder::options::OptionsBuilder;
use crate::builder::prepare::PrepareBuilder;
use crate::builder::ready::ReadyBuilder;
use crate::builder::register::RegisterBuilder;
use crate::builder::supported::SupportedBuilder;
use crate::errors::ErrorCode;
use crate::frame::header;
use crate::frame::header::opcode::Opcode;
use crate::frame::header::Header;
pub use crate::frame::utils::types::{CQLType, CQLValue, ConsistencyLvl};
use crate::Frame;
use crate::{builder::error::ErrorBuilder, frame::body::Body};
use query::QueryBuilder;
use result::ResultBuilder;
use startup::StartupBuilder;

mod auth_challenge;
mod auth_response;
mod auth_success;
mod authenticate;
mod error;
mod execute;
mod options;
mod prepare;
mod query;
mod ready;
mod register;
mod result;
mod startup;
mod supported;

#[derive(PartialEq)]
pub enum ResultKind {
    Void = 1,
    Rows,
    SetKeyspace,
    Prepared,
    SchemaChange,
}

// pub struct FrameBuilder {
//     header: Header,
//     body: Body,
// }

#[derive(Default)]
pub struct FrameBuilder {
    flag_compression: bool,
    flag_tracing: bool,
    flag_custom_payload: bool,
    flag_warning: bool,
    flag_beta: bool,
    stream_id: u16,
}

impl FrameBuilder {
    pub fn set_compression(mut self, compression: bool) -> Self {
        self.flag_compression = compression;
        self
    }

    pub fn set_tracing(mut self, tracing: bool) -> Self {
        self.flag_tracing = tracing;
        self
    }

    pub fn set_custom_payload(mut self, custom_payload: bool) -> Self {
        self.flag_custom_payload = custom_payload;
        self
    }

    pub fn set_warning(mut self, warning: bool) -> Self {
        self.flag_warning = warning;
        self
    }

    pub fn set_beta(mut self, beta: bool) -> Self {
        self.flag_beta = beta;
        self
    }

    pub fn set_stream(mut self, stream: u16) -> Self {
        self.stream_id = stream;
        self
    }
}

impl FrameBuilder {
    /**********\
    | Requests |
    \**********/

    fn build_header(self, is_request: bool, opcode: Opcode, has_flags: bool) -> Header {
        let header = Header::default(is_request, opcode);
        if has_flags {
            header
                .set_flag(header::FLAG_COMPRESSION, self.flag_compression)
                .set_flag(header::FLAG_TRACING, self.flag_tracing)
                .set_flag(header::FLAG_CUSTOM_PAYLOAD, self.flag_custom_payload)
                .set_flag(header::FLAG_WARNING, self.flag_warning)
                .set_flag(header::FLAG_BETA, self.flag_beta)
                .set_stream(self.stream_id)
        } else {
            header
        }
    }

    pub fn startup_builder(self) -> StartupBuilder {
        StartupBuilder::new(self.build_header(true, Opcode::Startup, false))
    }

    // pub fn auth_response_builder() -> AuthResponseBuilder {
    //     let header = Header::default(true, Opcode::AuthResponse);
    //     AuthResponseBuilder::new(header)
    // }

    pub fn options_builder(self) -> OptionsBuilder {
        OptionsBuilder::new(self.build_header(true, Opcode::Options, false))
    }

    pub fn query_builder(self) -> QueryBuilder {
        QueryBuilder::new(self.build_header(true, Opcode::Query, true))
    }

    pub fn prepare_builder(self) -> PrepareBuilder {
        PrepareBuilder::new(self.build_header(true, Opcode::Prepare, true))
    }

    pub fn execute_builder(self) -> ExecuteBuilder {
        ExecuteBuilder::new(self.build_header(true, Opcode::Execute, true))
    }

    // pub fn batch_builder() -> BatchBuilder {
    //     BatchBuilder::new(Header::default(true, Opcode::Batch, true))
    // }

    pub fn register_builder(self) -> RegisterBuilder {
        RegisterBuilder::new(self.build_header(true, Opcode::Register, true))
    }

    /***********\
    | Responses |
    \***********/

    pub fn error_builder(self, error_code: ErrorCode, error_message: &str) -> ErrorBuilder {
        ErrorBuilder::new(
            self.build_header(false, Opcode::Error, false),
            error_code,
            error_message,
        )
    }

    pub fn ready_builder(self) -> ReadyBuilder {
        ReadyBuilder::new(self.build_header(false, Opcode::Ready, true))
    }

    // pub fn authenticate_builder() -> AuthenticateBuilder {
    //     AuthenticateBuilder::new(Header::default(false, Opcode::Authenticate, false))
    // }

    pub fn supported_builder(self) -> SupportedBuilder {
        SupportedBuilder::new(self.build_header(false, Opcode::Supported, false))
    }

    pub fn result_builder(self, kind: ResultKind) -> ResultBuilder {
        ResultBuilder::new(self.build_header(false, Opcode::Result, false), kind)
    }

    pub fn auth_challenge_builder(self) -> AuthChallengeBuilder {
        AuthChallengeBuilder::new(self.build_header(false, Opcode::AuthChallenge, false))
    }

    pub fn auth_success_builder(self) -> AuthSuccessBuilder {
        AuthSuccessBuilder::new(self.build_header(false, Opcode::AuthSuccess, false))
    }

    pub fn auth_response_builder(self) -> AuthResponseBuilder {
        AuthResponseBuilder::new(self.build_header(true, Opcode::AuthResponse, false))
    }

    pub fn authenticate_builder(self) -> AuthenticateBuilder {
        AuthenticateBuilder::new(self.build_header(true, Opcode::Authenticate, false))
    }

    pub fn from(frame: Frame) -> ResultBuilder {
        match frame.opcode() {
            Opcode::Result => {
                let body = match frame.body {
                    Body::Result(body) => body,
                    _ => panic!("Invalid body: expected result"),
                };
                ResultBuilder::from(frame.header, body)
            }
            _ => unimplemented!(),
        }
    }

    // pub fn event_builder() -> EventBuilder {
    //     EventBuilder::new(Header::default(false, Opcode::Event, false))
    // }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::body::Body;
    use crate::frame::Frame;

    #[test]
    fn test_startup() {
        let frame = FrameBuilder::default()
            .startup_builder()
            .set_compression("snappy")
            .unwrap()
            .build();

        let mut expected = Frame {
            header: Header::default(true, Opcode::Startup),
            body: Body::Startup(Body::startup()),
        };
        let Body::Startup(ref mut body) = expected.body else {
            panic!("Invalid body: expected startup");
        };
        body.set_compression("snappy".to_string()).unwrap();

        assert_eq!(frame, expected);
    }

    #[test]
    fn test_query() {
        let frame = FrameBuilder::default()
            .set_stream(1)
            .query_builder()
            .set_query("SELECT * FROM test")
            .unwrap()
            .set_consistency(ConsistencyLvl::One)
            .unwrap()
            .set_values(vec!["value".to_string()])
            .unwrap()
            .set_skip_metadata()
            .unwrap()
            .set_page_size(10)
            .unwrap()
            .set_paging_state(vec![0, 1, 2, 3])
            .unwrap()
            .set_serial_consistency(ConsistencyLvl::LocalSerial)
            .unwrap()
            .set_timestamp(123456789)
            .unwrap()
            .set_name_values(vec!["name".to_string()], vec!["value".to_string()])
            .unwrap()
            .set_keyspace("keyspace")
            .unwrap()
            .set_now_in_seconds(123456789)
            .unwrap()
            .build();

        let body = Body::query()
            .set_query("SELECT * FROM test")
            .set_consistency(ConsistencyLvl::One)
            .set_values(vec!["value".to_string()])
            .set_result_page_size(10)
            .set_paging_state(vec![0, 1, 2, 3])
            .set_serial_consistency(ConsistencyLvl::LocalSerial)
            .unwrap()
            .set_timestamp(123456789)
            .set_name_values(vec!["name".to_string()], vec!["value".to_string()])
            .unwrap()
            .set_keyspace("keyspace")
            .set_now_in_seconds(123456789)
            .set_flag(0x01)
            .unwrap()
            .set_flag(0x02)
            .unwrap()
            .set_flag(0x04)
            .unwrap()
            .set_flag(0x08)
            .unwrap()
            .set_flag(0x10)
            .unwrap()
            .set_flag(0x20)
            .unwrap()
            .set_flag(0x40)
            .unwrap()
            .set_flag(0x80)
            .unwrap()
            .set_flag(0x100)
            .unwrap();
        let expected = Frame::new(
            Header::default(true, Opcode::Query).set_stream(1),
            Body::Query(body),
        );

        assert_eq!(frame, expected);
    }

    #[test]
    fn test_result() {
        let frame = FrameBuilder::default()
            .result_builder(ResultKind::Rows)
            .set_global_table_spec("keyspace", "table")
            .unwrap()
            .set_new_metadata(123)
            .unwrap()
            .add_col("col1", CQLType::Int, None, None)
            .unwrap()
            .add_col("col2", CQLType::Text, None, None)
            .unwrap()
            .add_row(vec![CQLValue::Int(1), CQLValue::Text("value".to_string())])
            .unwrap()
            .build();

        let body = Body::result(ResultKind::Rows)
            .set_global_table_spec("keyspace", "table")
            .unwrap()
            .set_flag(0x01)
            .unwrap()
            .set_flag(0x08)
            .unwrap()
            .set_new_metadata(123)
            .unwrap()
            .add_col("col1", CQLType::Int, None, None)
            .unwrap()
            .add_col("col2", CQLType::Text, None, None)
            .unwrap()
            .add_row(vec![CQLValue::Int(1), CQLValue::Text("value".to_string())])
            .unwrap();
        let expected = Frame::new(Header::default(false, Opcode::Result), Body::Result(body));

        assert_eq!(frame, expected);
    }
}
