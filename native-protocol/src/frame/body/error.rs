use crate::errors::{ErrorBody, ErrorCode, WriteType};
use crate::frame::body::Body;
use crate::frame::utils::{deserialization, serialization::*};
use std::fmt::Display;
use std::fmt::Error;
use std::fmt::Formatter;
use std::vec;

impl Display for ErrorBody {
    fn fmt(&self, f: &mut Formatter) -> Result<(), Error> {
        write!(f, "Error: {:?} - {}", self.error_code, self.error_message)
    }
}

impl ErrorBody {
    pub fn new(error_code: ErrorCode, error_message: &str) -> Self {
        let error_message = error_message.to_string();
        ErrorBody {
            error_code,
            error_message,
        }
    }

    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        let (mut code, mut r) = error_code_to_bytes(&self.error_code)?;
        s.append(&mut code);
        s.append(&mut string(&self.error_message, short));
        s.append(&mut r);

        Ok(s)
    }

    pub fn deserialize(buffer: &mut Vec<u8>) -> Result<Body, ErrorBody> {
        let error_code_buf = deserialization::int(buffer)?;
        let error_message = deserialization::string(buffer)?;
        let error_code = match error_code_buf {
            0x0000 => ErrorCode::Server,
            0x000A => ErrorCode::Protocol,
            0x0100 => ErrorCode::Authentication,
            0x1000 => ErrorCode::Unavailable {
                consistency_lvl: deserialization::consistency(buffer)?,
                required: deserialization::int(buffer)?,
                alive: deserialization::int(buffer)?,
            },
            0x1001 => ErrorCode::Overloaded,
            0x1002 => ErrorCode::IsBootstrapping,
            0x1003 => ErrorCode::Truncate,
            0x1100 => ErrorCode::WriteTimeout {
                consistency_lvl: deserialization::consistency(buffer)?,
                received: deserialization::int(buffer)?,
                blockfor: deserialization::int(buffer)?,
                wr_type: writetype(buffer)?,
                contentions: match deserialization::short(buffer) {
                    Ok(short) => Some(short),
                    Err(_) => None,
                },
            },
            0x1200 => ErrorCode::ReadTimeout {
                consistency_lvl: deserialization::consistency(buffer)?,
                received: deserialization::int(buffer)?,
                blockfor: deserialization::int(buffer)?,
                data_present: deserialization::byte(buffer)? != 0,
            },
            0x1300 => ErrorCode::ReadFailure {
                consistency_lvl: deserialization::consistency(buffer)?,
                received: deserialization::int(buffer)?,
                blockfor: deserialization::int(buffer)?,
                reasonmap: deserialization::reasonmap(buffer)?,
                data_present: deserialization::byte(buffer)? != 0,
            },
            0x1400 => ErrorCode::FunctionFailure {
                keyspace: deserialization::string(buffer)?,
                function: deserialization::string(buffer)?,
                arg_types: deserialization::string_list(buffer)?,
            },
            0x1500 => ErrorCode::WriteFailure {
                consistency_lvl: deserialization::consistency(buffer)?,
                received: deserialization::int(buffer)?,
                blockfor: deserialization::int(buffer)?,
                reasonmap: deserialization::reasonmap(buffer)?,
                wr_type: writetype(buffer)?,
            },
            0x1600 => ErrorCode::CdcWriteFailure,
            0x1700 => ErrorCode::CdcWriteUnknown {
                consistency_lvl: deserialization::consistency(buffer)?,
                received: deserialization::int(buffer)?,
                blockfor: deserialization::int(buffer)?,
            },
            0x2000 => ErrorCode::Syntax,
            0x2100 => ErrorCode::Unauthorized,
            0x2200 => ErrorCode::Invalid,
            0x2300 => ErrorCode::Config,
            0x2400 => ErrorCode::AlreadyExists {
                keyspace: deserialization::string(buffer)?,
                table: deserialization::string(buffer)?,
            },
            0x2500 => ErrorCode::Unprepared,
            _ => {
                return Err(ErrorBody::new(ErrorCode::Protocol, "Invalid error code"));
            }
        };

        ok_parse_ending(buffer, error_code, error_message)
    }

    pub fn error_code(&self) -> &ErrorCode {
        &self.error_code
    }

    pub fn error_message(&self) -> &str {
        &self.error_message
    }
}

