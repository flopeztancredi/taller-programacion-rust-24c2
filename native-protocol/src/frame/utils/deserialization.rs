use chrono::offset::LocalResult;
use chrono::{DateTime, TimeZone, Utc};

use super::serialization::{u64_to_time, uint_to_date};
use super::types::CQLValue;
use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::utils::types;
use crate::frame::utils::types::{CQLType, ConsistencyLvl, Values};
use std::collections::HashMap;

pub fn extract_elements<T, const RANGE: usize>(
    vec: &mut Vec<u8>,
    convert: fn([u8; RANGE]) -> T,
) -> Result<T, ()> {
    let mut bytes: [u8; RANGE] = [0; RANGE];
    for (i, byte) in bytes.iter_mut().enumerate().take(RANGE) {
        *byte = *vec.get(i).ok_or(())?;
    }
    vec.drain(..RANGE);
    Ok(convert(bytes))
}

pub fn extract_string<T>(
    buf: &mut Vec<u8>,
    convert: fn(&mut Vec<u8>) -> Result<T, ErrorBody>,
) -> Result<String, ErrorBody>
where
    T: Into<i64>,
{
    let string_len = convert(buf)?.into() as usize;
    let string = match String::from_utf8(buf[..string_len].to_vec()) {
        Ok(v) => v,
        Err(_) => {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Deserialization failed. Invalid UTF-8 string",
            ));
        }
    };

    buf.drain(0..string_len);
    Ok(string)
}

pub fn extract_map<T, K: Eq + std::hash::Hash, V>(
    buf: &mut Vec<u8>,
    convert_len: fn(&mut Vec<u8>) -> Result<T, ErrorBody>,
    convert_key: fn(&mut Vec<u8>) -> Result<K, ErrorBody>,
    convert_val: fn(&mut Vec<u8>) -> Result<V, ErrorBody>,
) -> Result<HashMap<K, V>, ErrorBody>
where
    T: Into<i64>,
{
    let map_len = convert_len(buf)?.into() as usize;
    let mut map = HashMap::with_capacity(map_len);
    for _ in 0..map_len {
        let key = convert_key(buf)?;
        let value = convert_val(buf)?;
        map.insert(key, value);
    }

    Ok(map)
}

fn less_bytes_err(num: &str, atype: &str) -> String {
    format!(
        "Deserialization failed. Expected {} bytes for a {} but less were found",
        num, atype
    )
}

pub fn byte(buf: &mut Vec<u8>) -> Result<u8, ErrorBody> {
    extract_elements(buf, u8::from_be_bytes).map_err(|_| ErrorBody {
        error_code: ErrorCode::Protocol,
        error_message: less_bytes_err("one", "byte"),
    })
}

pub fn short(buf: &mut Vec<u8>) -> Result<u16, ErrorBody> {
    extract_elements(buf, u16::from_be_bytes).map_err(|_| ErrorBody {
        error_code: ErrorCode::Protocol,
        error_message: less_bytes_err("two", "short"),
    })
}

pub fn int(buf: &mut Vec<u8>) -> Result<i32, ErrorBody> {
    extract_elements(buf, i32::from_be_bytes).map_err(|_| ErrorBody {
        error_code: ErrorCode::Protocol,
        error_message: less_bytes_err("four", "int"),
    })
}

pub fn long(buf: &mut Vec<u8>) -> Result<i64, ErrorBody> {
    extract_elements(buf, i64::from_be_bytes).map_err(|_| ErrorBody {
        error_code: ErrorCode::Protocol,
        error_message: less_bytes_err("eight", "long"),
    })
}

pub fn uuid(buf: &mut Vec<u8>) -> Result<u128, ErrorBody> {
    extract_elements(buf, u128::from_be_bytes).map_err(|_| ErrorBody {
        error_code: ErrorCode::Protocol,
        error_message: less_bytes_err("sixteen", "uuid"),
    })
}

pub fn _ishort(buf: &mut Vec<u8>) -> Result<i16, ErrorBody> {
    extract_elements(buf, i16::from_be_bytes).map_err(|_| ErrorBody {
        error_code: ErrorCode::Protocol,
        error_message: less_bytes_err("two", "ishort"),
    })
}

pub fn uint(buf: &mut Vec<u8>) -> Result<u32, ErrorBody> {
    extract_elements(buf, u32::from_be_bytes).map_err(|_| ErrorBody {
        error_code: ErrorCode::Protocol,
        error_message: less_bytes_err("four", "uint"),
    })
}

