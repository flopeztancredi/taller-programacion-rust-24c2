use crate::errors::{ErrorBody, ErrorCode};
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use std::collections::HashMap;
use std::fmt::Display;

pub type Byte = u8;
pub type Short = u16;
pub type Int = i32;
pub type Long = i64;
pub type Uuid = u128;

pub type _LongString = String;
pub type StringList = Vec<String>;
pub type _StringMap = HashMap<String, String>;
pub type StringMultiMap = HashMap<String, StringList>;

pub type Bytes = Option<Vec<Byte>>;
pub type ShortBytes = Bytes;
pub type SomeBytes = Vec<Byte>;
//pub type Value = Option<Vec<Byte>>;
pub type ValueList = Vec<Values>;
pub type _BytesMap = HashMap<String, Bytes>;

#[derive(Debug, Default, PartialEq)]
pub struct Inet {
    ip: InetAddr,
    port: u32,
}

impl Inet {
    pub fn new() -> Self {
        Inet {
            ip: vec![],
            port: 0,
        }
    }

    pub fn get_port(&self) -> &u32 {
        &self.port
    }
    pub fn get_ip(&self) -> &InetAddr {
        &self.ip
    }
    pub fn set_port(mut self, port: u32) -> Self {
        self.port = port;
        self
    }

    pub fn set_ip(mut self, ip: InetAddr) -> Self {
        self.ip = ip;
        self
    }
}

pub type InetAddr = Vec<Byte>;

#[derive(Debug, PartialEq)]
pub enum Values {
    Value(Vec<Byte>),
    Null,
    NotSet,
}

#[derive(Debug, PartialEq, Default)]
pub enum ConsistencyLvl {
    Any = 0,
    #[default]
    One,
    Two,
    Three,
    Quorum,
    All,
    LocalQuorum,
    EachQuorum,
    Serial,
    LocalSerial,
    LocalOne,
}

impl Display for ConsistencyLvl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConsistencyLvl::Any => write!(f, "ANY"),
            ConsistencyLvl::One => write!(f, "ONE"),
            ConsistencyLvl::Two => write!(f, "TWO"),
            ConsistencyLvl::Three => write!(f, "THREE"),
            ConsistencyLvl::Quorum => write!(f, "QUORUM"),
            ConsistencyLvl::All => write!(f, "ALL"),
            ConsistencyLvl::LocalQuorum => write!(f, "LOCAL_QUORUM"),
            ConsistencyLvl::EachQuorum => write!(f, "EACH_QUORUM"),
            ConsistencyLvl::Serial => write!(f, "SERIAL"),
            ConsistencyLvl::LocalSerial => write!(f, "LOCAL_SERIAL"),
            ConsistencyLvl::LocalOne => write!(f, "LOCAL_ONE"),
        }
    }
}

impl ConsistencyLvl {
    pub fn from_int(value: i32) -> Result<Self, ErrorBody> {
        match value {
            0 => Ok(ConsistencyLvl::Any),
            1 => Ok(ConsistencyLvl::One),
            2 => Ok(ConsistencyLvl::Two),
            3 => Ok(ConsistencyLvl::Three),
            4 => Ok(ConsistencyLvl::Quorum),
            5 => Ok(ConsistencyLvl::All),
            6 => Ok(ConsistencyLvl::LocalQuorum),
            7 => Ok(ConsistencyLvl::EachQuorum),
            8 => Ok(ConsistencyLvl::Serial),
            9 => Ok(ConsistencyLvl::LocalSerial),
            10 => Ok(ConsistencyLvl::LocalOne),
            _ => Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid consistency level",
            )),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum CQLValue {
    Ascii(String),
    Bigint(i64),
    Blob(Vec<Byte>),
    Boolean(bool),
    Counter(i64),
    Decimal(f64),
    Double(f64),
    Float(f32),
    Int(i32),
    Text(String),
    Timestamp(DateTime<Utc>),
    Uuid(Uuid),
    Varchar(String),
    Varint(i64),
    Timeuuid(Uuid),
    Inet(InetAddr),
    Date(NaiveDate),
    Time(NaiveTime),
    Smallint(i16),
    Tinyint(i8),
    Duration(i64),
    List(Vec<CQLValue>),
    //Map(HashMap<CQLValue, CQLValue>),
    Set(Vec<CQLValue>),
    Udt(HashMap<String, CQLValue>),
    Tuple(Vec<CQLValue>),
    Null,
}

#[derive(Debug, PartialEq)]
pub enum CQLType {
    Custom(String),
    Ascii,
    Bigint,
    Blob,
    Boolean,
    Counter,
    Decimal,
    Double,
    Float,
    Int,
    Text,
    Timestamp,
    Uuid,
    Varchar,
    Varint,
    Timeuuid,
    Inet,
    Date,
    Time,
    Smallint,
    Tinyint,
    Duration,
    List(Box<CQLType>),
    Map(Box<CQLType>, Box<CQLType>),
    Set(Box<CQLType>),
    Udt,
    Tuple,
}

impl Display for CQLValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CQLValue::Ascii(value) => write!(f, "{}", value),
            CQLValue::Bigint(value) => write!(f, "{}", value),
            CQLValue::Blob(value) => write!(f, "{:?}", value),
            CQLValue::Boolean(value) => write!(f, "{}", value),
            CQLValue::Counter(value) => write!(f, "{}", value),
            CQLValue::Decimal(value) => write!(f, "{}", value),
            CQLValue::Double(value) => write!(f, "{}", value),
            CQLValue::Float(value) => write!(f, "{}", value),
            CQLValue::Int(value) => write!(f, "{}", value),
            CQLValue::Text(value) => write!(f, "{}", value),
            CQLValue::Timestamp(value) => write!(f, "{}", value),
            CQLValue::Uuid(value) => write!(f, "{}", value),
            CQLValue::Varchar(value) => write!(f, "{}", value),
            CQLValue::Varint(value) => write!(f, "{}", value),
            CQLValue::Timeuuid(value) => write!(f, "{}", value),
            CQLValue::Inet(value) => write!(f, "{:?}", value),
            CQLValue::Date(value) => write!(f, "{}", value),
            CQLValue::Time(value) => write!(f, "{}", value),
            CQLValue::Smallint(value) => write!(f, "{}", value),
            CQLValue::Tinyint(value) => write!(f, "{}", value),
            CQLValue::Duration(value) => write!(f, "{}", value),
            CQLValue::List(value) => write!(f, "{:?}", value),
            CQLValue::Set(value) => write!(f, "{:?}", value),
            CQLValue::Udt(value) => write!(f, "{:?}", value),
            CQLValue::Tuple(value) => write!(f, "{:?}", value),
            CQLValue::Null => write!(f, "null"),
        }
    }
}

