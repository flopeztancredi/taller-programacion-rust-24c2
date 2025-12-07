use std::{collections::HashMap, vec};

use chrono::{Duration, NaiveDate, NaiveTime, Timelike};

use crate::errors::{ErrorBody, ErrorCode, WriteType};

use super::types::{
    Bytes, CQLType, CQLValue, ConsistencyLvl, Inet, InetAddr, Short, ShortBytes, StringMultiMap,
    Values,
};

pub fn string(string: &String, convert: fn(usize) -> Vec<u8>) -> Vec<u8> {
    let mut s = vec![];
    let mut bytes_string = string.as_bytes().to_vec();
    s.append(&mut convert(bytes_string.len()));
    s.append(&mut bytes_string);
    s
}

pub fn string_list(list: &Vec<String>) -> Vec<u8> {
    let mut result = vec![];
    result.append(&mut short(list.len()));
    for s in list {
        result.append(&mut string(s, short));
    }
    result
}
pub fn byte(size: usize) -> Vec<u8> {
    (size as u8).to_be_bytes().to_vec()
}

pub fn short(size: usize) -> Vec<u8> {
    (size as u16).to_be_bytes().to_vec()
}

pub fn int(size: usize) -> Vec<u8> {
    (size as u32).to_be_bytes().to_vec()
}

pub fn _long(size: usize) -> Vec<u8> {
    (size as u64).to_be_bytes().to_vec()
}

pub fn reason_map(map: &HashMap<InetAddr, Short>) -> Result<Vec<u8>, ErrorBody> {
    let mut s = vec![];
    s.append(&mut int(map.len()));
    for (ip_addr, failure_code) in map {
        s.append(&mut inetaddr(ip_addr));
        s.append(&mut short(*failure_code as usize));
    }
    Ok(s)
}

pub fn inetaddr(address: &InetAddr) -> Vec<u8> {
    let mut s = vec![];
    s.append(&mut byte(address.len()));
    s.extend(address);
    s
}

pub fn inet(inet: &Inet) -> Vec<u8> {
    let mut s = vec![];
    s.append(&mut inetaddr(inet.get_ip()));
    s.append(&mut int(*inet.get_port() as usize));
    s
}
pub fn value(value: &Values) -> Vec<u8> {
    let mut s = vec![];
    match value {
        Values::Value(vec) => {
            s.append(&mut int(vec.len()));
            s.extend(vec);
        }
        Values::Null => {
            s.append(&mut int(usize::MAX));
        }
        Values::NotSet => {
            s.append(&mut int(usize::MAX - 1));
        }
    }
    s
}

pub fn string_multimap(map: &StringMultiMap) -> Result<Vec<u8>, ErrorBody> {
    let mut s = vec![];
    s.append(&mut short(map.len()));
    for (key, value) in map {
        s.append(&mut string(key, short));
        s.append(&mut string_list(value));
    }
    Ok(s)
}
pub fn option_cql_type(cql_type: &CQLType) -> Result<Vec<u8>, ErrorBody> {
    match cql_type {
        CQLType::Custom(value) => {
            let mut s = vec![];
            s.append(&mut short(0x0000));
            s.append(&mut string(value, short));
            Ok(s)
        }
        CQLType::Ascii => Ok(short(0x0001)),
        CQLType::Bigint => Ok(short(0x0002)),
        CQLType::Blob => Ok(short(0x0003)),
        CQLType::Boolean => Ok(short(0x0004)),
        CQLType::Counter => Ok(short(0x0005)),
        CQLType::Decimal => Ok(short(0x006)),
        CQLType::Double => Ok(short(0x0007)),
        CQLType::Float => Ok(short(0x0008)),
        CQLType::Int => Ok(short(0x0009)),
        CQLType::Text => Ok(short(0x0000A)),
        CQLType::Timestamp => Ok(short(0x000B)),
        CQLType::Uuid => Ok(short(0x000C)),
        CQLType::Varchar => Ok(short(0x000D)),
        CQLType::Varint => Ok(short(0x000E)),
        CQLType::Timeuuid => Ok(short(0x000F)),
        CQLType::Inet => Ok(short(0x0010)),
        CQLType::Date => Ok(short(0x0011)),
        CQLType::Time => Ok(short(0x0012)),
        CQLType::Smallint => Ok(short(0x0013)),
        CQLType::Tinyint => Ok(short(0x0014)),
        CQLType::Duration => Ok(short(0x00015)),
        //CQLtype::List
        //CQLtype::Map
        //CQLtype::Set
        //CQLtype::Udt
        //CQLtype::Tuple
        _ => Err(ErrorBody::new(
            ErrorCode::Protocol,
            "Serialize CQLType , not yet implemented",
        )),
    }
}