pub fn float(buf: &mut Vec<u8>) -> Result<f32, ErrorBody> {
    extract_elements(buf, f32::from_be_bytes).map_err(|_| ErrorBody {
        error_code: ErrorCode::Protocol,
        error_message: less_bytes_err("four", "float"),
    })
}

pub fn double(buf: &mut Vec<u8>) -> Result<f64, ErrorBody> {
    extract_elements(buf, f64::from_be_bytes).map_err(|_| ErrorBody {
        error_code: ErrorCode::Protocol,
        error_message: less_bytes_err("eight", "double"),
    })
}

pub fn string(buf: &mut Vec<u8>) -> Result<String, ErrorBody> {
    extract_string(buf, short)
}

pub fn long_string(buf: &mut Vec<u8>) -> Result<String, ErrorBody> {
    extract_string(buf, int)
}

pub fn string_list(buf: &mut Vec<u8>) -> Result<Vec<String>, ErrorBody> {
    let list_len = short(buf)?;
    let mut list = Vec::with_capacity(list_len as usize);
    for _ in 0..list_len {
        list.push(string(buf)?);
    }

    Ok(list)
}

pub fn string_map(buf: &mut Vec<u8>) -> Result<HashMap<String, String>, ErrorBody> {
    extract_map(buf, short, string, string)
}

pub fn string_multimap(buf: &mut Vec<u8>) -> Result<HashMap<String, Vec<String>>, ErrorBody> {
    extract_map(buf, short, string, string_list)
}

pub fn _timestamp(_buf: &mut [u8]) -> Result<DateTime<Utc>, ErrorBody> {
    let dt = DateTime::from_timestamp(0, 0).ok_or_else(|| ErrorBody {
        error_code: ErrorCode::Protocol,
        error_message: String::from("Deserialization failed. Invalid timestamp"),
    })?;
    Ok(dt)
}

pub fn reasonmap(buf: &mut Vec<u8>) -> Result<HashMap<types::InetAddr, types::Short>, ErrorBody> {
    extract_map(buf, int, inetaddr, short)
}

pub fn inetaddr(buf: &mut Vec<u8>) -> Result<types::InetAddr, ErrorBody> {
    let addr_len = byte(buf)?;
    let mut addr = Vec::with_capacity(addr_len as usize);
    for _ in 0..addr_len {
        addr.push(byte(buf)?);
    }
    Ok(addr)
}

pub fn inet(buf: &mut Vec<u8>) -> Result<types::Inet, ErrorBody> {
    let inet = types::Inet::new()
        .set_ip(inetaddr(buf)?)
        .set_port(int(buf)? as u32);
    Ok(inet)
}
pub fn extract_bytes<T>(
    buf: &mut Vec<u8>,
    convert: fn(&mut Vec<u8>) -> Result<T, ErrorBody>,
) -> Result<Option<Vec<u8>>, ErrorBody>
where
    T: Into<i32>,
{
    let bytes_len = convert(buf)?.into();
    if bytes_len < 0 {
        return Ok(None);
    }

    let mut bytes = Vec::with_capacity(bytes_len as usize);
    for _ in 0..bytes_len {
        bytes.push(byte(buf)?);
    }

    Ok(Some(bytes))
}

pub fn bytes(buf: &mut Vec<u8>) -> Result<Option<Vec<u8>>, ErrorBody> {
    extract_bytes(buf, int)
}

pub fn short_bytes(buf: &mut Vec<u8>) -> Result<Option<Vec<u8>>, ErrorBody> {
    extract_bytes(buf, short)
}

pub fn consistency(buf: &mut Vec<u8>) -> Result<ConsistencyLvl, ErrorBody> {
    match short(buf)? {
        0x0000 => Ok(ConsistencyLvl::Any),
        0x0001 => Ok(ConsistencyLvl::One),
        0x0002 => Ok(ConsistencyLvl::Two),
        0x0003 => Ok(ConsistencyLvl::Three),
        0x0004 => Ok(ConsistencyLvl::Quorum),
        0x0005 => Ok(ConsistencyLvl::All),
        0x0006 => Ok(ConsistencyLvl::LocalQuorum),
        0x0007 => Ok(ConsistencyLvl::EachQuorum),
        0x0008 => Ok(ConsistencyLvl::Serial),
        0x0009 => Ok(ConsistencyLvl::LocalSerial),
        0x000A => Ok(ConsistencyLvl::LocalOne),
        _ => Err(ErrorBody::new(
            ErrorCode::Protocol,
            "Deserialization failed. Invalid consistency level",
        )),
    }
}