impl CQLValue {
    pub fn from_str(cql_type: &CQLType, value: &str) -> Result<Self, ErrorBody> {
        if value.is_empty() && cql_type != &CQLType::Text && cql_type != &CQLType::Varchar {
            return Ok(CQLValue::Null);
        }

        match cql_type {
            CQLType::Ascii => Ok(CQLValue::Ascii(String::from(value))),
            CQLType::Int => match value.parse::<i32>() {
                Ok(val) => Ok(CQLValue::Int(val)),
                Err(_) => Err(ErrorBody::new(ErrorCode::Server, "Invalid Int value")),
            },
            CQLType::Text => Ok(CQLValue::Text(String::from(value))),
            CQLType::Varchar => Ok(CQLValue::Varchar(String::from(value))),
            CQLType::Boolean => match value.parse::<bool>() {
                Ok(val) => Ok(CQLValue::Boolean(val)),
                Err(_) => Err(ErrorBody::new(ErrorCode::Server, "Invalid Boolean value")),
            },
            CQLType::Counter => match value.parse::<i64>() {
                Ok(val) => Ok(CQLValue::Counter(val)),
                Err(_) => Err(ErrorBody::new(ErrorCode::Server, "Invalid Counter value")),
            },
            CQLType::Double => match value.parse::<f64>() {
                Ok(val) => Ok(CQLValue::Double(val)),
                Err(_) => Err(ErrorBody::new(ErrorCode::Server, "Invalid Double value")),
            },
            CQLType::Float => match value.parse::<f32>() {
                Ok(val) => Ok(CQLValue::Float(val)),
                Err(_) => Err(ErrorBody::new(ErrorCode::Server, "Invalid Float value")),
            },
            CQLType::Timestamp => match value.parse::<DateTime<Utc>>() {
                Ok(val) => Ok(CQLValue::Timestamp(val)),
                Err(_) => Err(ErrorBody::new(ErrorCode::Server, "Invalid Timestamp value")),
            },
            CQLType::Bigint => match value.parse::<i64>() {
                Ok(val) => Ok(CQLValue::Bigint(val)),
                Err(_) => Err(ErrorBody::new(ErrorCode::Server, "Invalid Bigint value")),
            },

            CQLType::Date => match value.parse::<NaiveDate>() {
                Ok(val) => Ok(CQLValue::Date(val)),
                Err(_) => Err(ErrorBody::new(ErrorCode::Server, "Invalid Date value")),
            },

            CQLType::Tinyint => match value.parse::<i8>() {
                Ok(val) => Ok(CQLValue::Tinyint(val)),
                Err(_) => Err(ErrorBody::new(ErrorCode::Server, "Invalid Tinyint value")),
            },
            _ => Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid CQL Type, Not yet implemented",
            )),
        }
    }

    /// Parsea un texto
    pub fn text(value: Option<&CQLValue>) -> Result<String, String> {
        if let Some(CQLValue::Text(text)) = value {
            Ok(text.clone())
        } else if let Some(CQLValue::Varchar(text)) = value {
            Ok(text.clone())
        } else {
            Err("Couldn't parse text".to_string())
        }
    }

    /// Parsea un double
    pub fn double(value: Option<&CQLValue>) -> Result<f64, String> {
        if let Some(CQLValue::Double(double)) = value {
            Ok(*double)
        } else {
            Err("Couldn't parse double".to_string())
        }
    }

    /// Parsea un int
    pub fn int(value: Option<&CQLValue>) -> Result<i32, String> {
        if let Some(CQLValue::Int(int)) = value {
            Ok(*int)
        } else {
            Err("Couldn't parse int".to_string())
        }
    }

    /// Parsea una fecha
    pub fn date(value: Option<&CQLValue>) -> Result<NaiveDate, String> {
        if let Some(CQLValue::Date(date)) = value {
            Ok(*date)
        } else {
            Err("Couldn't parse date".to_string())
        }
    }
}