fn ok_parse_ending(
    buffer: &mut [u8],
    error_code: ErrorCode,
    error_message: String,
) -> Result<Body, ErrorBody> {
    if buffer.is_empty() {
        Ok(Body::Error(ErrorBody {
            error_code,
            error_message,
        }))
    } else {
        Err(ErrorBody::new(ErrorCode::Protocol, "Body should be empty"))
    }
}

fn writetype(buffer: &mut Vec<u8>) -> Result<WriteType, ErrorBody> {
    let string = deserialization::string(buffer)?;
    match string.as_str() {
        "SIMPLE" => Ok(WriteType::Simple),
        "BATCH" => Ok(WriteType::Batch),
        "UNLOGGED_BATCH" => Ok(WriteType::UnloggedBatch),
        "COUNTER" => Ok(WriteType::Counter),
        "BATCH_LOG" => Ok(WriteType::BatchLog),
        "CAS" => Ok(WriteType::Cas),
        "VIEW" => Ok(WriteType::View),
        "CDC" => Ok(WriteType::Cdc),
        _ => Err(ErrorBody::new(ErrorCode::Protocol, "Invalid write type")),
    }
}

fn error_code_to_bytes(error_code: &ErrorCode) -> Result<(Vec<u8>, Vec<u8>), ErrorBody> {
    let mut s = vec![];
    match error_code {
        ErrorCode::Server => Ok((int(0x0000), s)),
        ErrorCode::Protocol => Ok((int(0x000A), vec![])),
        ErrorCode::Authentication => Ok((int(0x0100), vec![])),
        ErrorCode::Unavailable {
            consistency_lvl,
            required,
            alive,
        } => {
            s.append(&mut consistency(consistency_lvl)?);
            s.append(&mut int(*required as usize));
            s.append(&mut int(*alive as usize));
            Ok((int(0x1000), s))
        }
        ErrorCode::Overloaded => Ok((int(0x1001), vec![])),
        ErrorCode::IsBootstrapping => Ok((int(0x1002), vec![])),
        ErrorCode::Truncate => Ok((int(0x1003), vec![])),
        ErrorCode::WriteTimeout {
            consistency_lvl,
            received,
            blockfor,
            wr_type,
            contentions,
        } => {
            s.append(&mut consistency(consistency_lvl)?);
            s.append(&mut int(*received as usize));
            s.append(&mut int(*blockfor as usize));
            s.append(&mut write_type(wr_type));
            if let Some(contention) = contentions {
                if *wr_type == WriteType::Cas {
                    s.append(&mut short(*contention as usize));
                }
            }
            Ok((int(0x1100), s))
        }

        ErrorCode::ReadTimeout {
            consistency_lvl,
            received,
            blockfor,
            data_present,
        } => {
            s.append(&mut consistency(consistency_lvl)?);
            s.append(&mut int(*received as usize));
            s.append(&mut int(*blockfor as usize));
            if *data_present {
                s.push(0x01);
            } else {
                s.push(0x00);
            }
            Ok((int(0x1200), s))
        }

        ErrorCode::ReadFailure {
            consistency_lvl,
            received,
            blockfor,
            reasonmap,
            data_present,
        } => {
            s.append(&mut consistency(consistency_lvl)?);
            s.append(&mut int(*received as usize));
            s.append(&mut int(*blockfor as usize));
            s.append(&mut reason_map(reasonmap)?);
            if *data_present {
                s.push(0x01);
            } else {
                s.push(0x00);
            }
            Ok((int(0x1300), s))
        }

        ErrorCode::FunctionFailure {
            keyspace,
            function,
            arg_types,
        } => {
            s.append(&mut string(keyspace, short));
            s.append(&mut string(function, short));
            s.append(&mut string_list(arg_types));
            Ok((int(0x1400), s))
        }
        ErrorCode::WriteFailure {
            consistency_lvl,
            received,
            blockfor,
            reasonmap,
            wr_type,
        } => {
            s.append(&mut consistency(consistency_lvl)?);
            s.append(&mut int(*received as usize));
            s.append(&mut int(*blockfor as usize));
            s.append(&mut reason_map(reasonmap)?);
            s.append(&mut write_type(wr_type));
            Ok((int(0x1500), s))
        }
        ErrorCode::CdcWriteFailure => Ok((int(0x1600), vec![])),
        ErrorCode::CdcWriteUnknown {
            consistency_lvl,
            received,
            blockfor,
        } => {
            s.append(&mut consistency(consistency_lvl)?);
            s.append(&mut int(*received as usize));
            s.append(&mut int(*blockfor as usize));
            Ok((int(0x1700), s))
        }
        ErrorCode::Syntax => Ok((int(0x2000), vec![])),
        ErrorCode::Unauthorized => Ok((int(0x2100), vec![])),
        ErrorCode::Invalid => Ok((int(0x2200), vec![])),
        ErrorCode::Config => Ok((int(0x2300), vec![])),
        ErrorCode::AlreadyExists { keyspace, table } => {
            s.append(&mut string(keyspace, short));
            s.append(&mut string(table, short));
            Ok((int(0x2400), s))
        }
        ErrorCode::Unprepared => Ok((int(0x2500), vec![])),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crate::errors::WriteType;
    use crate::frame::utils::types::ConsistencyLvl;

    use super::*;

    #[test]
    fn test_serialization_error_code() {
        let r = vec![
            (ErrorCode::Server, vec![0x00, 0x00, 0x00, 0x00]),
            (ErrorCode::Protocol, vec![0x00, 0x00, 0x00, 0x0A]),
            (ErrorCode::Authentication, vec![0x00, 0x00, 0x01, 0x00]),
            (
                ErrorCode::Unavailable {
                    consistency_lvl: ConsistencyLvl::All,
                    required: 2,
                    alive: 2,
                },
                vec![0x00, 0x00, 0x10, 0x00],
            ),
            (ErrorCode::Overloaded, vec![0x00, 0x00, 0x10, 0x01]),
            (ErrorCode::IsBootstrapping, vec![0x00, 0x00, 0x10, 0x02]),
            (ErrorCode::Truncate, vec![0x00, 0x00, 0x10, 0x03]),
            (
                ErrorCode::WriteTimeout {
                    consistency_lvl: ConsistencyLvl::All,
                    received: 0,
                    blockfor: 0,
                    wr_type: WriteType::Batch,
                    contentions: None,
                },
                vec![0x00, 0x00, 0x11, 0x00],
            ),
            (
                ErrorCode::ReadTimeout {
                    consistency_lvl: ConsistencyLvl::All,
                    received: 0,
                    blockfor: 0,
                    data_present: false,
                },
                vec![0x00, 0x00, 0x12, 0x00],
            ),
            (
                ErrorCode::ReadFailure {
                    consistency_lvl: ConsistencyLvl::All,
                    received: 0,
                    blockfor: 0,
                    reasonmap: HashMap::new(),
                    data_present: false,
                },
                vec![0x00, 0x00, 0x13, 0x00],
            ),
            (
                ErrorCode::FunctionFailure {
                    keyspace: String::new(),
                    function: String::new(),
                    arg_types: vec![],
                },
                vec![0x00, 0x00, 0x14, 0x00],
            ),
            (
                ErrorCode::WriteFailure {
                    consistency_lvl: ConsistencyLvl::All,
                    received: 2,
                    blockfor: 0,
                    reasonmap: HashMap::new(),
                    wr_type: WriteType::Batch,
                },
                vec![0x00, 0x00, 0x15, 0x00],
            ),
            (ErrorCode::CdcWriteFailure, vec![0x00, 0x00, 0x16, 0x00]),
            (
                ErrorCode::CdcWriteUnknown {
                    consistency_lvl: ConsistencyLvl::All,
                    received: 0,
                    blockfor: 0,
                },
                vec![0x00, 0x00, 0x17, 0x00],
            ),
            (ErrorCode::Syntax, vec![0x00, 0x00, 0x20, 0x00]),
            (ErrorCode::Unauthorized, vec![0x00, 0x00, 0x21, 0x00]),
            (ErrorCode::Invalid, vec![0x00, 0x00, 0x22, 0x00]),
            (ErrorCode::Config, vec![0x00, 0x00, 0x23, 0x00]),
            (
                ErrorCode::AlreadyExists {
                    keyspace: String::new(),
                    table: String::new(),
                },
                vec![0x00, 0x00, 0x24, 0x00],
            ),
            (ErrorCode::Unprepared, vec![0x00, 0x00, 0x25, 0x00]),
        ];

        for (error, result) in r {
            assert_eq!(error_code_to_bytes(&error).unwrap().0, result);
        }
    }

    #[test]
    fn test_serialization_error_server() {
        let error = ErrorBody {
            error_code: ErrorCode::Server,
            error_message: "test_error_body".to_string(),
        };

        let n_bytes_err_msg = ("test_error_body".to_string().len() as u16).to_be_bytes();

        let serialization_result = [
            &[0x00, 0x00],
            &[0x00, 0x00], //Error code int 4 bytes
            &n_bytes_err_msg,
            "test_error_body".as_bytes(),
        ];
        assert_eq!(error.serialize().unwrap(), serialization_result.concat())
    }

    #[test]
    fn test_serialization_error_protocol() {
        let error = ErrorBody {
            error_code: ErrorCode::Protocol,
            error_message: "test_error_body".to_string(),
        };

        let n_bytes_err_msg = ("test_error_body".to_string().len() as u16).to_be_bytes();

        let serialization_result = [
            &[0x00, 0x00],
            &[0x00, 0x0A], //Error code int 4 bytes
            &n_bytes_err_msg,
            "test_error_body".as_bytes(),
        ];
        assert_eq!(error.serialize().unwrap(), serialization_result.concat())
    }

    #[test]
    fn test_serialization_error_auth_err() {
        let error = ErrorBody {
            error_code: ErrorCode::Authentication,
            error_message: "test_error_body".to_string(),
        };

        let n_bytes_err_msg = ("test_error_body".to_string().len() as u16).to_be_bytes();

        let serialization_result = [
            &[0x00, 0x00],
            &[0x01, 0x00], //Error code int 4 bytes
            &n_bytes_err_msg,
            "test_error_body".as_bytes(),
        ];
        assert_eq!(error.serialize().unwrap(), serialization_result.concat())
    }

    #[test]
    fn test_serialization_error_unavailable_exception() {
        let error = ErrorBody {
            error_code: ErrorCode::Unavailable {
                consistency_lvl: ConsistencyLvl::Any,
                required: 4,
                alive: 3,
            },
            error_message: "test_error_body".to_string(),
        };

        let n_bytes_err_msg = ("test_error_body".to_string().len() as u16).to_be_bytes();

        let serialization_result = [
            &[0x00, 0x00],
            &[0x10, 0x00], //Error code int 4 bytes
            &n_bytes_err_msg,
            "test_error_body".as_bytes(),
            &[0x00, 0x00], // [consistency] Any = [short] 0x00
            &[0x00, 0x00, 0x00, 0x04],
            &[0x00, 0x00, 0x00, 0x03],
        ];
        assert_eq!(error.serialize().unwrap(), serialization_result.concat())
    }

    #[test]
    fn test_serialization_error_overload() {
        let error = ErrorBody {
            error_code: ErrorCode::Overloaded,
            error_message: "test_error_body".to_string(),
        };

        let n_bytes_err_msg = ("test_error_body".to_string().len() as u16).to_be_bytes();

        let serialization_result = [
            &[0x00, 0x00],
            &[0x10, 0x01], //Error code int 4 bytes
            &n_bytes_err_msg,
            "test_error_body".as_bytes(),
        ];
        assert_eq!(error.serialize().unwrap(), serialization_result.concat())
    }
    #[test]
    fn test_serialization_error_isbootstraping() {
        let error = ErrorBody {
            error_code: ErrorCode::IsBootstrapping,
            error_message: "test_error_body".to_string(),
        };

        let n_bytes_err_msg = ("test_error_body".to_string().len() as u16).to_be_bytes();

        let serialization_result = [
            &[0x00, 0x00],
            &[0x10, 0x02], //Error code int 4 bytes
            &n_bytes_err_msg,
            "test_error_body".as_bytes(),
        ];
        assert_eq!(error.serialize().unwrap(), serialization_result.concat())
    }

    #[test]
    fn test_serialization_error_truncate() {
        let error = ErrorBody {
            error_code: ErrorCode::Truncate,
            error_message: "test_error_body".to_string(),
        };

        let n_bytes_err_msg = ("test_error_body".to_string().len() as u16).to_be_bytes();

        let serialization_result = [
            &[0x00, 0x00],
            &[0x10, 0x03], //Error code int 4 bytes
            &n_bytes_err_msg,
            "test_error_body".as_bytes(),
        ];
        assert_eq!(error.serialize().unwrap(), serialization_result.concat())
    }

    #[test]
    fn test_serialization_error_write_timeout() {
        let error = ErrorBody {
            error_code: ErrorCode::WriteTimeout {
                consistency_lvl: ConsistencyLvl::All,
                received: 3,
                blockfor: 3,
                wr_type: WriteType::Batch,
                contentions: None,
            },
            error_message: "test_error_body".to_string(),
        };

        let n_bytes_err_msg = ("test_error_body".to_string().len() as u16).to_be_bytes();
        let n_bytes_write_type = ("BATCH".to_string().len() as u16).to_be_bytes();

        let serialization_result = [
            &[0x00, 0x00],
            &[0x11, 0x00], //Error code int 4 bytes
            &n_bytes_err_msg,
            "test_error_body".as_bytes(),
            &[0x00, 0x05],
            &[0x00, 0x00, 0x00, 0x03],
            &[0x00, 0x00, 0x00, 0x03],
            &n_bytes_write_type,
            b"BATCH",
        ];
        assert_eq!(error.serialize().unwrap(), serialization_result.concat())
    }

    #[test]
    fn test_serialization_error_write_timeout_cas() {
        let error = ErrorBody {
            error_code: ErrorCode::WriteTimeout {
                consistency_lvl: ConsistencyLvl::All,
                received: 3,
                blockfor: 3,
                wr_type: WriteType::Cas,
                contentions: Some(5),
            },
            error_message: "test_error_body".to_string(),
        };

        let n_bytes_err_msg = ("test_error_body".to_string().len() as u16).to_be_bytes();
        let n_bytes_write_type = ("CAS".to_string().len() as u16).to_be_bytes();

        let serialization_result = [
            &[0x00, 0x00],
            &[0x11, 0x00], //Error code int 4 bytes
            &n_bytes_err_msg,
            "test_error_body".as_bytes(),
            &[0x00, 0x05],
            &[0x00, 0x00, 0x00, 0x03],
            &[0x00, 0x00, 0x00, 0x03],
            &n_bytes_write_type,
            b"CAS",
            &[0x00, 0x05],
        ];
        assert_eq!(error.serialize().unwrap(), serialization_result.concat())
    }

    #[test]
    fn test_serialization_error_read_timeout() {
        let error = ErrorBody {
            error_code: ErrorCode::ReadTimeout {
                consistency_lvl: ConsistencyLvl::LocalOne,
                received: 10,
                blockfor: 10,
                data_present: true,
            },
            error_message: "test_error_body".to_string(),
        };

        let n_bytes_err_msg = ("test_error_body".to_string().len() as u16).to_be_bytes();

        let serialization_result = [
            &[0x00, 0x00],
            &[0x12, 0x00], //Error code int 4 bytes
            &n_bytes_err_msg,
            "test_error_body".as_bytes(),
            &[0x00, 0x0A],
            &[0x00, 0x00, 0x00, 0x0A],
            &[0x00, 0x00, 0x00, 0x0A],
            &[0x01],
        ];
        assert_eq!(error.serialize().unwrap(), serialization_result.concat())
    }

    /*          Revisar tema de capacidad del hashmap para sacar los n valores
                De momento apunta a n+1 capacidad, n valores

                Test de hashmap no determinista, puede hashear de distintas formas y no tiene un orden en especifico
    #[test]
    fn test_serialization_error_read_failure(){
        let mut map = HashMap::new();
        map.insert([0x03,0x02].to_vec(), 10);
        map.insert([0x04,0xA1, 0x01].to_vec(), 12);
        let error = ErrorBody{
            error_code: ErrorCode::ReadFailure {
                consistency_lvl: ConsistencyLvl::EachQuorum,
                received: 1,
                blockfor: 11,
                reasonmap: map,
                data_present: false },
            error_message: "test_error_body".to_string()
        };
        let n_bytes_err_msg  = ("test_error_body".to_string().len() as u16).to_be_bytes();

        let serialization_result = vec![
            &[0x00, 0x00], &[0x13, 0x00], //Error code int 4 bytes
            &n_bytes_err_msg,
            "test_error_body".as_bytes(),
            &[0x00, 0x07], //Consistency
            &[0x00,0x00,0x00,0x01],
            &[0x00,0x00,0x00,0x0B],
            &[0x00,0x00,0x00,0x03], //n values map
            &[0x03, //n bytes inetaddr
            0x04, 0xA1, 0x01],
            &[0x00, 0x0C],
            &[0x02, //n bytes inetaddr
            0x03, 0x02],
            &[0x00, 0x0A],
            &[0x00],
        ];
        assert_eq!(error.serialize().unwrap(),serialization_result.concat())
    }*/

    #[test]
    fn test_deserialization_error_server() {
        let mut buffer = vec![
            0x00, 0x00, 0x00, 0x00, // Server
            0x00, 0x04, b't', b'e', b's', b't',
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(error.error_code, ErrorCode::Server);
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_protocol() {
        let mut buffer = vec![
            0x00, 0x00, 0x00, 0x0A, // Protocol
            0x00, 0x04, b't', b'e', b's', b't',
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(error.error_code, ErrorCode::Protocol);
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_authentication() {
        let mut buffer = vec![
            0x00, 0x00, 0x01, 0x00, // Authentication
            0x00, 0x04, b't', b'e', b's', b't',
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(error.error_code, ErrorCode::Authentication);
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_unavailable() {
        let mut buffer = vec![
            0x00, 0x00, 0x10, 0x00, // Unavailable
            0x00, 0x04, b't', b'e', b's', b't', 0x00, 0x01, // Consistency: One
            0x00, 0x00, 0x00, 0x02, // Required: Two
            0x00, 0x00, 0x00, 0x03, // Alive: Three
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(
                    error.error_code,
                    ErrorCode::Unavailable {
                        consistency_lvl: ConsistencyLvl::One,
                        required: 2,
                        alive: 3,
                    }
                );
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_overloaded() {
        let mut buffer = vec![
            0x00, 0x00, 0x10, 0x01, // Overloaded
            0x00, 0x04, b't', b'e', b's', b't',
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(error.error_code, ErrorCode::Overloaded);
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_is_bootstrapping() {
        let mut buffer = vec![
            0x00, 0x00, 0x10, 0x02, // IsBootstrapping
            0x00, 0x04, b't', b'e', b's', b't',
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(error.error_code, ErrorCode::IsBootstrapping);
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_truncate() {
        let mut buffer = vec![
            0x00, 0x00, 0x10, 0x03, // Truncate
            0x00, 0x04, b't', b'e', b's', b't',
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(error.error_code, ErrorCode::Truncate);
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_write_timeout() {
        let mut buffer = vec![
            0x00, 0x00, 0x11, 0x00, // WriteTimeout
            0x00, 0x04, b't', b'e', b's', b't', 0x00, 0x01, // Consistency: One
            0x00, 0x00, 0x00, 0x02, // Received: Two
            0x00, 0x00, 0x00, 0x03, // Blockfor: Three
            0x00, 0x06, b'S', b'I', b'M', b'P', b'L', b'E', // errors::WriteType: SIMPLE
            0x00, 0x04, // Contentions: 4
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(
                    error.error_code,
                    ErrorCode::WriteTimeout {
                        consistency_lvl: ConsistencyLvl::One,
                        received: 2,
                        blockfor: 3,
                        wr_type: WriteType::Simple,
                        contentions: Some(4),
                    }
                );
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_read_timeout() {
        let mut buffer = vec![
            0x00, 0x00, 0x12, 0x00, // ReadTimeout
            0x00, 0x04, b't', b'e', b's', b't', 0x00, 0x01, // Consistency: One
            0x00, 0x00, 0x00, 0x02, // Received: Two
            0x00, 0x00, 0x00, 0x03, // Blockfor: Three
            0x01, // DataPresent: true
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(
                    error.error_code,
                    ErrorCode::ReadTimeout {
                        consistency_lvl: ConsistencyLvl::One,
                        received: 2,
                        blockfor: 3,
                        data_present: true,
                    }
                );
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_read_failure() {
        let mut buffer = vec![
            0x00, 0x00, 0x13, 0x00, // ReadFailure
            0x00, 0x04, b't', b'e', b's', b't', 0x00, 0x01, // Consistency: One
            0x00, 0x00, 0x00, 0x02, // Received: Two
            0x00, 0x00, 0x00, 0x03, // Blockfor: Three
            0x00, 0x00, 0x00, 0x01, // ReasonMap: 1
            0x04, 0x00, 0x00, 0x00, 0x01, // Inetaddr
            0x00, 0x02, // Short: 2
            0x01, // DataPresent: true
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                let mut reasonmap = HashMap::new();
                reasonmap.insert(vec![0x00, 0x00, 0x00, 0x01], 2);
                assert_eq!(
                    error.error_code,
                    ErrorCode::ReadFailure {
                        consistency_lvl: ConsistencyLvl::One,
                        received: 2,
                        blockfor: 3,
                        reasonmap,
                        data_present: true,
                    }
                );
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_function_failure() {
        let mut buffer = vec![
            0x00, 0x00, 0x14, 0x00, // FunctionFailure
            0x00, 0x04, b't', b'e', b's', b't', 0x00, 0x03, b'k', b's', b'1', // Keyspace: ks1
            0x00, 0x04, b'f', b'u', b'n', b'c', // Function: func
            0x00, 0x01, 0x00, 0x01, b'1', // ArgTypes: '1'
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(
                    error.error_code,
                    ErrorCode::FunctionFailure {
                        keyspace: "ks1".to_string(),
                        function: "func".to_string(),
                        arg_types: vec!["1".to_string()],
                    }
                );
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_write_failure() {
        let mut buffer = vec![
            0x00, 0x00, 0x15, 0x00, // WriteFailure
            0x00, 0x04, b't', b'e', b's', b't', 0x00, 0x01, // Consistency: One
            0x00, 0x00, 0x00, 0x02, // Received: Two
            0x00, 0x00, 0x00, 0x03, // Blockfor: Three
            0x00, 0x00, 0x00, 0x01, // ReasonMap: 1
            0x04, 0x00, 0x00, 0x00, 0x01, // Inetaddr
            0x00, 0x02, // Short: 2
            0x00, 0x06, b'S', b'I', b'M', b'P', b'L', b'E', // errors::WriteType: SIMPLE
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                let mut reasonmap = HashMap::new();
                reasonmap.insert(vec![0x00, 0x00, 0x00, 0x01], 2);
                assert_eq!(
                    error.error_code,
                    ErrorCode::WriteFailure {
                        consistency_lvl: ConsistencyLvl::One,
                        received: 2,
                        blockfor: 3,
                        reasonmap,
                        wr_type: WriteType::Simple,
                    }
                );
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_cdc_write_failure() {
        let mut buffer = vec![
            0x00, 0x00, 0x16, 0x00, // CdcWriteFailure
            0x00, 0x04, b't', b'e', b's', b't',
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(error.error_code, ErrorCode::CdcWriteFailure);
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_cdc_write_unknown() {
        let mut buffer = vec![
            0x00, 0x00, 0x17, 0x00, // CdcWriteUnknown
            0x00, 0x04, b't', b'e', b's', b't', 0x00, 0x01, // Consistency: One
            0x00, 0x00, 0x00, 0x02, // Received: Two
            0x00, 0x00, 0x00, 0x03, // Blockfor: Three
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(
                    error.error_code,
                    ErrorCode::CdcWriteUnknown {
                        consistency_lvl: ConsistencyLvl::One,
                        received: 2,
                        blockfor: 3,
                    }
                );
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_syntax() {
        let mut buffer = vec![
            0x00, 0x00, 0x20, 0x00, // Syntax
            0x00, 0x04, b't', b'e', b's', b't',
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(error.error_code, ErrorCode::Syntax);
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_unauthorized() {
        let mut buffer = vec![
            0x00, 0x00, 0x21, 0x00, // Unauthorized
            0x00, 0x04, b't', b'e', b's', b't',
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(error.error_code, ErrorCode::Unauthorized);
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_invalid() {
        let mut buffer = vec![
            0x00, 0x00, 0x22, 0x00, // Invalid
            0x00, 0x04, b't', b'e', b's', b't',
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(error.error_code, ErrorCode::Invalid);
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_config() {
        let mut buffer = vec![
            0x00, 0x00, 0x23, 0x00, // Config
            0x00, 0x04, b't', b'e', b's', b't',
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(error.error_code, ErrorCode::Config);
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_already_exists() {
        let mut buffer = vec![
            0x00, 0x00, 0x24, 0x00, // AlreadyExists
            0x00, 0x04, b't', b'e', b's', b't', 0x00, 0x03, b'k', b's', b'1', // Keyspace: ks1
            0x00, 0x04, b't', b'b', b'l', b'1', // Table: tbl1
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(
                    error.error_code,
                    ErrorCode::AlreadyExists {
                        keyspace: "ks1".to_string(),
                        table: "tbl1".to_string(),
                    }
                );
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_unprepared() {
        let mut buffer = vec![
            0x00, 0x00, 0x25, 0x00, // Unprepared
            0x00, 0x04, b't', b'e', b's', b't',
        ];
        let body = ErrorBody::deserialize(&mut buffer).unwrap();
        match body {
            Body::Error(error) => {
                assert_eq!(error.error_code, ErrorCode::Unprepared);
                assert_eq!(error.error_message, "test");
            }
            _ => panic!("Invalid error frame"),
        }
    }

    #[test]
    fn test_deserialization_error_invalid_error_code() {
        let mut buffer = vec![
            0x00, 0x00, 0x00, 0x01, // Invalid error code
            0x00, 0x04, b't', b'e', b's', b't',
        ];
        let result = ErrorBody::deserialize(&mut buffer);
        assert!(result.is_err());
    }

    #[test]
    fn test_deserialization_error_not_enough_bytes() {
        let mut buffer = vec![0x00; 5];
        let result = ErrorBody::deserialize(&mut buffer);
        assert!(result.is_err());
    }

    #[test]
    fn test_deserialization_error_too_many_bytes() {
        let mut buffer = vec![0x00; 7];
        let result = ErrorBody::deserialize(&mut buffer);
        assert!(result.is_err());
    }
}