pub fn option(buf: &mut Vec<u8>) -> Result<CQLType, ErrorBody> {
    match short(buf)? {
        0x0000 => Ok(CQLType::Custom(string(buf)?)),
        0x0001 => Ok(CQLType::Ascii),
        0x0002 => Ok(CQLType::Bigint),
        0x0003 => Ok(CQLType::Blob),
        0x0004 => Ok(CQLType::Boolean),
        0x0005 => Ok(CQLType::Counter),
        0x0006 => Ok(CQLType::Decimal),
        0x0007 => Ok(CQLType::Double),
        0x0008 => Ok(CQLType::Float),
        0x0009 => Ok(CQLType::Int),
        0x000A => Ok(CQLType::Text),
        0x000B => Ok(CQLType::Timestamp),
        0x000C => Ok(CQLType::Uuid),
        0x000D => Ok(CQLType::Varchar),
        0x000E => Ok(CQLType::Varint),
        0x000F => Ok(CQLType::Timeuuid),
        0x0010 => Ok(CQLType::Inet),
        0x0011 => Ok(CQLType::Date),
        0x0012 => Ok(CQLType::Time),
        0x0013 => Ok(CQLType::Smallint),
        0x0014 => Ok(CQLType::Tinyint),
        0x0015 => Ok(CQLType::Duration),
        0x0020 => Ok(CQLType::List(Box::from(option(buf)?))),
        0x0021 => Ok(CQLType::Map(
            Box::from(option(buf)?),
            Box::from(option(buf)?),
        )),
        0x0022 => Ok(CQLType::Set(Box::from(option(buf)?))),
        0x0030 => Ok(CQLType::Udt),
        0x0031 => Ok(CQLType::Tuple),
        _ => Err(ErrorBody::new(
            ErrorCode::Protocol,
            "Deserialization failed. Invalid CQL type",
        )),
    }
}

pub fn cql_value(mut buf: Vec<u8>, cql_type: &CQLType) -> Result<CQLValue, ErrorBody> {
    match cql_type {
        CQLType::Ascii => {
            match String::from_utf8(buf) {
                //debe cambiarse a ascii
                Ok(string) => Ok(CQLValue::Ascii(string)),
                Err(_) => Err(ErrorBody::new(ErrorCode::Protocol, "Out of range ascii")),
            }
        }
        CQLType::Bigint => Ok(CQLValue::Bigint(long(&mut buf)?)),
        CQLType::Blob => Ok(CQLValue::Blob(buf)),
        CQLType::Boolean => {
            let value = byte(&mut buf)?;
            match value {
                0 => Ok(CQLValue::Boolean(false)),
                _ => Ok(CQLValue::Boolean(true)),
            }
        }
        CQLType::Counter => Ok(CQLValue::Counter(long(&mut buf)?)),
        /*
        CQLType::Decimal => {
            let value = deserialization::double(body)?;
            values.push(types::CQLValue::Decimal(value));
        }*/
        CQLType::Double => Ok(CQLValue::Double(double(&mut buf)?)),
        CQLType::Float => Ok(CQLValue::Float(float(&mut buf)?)),
        CQLType::Int => Ok(CQLValue::Int(int(&mut buf)?)),
        CQLType::Text => match String::from_utf8(buf) {
            Ok(string) => Ok(CQLValue::Text(string)),
            Err(_) => Err(ErrorBody::new(ErrorCode::Protocol, "Invalid value Text")),
        },
        CQLType::Timestamp => {
            match Utc.timestamp_millis_opt(long(&mut buf)?) {
                LocalResult::Single(date) => Ok(CQLValue::Timestamp(date)),
                _ => Ok(CQLValue::Null), //revisar opcion ambigua del result que arroja
            }
        }
        CQLType::Uuid => Ok(CQLValue::Uuid(uuid(&mut buf)?)),
        CQLType::Varchar => match String::from_utf8(buf) {
            Ok(string) => Ok(CQLValue::Varchar(string)),
            Err(_) => Err(ErrorBody::new(ErrorCode::Protocol, "Invalid value Varchar")),
        },
        //CQLType::Varint
        //CQLType::Timeuuid
        //CQLType::Inet
        CQLType::Date => {
            let value = int(&mut buf)?;
            match uint_to_date(value as u32) {
                Some(date) => Ok(CQLValue::Date(date)),
                _ => Ok(CQLValue::Null), //revisar opcion ambigua del result que arroja
            }
        }
        CQLType::Time => {
            let value = long(&mut buf)? as u64;
            match u64_to_time(value) {
                Some(time) => Ok(CQLValue::Time(time)),
                _ => Ok(CQLValue::Null),
            }
        }
        /*
        CQLType::Varint => {
            let value = deserialization::long(body)?;
            values.push(types::CQLValue::Varint(value));
        }*/
        _ => Err(ErrorBody::new(ErrorCode::Protocol, "Invalid column type")),
    }
}
pub fn value(buf: &mut Vec<u8>) -> Result<Values, ErrorBody> {
    let value_len = int(buf)?;
    if value_len < -2 {
        return Err(ErrorBody::new(
            ErrorCode::Protocol,
            "Deserialization failed. Invalid value length",
        ));
    } else if value_len == -2 {
        return Ok(Values::NotSet);
    } else if value_len == -1 {
        return Ok(Values::Null);
    }

    let mut value = Vec::with_capacity(value_len as usize);
    for _ in 0..value_len {
        value.push(buf.remove(0));
    }

    Ok(Values::Value(value))
}