pub fn cql_value(value: &CQLValue) -> Result<Vec<u8>, ErrorBody> {
    let mut s = vec![];
    match value {
        /*
        CQLValue::Custom(value) =>{
            s.append(&mut short(0x0000));
            s.append(&mut string(value, short)?);
            Ok(s)
        }*/
        CQLValue::Ascii(sequence) => {
            for c in sequence.chars() {
                if !c.is_ascii() {
                    return Err(ErrorBody::new(
                        ErrorCode::Protocol,
                        "Serialize CQLValue Ascii , char no ascii",
                    ));
                }
            }
            s.append(&mut bytes(&Some(sequence.as_bytes().to_vec())));
            Ok(s)
        }
        CQLValue::Bigint(bigint) => Ok(bytes(&Some(bigint.to_be_bytes().to_vec()))),
        CQLValue::Blob(sequence) => {
            s.append(&mut int(sequence.len()));
            s.extend(sequence);
            Ok(s)
        }
        CQLValue::Boolean(boolean) => {
            let byte = if *boolean { 0x01 } else { 0x00 };
            s.append(&mut bytes(&Some(vec![byte])));
            Ok(s)
        }
        CQLValue::Counter(counter) => Ok(bytes(&Some(counter.to_be_bytes().to_vec()))),
        //CQLValue::Decimal()
        CQLValue::Double(double) => Ok(bytes(&Some(double.to_be_bytes().to_vec()))),
        CQLValue::Float(float) => Ok(bytes(&Some(float.to_be_bytes().to_vec()))),
        CQLValue::Int(int) => Ok(bytes(&Some(int.to_be_bytes().to_vec()))),
        CQLValue::Text(text) => Ok(bytes(&Some(text.as_bytes().to_vec()))),
        CQLValue::Timestamp(timestamp) => Ok(bytes(&Some(
            timestamp.timestamp_millis().to_be_bytes().to_vec(),
        ))),
        //CQLtype::Uuid
        CQLValue::Varchar(varchar) => Ok(bytes(&Some(varchar.as_bytes().to_vec()))),
        //CQLtype::Varint
        //CQLtype::Timeuuid
        //CQLtype::Inet
        CQLValue::Date(date) => Ok(bytes(&Some(date_to_uint(date)?.to_be_bytes().to_vec()))),
        CQLValue::Time(time) => Ok(bytes(&Some(time_to_u64(time).to_be_bytes().to_vec()))),
        CQLValue::Smallint(smallint) => Ok(bytes(&Some(smallint.to_be_bytes().to_vec()))),
        CQLValue::Tinyint(tinyint) => Ok(bytes(&Some(tinyint.to_be_bytes().to_vec()))),
        CQLValue::Duration(duration) => Ok(bytes(&Some(duration.to_be_bytes().to_vec()))),
        //CQLValue::List()
        //CQLValue::Map(())
        //CQLValue::Set()
        //CQLValue::Udt(())
        //CQLValue::Tuple()
        CQLValue::Null => Ok(bytes(&None)),
        _ => Err(ErrorBody::new(
            ErrorCode::Protocol,
            "Serialize CQLValue , not yet implemented",
        )),
    }
}
pub const NANOSECONDS: u64 = 1_000_000_000;

