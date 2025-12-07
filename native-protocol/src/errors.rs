use crate::frame::utils::types;
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum WriteType {
    Simple,
    Batch,
    UnloggedBatch,
    Counter,
    BatchLog,
    Cas,
    View,
    Cdc,
}

#[derive(Debug, PartialEq)]
pub enum ErrorCode {
    Server,
    Protocol,
    Authentication,
    Unavailable {
        consistency_lvl: types::ConsistencyLvl,
        required: types::Int,
        alive: types::Int,
    },
    Overloaded,
    IsBootstrapping,
    Truncate,
    WriteTimeout {
        consistency_lvl: types::ConsistencyLvl,
        received: types::Int,
        blockfor: types::Int,
        wr_type: WriteType,
        contentions: Option<types::Short>,
    },
    ReadTimeout {
        consistency_lvl: types::ConsistencyLvl,
        received: types::Int,
        blockfor: types::Int,
        data_present: bool,
    },
    ReadFailure {
        consistency_lvl: types::ConsistencyLvl,
        received: types::Int,
        blockfor: types::Int,
        reasonmap: HashMap<types::InetAddr, types::Short>,
        data_present: bool,
    },
    FunctionFailure {
        keyspace: String,
        function: String,
        arg_types: types::StringList,
    },
    WriteFailure {
        consistency_lvl: types::ConsistencyLvl,
        received: types::Int,
        blockfor: types::Int,
        reasonmap: HashMap<types::InetAddr, types::Short>,
        wr_type: WriteType,
    },
    CdcWriteFailure,
    CdcWriteUnknown {
        consistency_lvl: types::ConsistencyLvl,
        received: types::Int,
        blockfor: types::Int,
    },
    Syntax,
    Unauthorized,
    Invalid,
    Config,
    AlreadyExists {
        keyspace: String,
        table: String,
    },
    Unprepared,
}

#[derive(Debug, PartialEq)]
pub struct ErrorBody {
    pub error_code: ErrorCode,
    pub error_message: String,
}
