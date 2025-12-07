use crate::frame::body::query::flags::QueryFlags;
use crate::frame::utils::deserialization;
use crate::{
    errors::{ErrorBody, ErrorCode},
    frame::utils::{
        serialization,
        types::{self, ConsistencyLvl},
    },
};

#[derive(Debug, PartialEq)]
pub struct QueryParams {
    pub consistency: ConsistencyLvl,
    pub flags: QueryFlags,
    pub values: Option<types::ValueList>,
    pub result_page_size: Option<types::Int>,
    pub paging_state: types::Bytes,
    pub serial_consistency: ConsistencyLvl,
    pub timestamp: Option<types::Long>,
    pub keyspace: Option<String>,
    pub now_in_seconds: Option<types::Int>,
}

impl QueryParams {
    pub fn deserialize(body: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let mut query_params = QueryParams::default();
        query_params.set_consistency(deserialization::consistency(body)?);
        query_params.flags = QueryFlags::deserialize(body)?;

        if query_params.flags.values {
            if query_params.flags.w_name_values {
                // todo: use names for values
                query_params.set_values(deserialization::unnamed_values(body)?);
            } else {
                query_params.set_values(deserialization::unnamed_values(body)?);
            }
        }

        if query_params.flags.page_size {
            query_params.set_result_page_size(deserialization::int(body)?);
        }
        if query_params.flags.with_paging_state {
            query_params.set_paging_state(deserialization::bytes(body)?);
        }
        if query_params.flags.w_serial_consistency {
            query_params.set_serial_consistency(deserialization::consistency(body)?)?;
        }
        if query_params.flags.w_default_timestamp {
            query_params.set_timestamp(deserialization::long(body)?);
        }
        if query_params.flags.w_keyspace {
            query_params.set_keyspace(deserialization::string(body)?);
        }
        if query_params.flags.w_now_in_seconds {
            query_params.set_now_in_seconds(deserialization::int(body)?);
        }
        Ok(query_params)
    }

    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        s.append(&mut serialization::consistency(&self.consistency)?);
        s.append(&mut self.flags.serialize());
        if self.flags.values {
            let Some(vec_values) = &self.values else {
                return Err(ErrorBody::new(
                    ErrorCode::Protocol,
                    "Serialize query params, flag values set with no values",
                ));
            };
            s.append(&mut serialization::short(vec_values.len()));

            //revisar los name_values
            // if self.flags.w_name_values {}
            for val in vec_values {
                s.append(&mut serialization::value(val));
            }
        }

        if self.flags.page_size {
            let Some(page_size) = &self.result_page_size else {
                return Err(ErrorBody::new(
                    ErrorCode::Protocol,
                    "Serialize query params, flag result page size set with no value",
                ));
            };
            s.append(&mut page_size.to_be_bytes().to_vec());
        }

        if self.flags.with_paging_state {
            let Some(paging_state) = &self.paging_state else {
                return Err(ErrorBody::new(
                    ErrorCode::Protocol,
                    "Serialize query params, flag result paging state set with no value",
                ));
            };
            s.append(&mut serialization::int(paging_state.len()));
            s.extend(paging_state);
        }

        if self.flags.w_serial_consistency {
            s.append(&mut serialization::consistency(&ConsistencyLvl::Serial)?);
        }

        if self.flags.w_default_timestamp {
            let Some(time_stamp) = &self.timestamp else {
                return Err(ErrorBody::new(
                    ErrorCode::Protocol,
                    "Serialize query params, flag timestamp set with no value",
                ));
            };
            s.append(&mut time_stamp.to_be_bytes().to_vec());
        }

        if self.flags.w_keyspace {
            let Some(key_space) = &self.keyspace else {
                return Err(ErrorBody::new(
                    ErrorCode::Protocol,
                    "Serialize query params, flag key space with no value",
                ));
            };
            s.append(&mut serialization::string(key_space, serialization::short));
        }

        if self.flags.w_now_in_seconds {
            let Some(now_in_seconds) = &self.now_in_seconds else {
                return Err(ErrorBody::new(
                    ErrorCode::Protocol,
                    "Serialize query params, flag now in seconds set with no value",
                ));
            };
            s.append(&mut now_in_seconds.to_be_bytes().to_vec());
        }