pub fn unnamed_values(buf: &mut Vec<u8>) -> Result<types::ValueList, ErrorBody> {
    let values_len = short(buf)?;
    if values_len == 0 {
        return Err(ErrorBody::new(
            ErrorCode::Protocol,
            "Deserialization failed. Invalid number of values",
        ));
    }

    let mut values = Vec::with_capacity(values_len as usize);
    for _ in 0..values_len {
        values.push(value(buf)?);
    }

    Ok(values)
}

#[cfg(test)]

mod tests {
    use chrono::{TimeZone, Utc};

    use crate::frame::utils::deserialization::{
        _ishort, byte, bytes, consistency, cql_value, int, long, long_string, option, short,
        short_bytes, string, string_list, string_map, string_multimap, uint, unnamed_values, value,
    };
    use crate::frame::utils::types::{CQLType, CQLValue, ConsistencyLvl, Values};
    use std::collections::HashMap;

    #[test]
    fn test_cql_type_ascii() {
        let vec = b"test".to_vec();
        let result = CQLValue::Ascii("test".to_string());
        assert_eq!(result, cql_value(vec, &CQLType::Ascii).unwrap())
    }
    #[test]
    fn test_cql_type_int() {
        let vec = (5 as i32).to_be_bytes().to_vec();
        let result = CQLValue::Int(5);
        assert_eq!(result, cql_value(vec, &CQLType::Int).unwrap())
    }

    #[test]
    fn test_cql_type_timestamp() {
        let vec = (0 as i64).to_be_bytes().to_vec();
        let result = CQLValue::Timestamp(Utc.timestamp_millis_opt(0).unwrap());
        assert_eq!(result, cql_value(vec, &CQLType::Timestamp).unwrap())
    }

    #[test]
    fn test_cql_type_boolean() {
        let vec = (0 as u8).to_be_bytes().to_vec();
        let result = CQLValue::Boolean(false);
        assert_eq!(result, cql_value(vec, &CQLType::Boolean).unwrap())
    }

    #[test]
    fn test_cql_type_boolean_true() {
        let vec = (5 as u8).to_be_bytes().to_vec();
        let result = CQLValue::Boolean(true);
        assert_eq!(result, cql_value(vec, &CQLType::Boolean).unwrap())
    }