impl From<&str> for CQLType {
    fn from(value: &str) -> Self {
        match value.to_uppercase().as_str() {
            "ASCII" => CQLType::Ascii,
            "BIGINT" => CQLType::Bigint,
            "BLOB" => CQLType::Blob,
            "BOOLEAN" => CQLType::Boolean,
            "COUNTER" => CQLType::Counter,
            "DECIMAL" => CQLType::Decimal,
            "DOUBLE" => CQLType::Double,
            "FLOAT" => CQLType::Float,
            "INT" => CQLType::Int,
            "TEXT" => CQLType::Text,
            "TIMESTAMP" => CQLType::Timestamp,
            "UUID" => CQLType::Uuid,
            "VARCHAR" => CQLType::Varchar,
            "VARINT" => CQLType::Varint,
            "TIMEUUID" => CQLType::Timeuuid,
            "INET" => CQLType::Inet,
            "DATE" => CQLType::Date,
            "TIME" => CQLType::Time,
            "SMALLINT" => CQLType::Smallint,
            "TINYINT" => CQLType::Tinyint,
            "DURATION" => CQLType::Duration,
            _ => CQLType::Custom(value.to_string()),
        }
    }
}

impl Display for CQLType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CQLType::Ascii => write!(f, "ASCII"),
            CQLType::Bigint => write!(f, "BIGINT"),
            CQLType::Blob => write!(f, "BLOB"),
            CQLType::Boolean => write!(f, "BOOLEAN"),
            CQLType::Counter => write!(f, "COUNTER"),
            CQLType::Decimal => write!(f, "DECIMAL"),
            CQLType::Double => write!(f, "DOUBLE"),
            CQLType::Float => write!(f, "FLOAT"),
            CQLType::Int => write!(f, "INT"),
            CQLType::Text => write!(f, "TEXT"),
            CQLType::Timestamp => write!(f, "TIMESTAMP"),
            CQLType::Uuid => write!(f, "UUID"),
            CQLType::Varchar => write!(f, "VARCHAR"),
            CQLType::Varint => write!(f, "VARINT"),
            CQLType::Timeuuid => write!(f, "TIMEUUID"),
            CQLType::Inet => write!(f, "INET"),
            CQLType::Date => write!(f, "DATE"),
            CQLType::Time => write!(f, "TIME"),
            CQLType::Smallint => write!(f, "SMALLINT"),
            CQLType::Tinyint => write!(f, "TINYINT"),
            CQLType::Duration => write!(f, "DURATION"),
            CQLType::Custom(value) => write!(f, "{}", value),
            CQLType::List(value) => write!(f, "LIST<{}>", value),
            CQLType::Map(key, value) => write!(f, "MAP<{},{}>", key, value),
            CQLType::Set(value) => write!(f, "SET<{}>", value),
            CQLType::Udt => write!(f, "UDT"),
            CQLType::Tuple => write!(f, "TUPLE"),
        }
    }
}

#[cfg(test)]
mod test {
    use chrono::{NaiveDate, NaiveDateTime, TimeZone, Utc};

    use crate::builder::{CQLType, CQLValue};

    #[test]
    fn test_boolean_str_to_cql_value() {
        let cql_type = CQLType::Boolean;
        let value = "true";
        let cql_value = CQLValue::from_str(&cql_type, value).unwrap();
        assert_eq!(cql_value, CQLValue::Boolean(true));
    }

    #[test]
    fn test_timestamp_str_to_cql_value() {
        let cql_type = CQLType::Timestamp;
        let value = "2021-08-01T12:00:00Z";
        let data_time = Utc.from_utc_datetime(
            &NaiveDateTime::parse_from_str("2021-08-01T12:00:00Z", "%Y-%m-%dT%H:%M:%SZ").unwrap(),
        );
        assert_eq!(
            CQLValue::from_str(&cql_type, value).unwrap(),
            CQLValue::Timestamp(data_time)
        );
    }

    #[test]
    fn test_date_str_to_cql_value() {
        let cql_type = CQLType::Date;
        let value = "2021-08-01";
        let date = CQLValue::Date(NaiveDate::from_ymd_opt(2021, 08, 1).unwrap());
        assert_eq!(CQLValue::from_str(&cql_type, value).unwrap(), date);
    }
}