        Ok(s)
    }

    pub fn set_flag(&mut self, flag: i32, value: bool) {
        self.flags.set_flag(flag, value);
    }

    pub fn set_flags(&mut self, flags: i32) {
        self.flags = QueryFlags::from(flags);
    }

    pub fn set_consistency(&mut self, consistency: ConsistencyLvl) {
        self.consistency = consistency;
    }

    pub fn set_values(&mut self, values: types::ValueList) {
        self.values = Some(values);
    }

    pub fn set_result_page_size(&mut self, result_page_size: types::Int) {
        self.result_page_size = Some(result_page_size);
    }

    pub fn set_paging_state(&mut self, paging_state: types::Bytes) {
        self.paging_state = paging_state;
    }

    pub fn set_serial_consistency(
        &mut self,
        serial_consistency: ConsistencyLvl,
    ) -> Result<(), ErrorBody> {
        if serial_consistency != ConsistencyLvl::Serial
            && serial_consistency != ConsistencyLvl::LocalSerial
        {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid serial consistency",
            ));
        }
        self.serial_consistency = serial_consistency;
        Ok(())
    }

    pub fn set_timestamp(&mut self, timestamp: types::Long) {
        self.flags.set_flag(0x20, true);
        self.timestamp = Some(timestamp);
    }

    pub fn set_keyspace(&mut self, keyspace: String) {
        self.flags.set_flag(0x80, true);
        self.keyspace = Some(keyspace);
    }

    pub fn set_now_in_seconds(&mut self, now_in_seconds: types::Int) {
        self.now_in_seconds = Some(now_in_seconds);
    }
}

// Getters
impl QueryParams {
    pub fn get_consistency(&self) -> &ConsistencyLvl {
        &self.consistency
    }