pub fn time_to_u64(time: &NaiveTime) -> u64 {
    (time.num_seconds_from_midnight() as u64) * NANOSECONDS + (time.nanosecond() as u64)
}

pub fn u64_to_time(u64: u64) -> Option<NaiveTime> {
    NaiveTime::from_num_seconds_from_midnight_opt(
        (u64 / NANOSECONDS) as u32,
        (u64 % NANOSECONDS) as u32,
    )
}
pub const UNIX_EPOCH_CQL: u32 = 2u32.pow(31);
pub const UNIX_EPOCH_DATE: Option<NaiveDate> = NaiveDate::from_ymd_opt(1970, 1, 1);

pub fn date_to_uint(date: &NaiveDate) -> Result<u32, ErrorBody> {
    let Some(unix_epoch_date) = &UNIX_EPOCH_DATE else {
        return Err(ErrorBody::new(
            ErrorCode::Protocol,
            "Date to uint, unix epoch date invalid",
        ));
    };
    let days_difference = date.signed_duration_since(*unix_epoch_date).num_days();
    let days = (days_difference + (UNIX_EPOCH_CQL as i64)) as u32;

    Ok(days)
}

pub fn uint_to_date(uint: u32) -> Option<NaiveDate> {
    let date = UNIX_EPOCH_DATE?;
    Some(date + Duration::days((uint - UNIX_EPOCH_CQL) as i64))
}

pub fn short_bytes(element: &ShortBytes) -> Result<Vec<u8>, ErrorBody> {
    let mut s = vec![];
    let Some(e) = element else {
        return Err(ErrorBody::new(
            ErrorCode::Protocol,
            "Serialize [short bytes], 'n' bytes < 1 ",
        ));
    };
    s.append(&mut short(e.len()));
    s.extend(e);
    Ok(s)
}

pub fn bytes(element: &Bytes) -> Vec<u8> {
    let mut s = vec![];
    let Some(e) = element else {
        s.append(&mut int(usize::MAX));
        return s;
    };
    s.append(&mut int(e.len()));
    s.extend(e);
    s
}
pub fn consistency(consistency: &ConsistencyLvl) -> Result<Vec<u8>, ErrorBody> {
    match consistency {
        ConsistencyLvl::Any => Ok(short(0x0000)),
        ConsistencyLvl::One => Ok(short(0x0001)),
        ConsistencyLvl::Two => Ok(short(0x0002)),
        ConsistencyLvl::Three => Ok(short(0x0003)),
        ConsistencyLvl::Quorum => Ok(short(0x0004)),
        ConsistencyLvl::All => Ok(short(0x0005)),
        ConsistencyLvl::LocalQuorum => Ok(short(0x0006)),
        ConsistencyLvl::EachQuorum => Ok(short(0x0007)),
        ConsistencyLvl::Serial => Ok(short(0x0008)),
        ConsistencyLvl::LocalSerial => Ok(short(0x0009)),
        ConsistencyLvl::LocalOne => Ok(short(0x000A)),
    }
}

pub fn write_type(write_type: &WriteType) -> Vec<u8> {
    match write_type {
        WriteType::Simple => string(&"SIMPLE".to_string(), short),
        WriteType::Batch => string(&"BATCH".to_string(), short),
        WriteType::UnloggedBatch => string(&"UNLOGGED_BATCH".to_string(), short),
        WriteType::Counter => string(&"COUNTER".to_string(), short),
        WriteType::BatchLog => string(&"BATCH_LOG".to_string(), short),
        WriteType::Cas => string(&"CAS".to_string(), short),
        WriteType::View => string(&"VIEW".to_string(), short),
        WriteType::Cdc => string(&"CDC".to_string(), short),
    }
}
#[cfg(test)]
mod tests {

    use chrono::{TimeZone, Utc};