    #[test]
    fn test_byte() {
        let mut vec = vec![0x01];
        let result = byte(&mut vec).unwrap();
        assert_eq!(result, 0x01);
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_short() {
        let mut vec = vec![0x00, 0x02];
        let result = short(&mut vec).unwrap();
        assert_eq!(result, 0x0002);
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_int() {
        let mut vec = vec![0x00, 0x00, 0x00, 0x05];
        let result = int(&mut vec).unwrap();
        assert_eq!(result, 0x00000005);
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_invalid_extraction() {
        let mut vec = vec![0x00, 0x10, 0x08];
        let result = int(&mut vec);
        assert!(result.is_err());
    }

    #[test]
    fn test_long() {
        let mut vec = vec![0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03];
        let result = long(&mut vec).unwrap();
        assert_eq!(result, 0x0000000000000003);
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_ishort() {
        let mut vec = vec![0x00, 0x09];
        let result = _ishort(&mut vec).unwrap();
        assert_eq!(result, 0x0009);
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_uint() {
        let mut vec = vec![0x00, 0x00, 0x00, 0x0A];
        let result = uint(&mut vec).unwrap();
        assert_eq!(result, 0x0000000A);
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_string() {
        let mut vec = vec![0x00, 0x04, 0x74, 0x65, 0x73, 0x74];
        let result = string(&mut vec).unwrap();
        assert_eq!(result, "test");
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_long_string() {
        let mut vec = vec![
            0x00, 0x00, 0x00, 0x09, 0x6C, 0x6F, 0x6E, 0x67, 0x20, 0x74, 0x65, 0x73, 0x74,
        ];
        let result = long_string(&mut vec).unwrap();
        assert_eq!(result, "long test");
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_string_list() {
        let mut vec = vec![
            0x00, 0x03, 0x00, 0x01, 0x61, 0x00, 0x04, 0x62, 0x6C, 0x75, 0x65, 0x00, 0x03, 0x64,
            0x6F, 0x73,
        ];
        let result = string_list(&mut vec).unwrap();
        assert_eq!(result, vec!["a", "blue", "dos"]);
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_string_map() {
        let mut vec = vec![
            0x00, 0x02, 0x00, 0x01, 0x31, 0x00, 0x03, 0x6F, 0x6E, 0x65, 0x00, 0x01, 0x32, 0x00,
            0x03, 0x74, 0x77, 0x6F,
        ];
        let result = string_map(&mut vec).unwrap();
        let mut map = HashMap::new();
        map.insert("1".to_string(), "one".to_string());
        map.insert("2".to_string(), "two".to_string());
        assert_eq!(result, map);
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_string_multimap() {
        let mut vec = vec![
            0x00, 0x02, 0x00, 0x01, 0x031, 0x00, 0x03, 0x00, 0x01, 0x6F, 0x00, 0x01, 0x6E, 0x00,
            0x01, 0x65, 0x00, 0x01, 0x32, 0x00, 0x03, 0x00, 0x01, 0x74, 0x00, 0x01, 0x77, 0x00,
            0x01, 0x6F,
        ];
        let result = string_multimap(&mut vec).unwrap();
        let mut map = HashMap::new();
        map.insert(
            "1".to_string(),
            vec!["o".to_string(), "n".to_string(), "e".to_string()],
        );
        map.insert(
            "2".to_string(),
            vec!["t".to_string(), "w".to_string(), "o".to_string()],
        );
        assert_eq!(result, map);
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_bytes() {
        let mut vec = vec![0x00, 0x00, 0x00, 0x03, 0x01, 0x02, 0x03];
        let result = bytes(&mut vec).unwrap();
        assert_eq!(result, Some(vec![0x01, 0x02, 0x03]));
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_short_bytes() {
        let mut vec = vec![0x00, 0x03, 0x09, 0x0A, 0x0F];
        let result = short_bytes(&mut vec).unwrap();
        assert_eq!(result, Some(vec![0x09, 0x0A, 0x0F]));
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_consistency() {
        let mut vec = vec![0x00, 0x04];
        let result = consistency(&mut vec).unwrap();
        assert_eq!(result, ConsistencyLvl::Quorum);
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_invalid_consistency() {
        let mut vec = vec![0x00, 0x0B];
        let result = consistency(&mut vec);
        assert!(result.is_err());
    }

    /*      Adaptar al nuevo CQL type
    #[test]
    fn test_get_type() {
        let result = get_type(0x0001).unwrap();
        assert_eq!(result, CQLtype::Ascii);
    }*/

    #[test]
    fn test_invalid_get_type() {
        let mut buf = vec![0x01, 0x00];
        let result = option(&mut buf);
        assert!(result.is_err());
    }

    #[test]
    fn test_value() {
        let mut vec = vec![0x00, 0x00, 0x00, 0x03, 0x01, 0x02, 0x03];
        let result = value(&mut vec).unwrap();
        assert_eq!(result, Values::Value(vec![0x01, 0x02, 0x03]));
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_unnamed_values() {
        let mut vec = vec![
            0x00, 0x02, 0x00, 0x00, 0x00, 0x03, 0x0A, 0x0B, 0x0C, 0x00, 0x00, 0x00, 0x03, 0x0D,
            0x0E, 0x0F,
        ];
        let result = unnamed_values(&mut vec).unwrap();
        assert_eq!(
            result,
            vec![
                Values::Value(vec![0x0A, 0x0B, 0x0C]),
                Values::Value(vec![0x0D, 0x0E, 0x0F])
            ]
        );
        assert_eq!(vec, vec![]);
    }

    #[test]
    fn test_cql_date() {
        let mut date: Vec<u8> = vec![0, 0, 0, 4, 128, 0, 78, 57];
        let value = bytes(&mut date).unwrap();
        let result = cql_value(value.unwrap(), &CQLType::Date).unwrap();
    }
}