    pub fn get_w_keyspace(&self) -> bool {
        self.flags.w_keyspace
    }
}
impl Default for QueryParams {
    fn default() -> Self {
        QueryParams {
            consistency: Default::default(),
            flags: Default::default(),
            values: None,
            result_page_size: None,
            paging_state: None,
            serial_consistency: ConsistencyLvl::Serial,
            timestamp: None,
            keyspace: None,
            now_in_seconds: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::utils::types::Values;

    #[test]
    fn test_serialization_query_params_default() {
        let query_params = QueryParams::default();
        let result = vec![
            0x00, 0x01, // Consistency One
            0x00, 0x00, 0x00, 0x00, // Sin flags
        ];

        assert_eq!(result, query_params.serialize().unwrap());
    }

    #[test]
    fn test_serialization_query_params_all() {
        let query_params = QueryParams {
            consistency: Default::default(),
            flags: QueryFlags {
                values: true,
                skip_metadata: true,
                page_size: true,
                with_paging_state: true,
                w_serial_consistency: true,
                w_default_timestamp: true,
                w_name_values: true,
                w_keyspace: true,
                w_now_in_seconds: true,
            },
            values: Some(vec![Values::Value(vec![0x01, 0x02])]),
            result_page_size: Some(4),
            paging_state: Some(vec![0x04, 0x02]),
            serial_consistency: ConsistencyLvl::Serial,
            timestamp: Some(10),
            keyspace: Some("hola".to_string()),
            now_in_seconds: Some(5),
        };

        let result = vec![
            0x00,
            0x01, // One
            0x00,
            0x00,
            0x01,
            0b1111_1111, // todas las flags
            0x00,
            0x01, // n values              habra que
            0x00,
            0x00,
            0x00,
            0x02, // n bytes next value
            0x01,
            0x02, // bytes value
            0x00,
            0x00,
            0x00,
            0x04, // int page_size
            0x00,
            0x00,
            0x00,
            0x02, // int next n bytes
            0x04,
            0x02, //bytes paging state
            0x00,
            0x08, //Conistency Serial
            0x00,
            0x00,
            0x00,
            0x00,
            0x00,
            0x00,
            0x00,
            0x0A, //timestamp
            0x00,
            0x04, //n bytes next string
            0x68,
            0x6F,
            0x6C,
            0x61, // hola a bytes
            0x00,
            0x00,
            0x00,
            0x05, // int now in seconds
        ];

        assert_eq!(result, query_params.serialize().unwrap());
    }

    #[test]
    fn test_serialization_query_flags_all() {
        let flags = QueryFlags {
            values: true,
            skip_metadata: true,
            page_size: true,
            with_paging_state: true,
            w_serial_consistency: true,
            w_default_timestamp: true,
            w_name_values: true,
            w_keyspace: true,
            w_now_in_seconds: true,
        };
        assert_eq!(vec![0b0, 0b0, 0b0000_0001, 0b1111_1111], flags.serialize())
    }

    #[test]
    fn test_serialization_query_flags_some() {
        let flags = QueryFlags {
            values: true,
            skip_metadata: false,
            page_size: true,
            with_paging_state: true,
            w_serial_consistency: true,
            w_default_timestamp: false,
            w_name_values: true,
            w_keyspace: false,
            w_now_in_seconds: true,
        };
        assert_eq!(vec![0b0, 0b0, 0b0000_0001, 0b0101_1101], flags.serialize())
    }

    #[test]
    fn test_serialization_query_no_flags() {
        let flags = QueryFlags::default();
        assert_eq!(Vec::from([0; 4]), flags.serialize())
    }

    #[test]
    fn test_deserialization_query_params_default() {
        let mut buffer = vec![
            0x00, 0x04, //Quorum default
            0x00, 0x00, 0x00, 0x00, // Sin flags
        ];

        let query_params = QueryParams::deserialize(&mut buffer).unwrap();
        assert_eq!(query_params.consistency, ConsistencyLvl::Quorum);
        assert_eq!(query_params.flags, QueryFlags::default());
    }

    #[test]
    fn test_deserialization_query_params_all() {
        let mut buffer = vec![
            0x00,
            0x04, //Quorum default
            0x00,
            0x00,
            0x01,
            0b1111_1111, // todas las flags
            0x00,
            0x01, // n values
            0x00,
            0x00,
            0x00,
            0x02, // n bytes next value
            0x01,
            0x02, // bytes value
            0x00,
            0x00,
            0x00,
            0x04, // int page_size
            0x00,
            0x00,
            0x00,
            0x02, // int next n bytes
            0x04,
            0x02, //bytes paging state
            0x00,
            0x08, //Conistency Serial
            0x00,
            0x00,
            0x00,
            0x00,
            0x00,
            0x00,
            0x00,
            0x0A, //timestamp
            0x00,
            0x04, //n bytes next string
            0x68,
            0x6F,
            0x6C,
            0x61, // hola a bytes
            0x00,
            0x00,
            0x00,
            0x05, // int now in seconds
        ];

        let query_params = QueryParams::deserialize(&mut buffer).unwrap();
        assert_eq!(query_params.consistency, ConsistencyLvl::Quorum);
        assert_eq!(
            query_params.flags,
            QueryFlags {
                values: true,
                skip_metadata: true,
                page_size: true,
                with_paging_state: true,
                w_serial_consistency: true,
                w_default_timestamp: true,
                w_name_values: true,
                w_keyspace: true,
                w_now_in_seconds: true,
            }
        );
        assert_eq!(
            query_params.values,
            Some(vec![Values::Value(vec![0x01, 0x02])])
        );
        assert_eq!(query_params.result_page_size, Some(4));
        assert_eq!(query_params.paging_state, vec![0x04, 0x02].into());
        assert_eq!(query_params.serial_consistency, ConsistencyLvl::Serial);
        assert_eq!(query_params.timestamp, Some(10));
        assert_eq!(query_params.keyspace, Some("hola".to_string()));
        assert_eq!(query_params.now_in_seconds, Some(5));
    }

    #[test]
    fn test_deserialization_query_flags_all() {
        let mut buffer: Vec<u8> = vec![0x00, 0x00, 0x01, 0xFF];
        let flags = QueryFlags::deserialize(&mut buffer).unwrap();
        assert_eq!(
            flags,
            QueryFlags {
                values: true,
                skip_metadata: true,
                page_size: true,
                with_paging_state: true,
                w_serial_consistency: true,
                w_default_timestamp: true,
                w_name_values: true,
                w_keyspace: true,
                w_now_in_seconds: true,
            }
        )
    }

    #[test]
    fn test_deserialization_query_flags_some() {
        let mut buffer = vec![0b0, 0b0, 0b0000_0001, 0b0101_1101];
        let flags = QueryFlags::deserialize(&mut buffer).unwrap();
        assert_eq!(
            flags,
            QueryFlags {
                values: true,
                skip_metadata: false,
                page_size: true,
                with_paging_state: true,
                w_serial_consistency: true,
                w_default_timestamp: false,
                w_name_values: true,
                w_keyspace: false,
                w_now_in_seconds: true,
            }
        )
    }

    #[test]
    fn test_serialization_error_no_values() {
        let query_params = QueryParams {
            consistency: Default::default(),
            flags: QueryFlags {
                values: true,
                skip_metadata: true,
                page_size: true,
                with_paging_state: true,
                w_serial_consistency: true,
                w_default_timestamp: true,
                w_name_values: true,
                w_keyspace: true,
                w_now_in_seconds: true,
            },
            values: None,
            result_page_size: Some(4),
            paging_state: Some(vec![0x04, 0x02]),
            serial_consistency: ConsistencyLvl::Serial,
            timestamp: Some(10),
            keyspace: Some("hola".to_string()),
            now_in_seconds: Some(5),
        };

        assert_eq!(query_params.serialize().is_err(), true);
    }

    #[test]
    fn test_serialization_error_no_page_size() {
        let query_params = QueryParams {
            consistency: Default::default(),
            flags: QueryFlags {
                values: true,
                skip_metadata: true,
                page_size: true,
                with_paging_state: true,
                w_serial_consistency: true,
                w_default_timestamp: true,
                w_name_values: true,
                w_keyspace: true,
                w_now_in_seconds: true,
            },
            values: Some(vec![Values::Value(vec![0x01, 0x02])]),
            result_page_size: None,
            paging_state: Some(vec![0x04, 0x02]),
            serial_consistency: ConsistencyLvl::Serial,
            timestamp: Some(10),
            keyspace: Some("hola".to_string()),
            now_in_seconds: Some(5),
        };

        assert_eq!(query_params.serialize().is_err(), true);
    }

    #[test]
    fn test_serialization_error_no_paging_state() {
        let query_params = QueryParams {
            consistency: Default::default(),
            flags: QueryFlags {
                values: true,
                skip_metadata: true,
                page_size: true,
                with_paging_state: true,
                w_serial_consistency: true,
                w_default_timestamp: true,
                w_name_values: true,
                w_keyspace: true,
                w_now_in_seconds: true,
            },
            values: Some(vec![Values::Value(vec![0x01, 0x02])]),
            result_page_size: Some(4),
            paging_state: None,
            serial_consistency: ConsistencyLvl::Serial,
            timestamp: Some(10),
            keyspace: Some("hola".to_string()),
            now_in_seconds: Some(5),
        };

        assert_eq!(query_params.serialize().is_err(), true);
    }

    #[test]
    fn test_serialization_error_no_timestamp() {
        let query_params = QueryParams {
            consistency: Default::default(),
            flags: QueryFlags {
                values: true,
                skip_metadata: true,
                page_size: true,
                with_paging_state: true,
                w_serial_consistency: true,
                w_default_timestamp: true,
                w_name_values: true,
                w_keyspace: true,
                w_now_in_seconds: true,
            },
            values: Some(vec![Values::Value(vec![0x01, 0x02])]),
            result_page_size: Some(4),
            paging_state: Some(vec![0x04, 0x02]),
            serial_consistency: ConsistencyLvl::Serial,
            timestamp: None,
            keyspace: Some("hola".to_string()),
            now_in_seconds: Some(5),
        };

        assert_eq!(query_params.serialize().is_err(), true);
    }

    #[test]
    fn test_serialization_error_no_keyspace() {
        let query_params = QueryParams {
            consistency: Default::default(),
            flags: QueryFlags {
                values: true,
                skip_metadata: true,
                page_size: true,
                with_paging_state: true,
                w_serial_consistency: true,
                w_default_timestamp: true,
                w_name_values: true,
                w_keyspace: true,
                w_now_in_seconds: true,
            },
            values: Some(vec![Values::Value(vec![0x01, 0x02])]),
            result_page_size: Some(4),
            paging_state: Some(vec![0x04, 0x02]),
            serial_consistency: ConsistencyLvl::Serial,
            timestamp: Some(10),
            keyspace: None,
            now_in_seconds: Some(5),
        };

        assert_eq!(query_params.serialize().is_err(), true);
    }

    #[test]
    fn test_serialization_error_no_now_in_seconds() {
        let query_params = QueryParams {
            consistency: Default::default(),
            flags: QueryFlags {
                values: true,
                skip_metadata: true,
                page_size: true,
                with_paging_state: true,
                w_serial_consistency: true,
                w_default_timestamp: true,
                w_name_values: true,
                w_keyspace: true,
                w_now_in_seconds: true,
            },
            values: Some(vec![Values::Value(vec![0x01, 0x02])]),
            result_page_size: Some(4),
            paging_state: Some(vec![0x04, 0x02]),
            serial_consistency: ConsistencyLvl::Serial,
            timestamp: Some(10),
            keyspace: Some("hola".to_string()),
            now_in_seconds: None,
        };

        assert_eq!(query_params.serialize().is_err(), true);
    }

    #[test]
    fn test_set_serial_consistency_error() {
        let mut query_params = QueryParams::default();
        assert_eq!(
            query_params
                .set_serial_consistency(ConsistencyLvl::One)
                .is_err(),
            true
        );
    }
}