    use super::*;

    #[test]
    fn test_serialization_string() {
        let s = String::from("Hola");
        let mut v: Vec<u8> = vec![0x00, 0x04];
        v.append(&mut s.as_bytes().to_vec());
        assert_eq!(v, string(&s, short))
    }

    #[test]
    fn test_serialization_cql_type_ascii() {
        let ascii = CQLValue::Ascii("hola".to_string());
        let result = vec![
            0x00, 0x00, 0x00, 0x04, //n bytes
            b'h', b'o', b'l', b'a',
        ];
        assert_eq!(result, cql_value(&ascii).unwrap())
    }
    #[test]
    fn test_serialization_cql_type_date_1() {
        let date = CQLValue::Date(NaiveDate::from_ymd_opt(1970, 1, 1).unwrap());
        let result = vec![
            0x00, 0x00, 0x00, 0x04, //n bytes
            0x80, 0x00, 0x00, 0x00,
        ]; // 2^31

        assert_eq!(result, cql_value(&date).unwrap())
    }
    #[test]
    fn test_serialization_cql_type_timestamp() {
        let timestamp = CQLValue::Timestamp(Utc.timestamp_millis_opt(0).unwrap());
        let result = vec![
            0x00, 0x00, 0x00, 0x08, //n bytes
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ]; // desplazamiento 0 desde 1970

        assert_eq!(result, cql_value(&timestamp).unwrap())
    }

    #[test]
    fn test_inet() {
        let inet_type = Inet::new()
            .set_ip(vec![0x04, 0x00, 0x00, 0x01])
            .set_port(10);

        let result = vec![
            0x04, //n bytes
            0x04, 0x00, 0x00, 0x01, //ip
            0x00, 0x00, 0x00, 0x0A, // port [int]
        ];
        assert_eq!(result, inet(&inet_type));
    }

    #[test]
    fn test_date_from_uint() {
        let date = NaiveDate::from_ymd_opt(1970, 1, 1).unwrap();
        let uint = 2u32.pow(31);
        assert_eq!(date, uint_to_date(uint).unwrap());
    }

    #[test]
    fn test_date_to_uint() {
        let date = NaiveDate::from_ymd_opt(1970, 1, 1).unwrap();
        let uint = 2u32.pow(31);
        assert_eq!(uint, date_to_uint(&date).unwrap());
    }

    #[test]
    fn test_option_cql_type() {
        let vec = vec![
            (CQLType::Ascii, vec![0x00, 0x01]),
            (CQLType::Bigint, vec![0x00, 0x02]),
            (CQLType::Blob, vec![0x00, 0x03]),
            (CQLType::Boolean, vec![0x00, 0x04]),
            (CQLType::Counter, vec![0x00, 0x05]),
            (CQLType::Decimal, vec![0x00, 0x06]),
            (CQLType::Double, vec![0x00, 0x07]),
            (CQLType::Float, vec![0x00, 0x08]),
            (CQLType::Int, vec![0x00, 0x09]),
            (CQLType::Text, vec![0x00, 0x0A]),
            (CQLType::Timestamp, vec![0x00, 0x0B]),
            (CQLType::Uuid, vec![0x00, 0x0C]),
            (CQLType::Varchar, vec![0x00, 0x0D]),
            (CQLType::Varint, vec![0x00, 0x0E]),
            (CQLType::Timeuuid, vec![0x00, 0x0F]),
            (CQLType::Inet, vec![0x00, 0x10]),
            (CQLType::Date, vec![0x00, 0x11]),
            (CQLType::Time, vec![0x00, 0x12]),
            (CQLType::Smallint, vec![0x00, 0x13]),
            (CQLType::Tinyint, vec![0x00, 0x14]),
            (CQLType::Duration, vec![0x00, 0x15]),
        ];
        for (cql_type, result) in vec {
            assert_eq!(result, option_cql_type(&cql_type).unwrap());
        }
    }
}
