use crate::{
    errors::{ErrorBody, ErrorCode},
    frame::utils::{deserialization, serialization, types::StringList},
};

#[derive(Debug, PartialEq, Default)]

pub struct SchemaChangeBody {
    type_of_change: String,
    target: String,
    option: OptionTarget,
}

#[derive(Debug, PartialEq)]
pub enum OptionTarget {
    Single(String),
    Double(String, String),
    Multiple(String, String, StringList),
}

impl Default for OptionTarget {
    fn default() -> Self {
        Self::Single(String::new())
    }
}
impl OptionTarget {
    pub fn deserialize(buf: &mut Vec<u8>, target: &str) -> Result<Self, ErrorBody> {
        match target {
            "KEYSPACE" => {
                let keyspace_change = deserialization::string(buf)?;
                Ok(OptionTarget::Single(keyspace_change))
            }
            "TABLE" | "TYPE" => {
                let keyspace_change = deserialization::string(buf)?;
                let name_object = deserialization::string(buf)?;
                Ok(OptionTarget::Double(keyspace_change, name_object))
            }
            "FUNCTION" | "AGREGATE" => {
                let keyspace_change = deserialization::string(buf)?;
                let name_object = deserialization::string(buf)?;
                let argument_types_cql = deserialization::string_list(buf)?;
                Ok(OptionTarget::Multiple(
                    keyspace_change,
                    name_object,
                    argument_types_cql,
                ))
            }
            _ => Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Deserialize OptionTarget type, invalid type target",
            )),
        }
    }
    pub fn serialize(&self) -> Vec<u8> {
        let mut s = vec![];
        match self {
            OptionTarget::Single(keyspace) => serialization::string(keyspace, serialization::short),
            OptionTarget::Double(keyspace, name_object) => {
                s.append(&mut serialization::string(keyspace, serialization::short));
                s.append(&mut serialization::string(
                    name_object,
                    serialization::short,
                ));
                s
            }
            OptionTarget::Multiple(keyspace, name, argument_types_cql) => {
                s.append(&mut serialization::string(keyspace, serialization::short));
                s.append(&mut serialization::string(name, serialization::short));
                s.append(&mut serialization::string_list(argument_types_cql));
                s
            }
        }
    }

    pub fn from_vec(target: &str, mut vec: Vec<String>) -> Result<Self, ErrorBody> {
        let Some(keyspace_change) = vec.pop() else {
            return Err(ErrorBody::new(
                ErrorCode::Server,
                "Vector empty, no value to keyspace",
            ));
        };
        match target {
            "KEYSPACE" => Ok(OptionTarget::Single(keyspace_change)),
            "TABLE" | "TYPE" => {
                let Some(name_object) = vec.pop() else {
                    return Err(ErrorBody::new(
                        ErrorCode::Server,
                        "With target TABLE or TYPE, no value to object",
                    ));
                };
                Ok(OptionTarget::Double(keyspace_change, name_object))
            }
            "FUNCTION" | "AGREGATE" => {
                let Some(name_object) = vec.pop() else {
                    return Err(ErrorBody::new(
                        ErrorCode::Server,
                        "With target FUNCTION or AGREGATE, no value to object",
                    ));
                };
                Ok(OptionTarget::Multiple(keyspace_change, name_object, vec))
            }
            _ => Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Deserialize OptionTarget type, invalid type target",
            )),
        }
    }
}
impl SchemaChangeBody {
    pub fn set_type_of_change(mut self, type_of_change: String) -> Self {
        self.type_of_change = type_of_change;
        self
    }

    pub fn set_target(mut self, target: String) -> Self {
        self.target = target;
        self
    }

    pub fn set_option(mut self, option: OptionTarget) -> Self {
        self.option = option;
        self
    }

    pub fn set_option_from_vec(mut self, options: Vec<String>) -> Result<Self, ErrorBody> {
        self.option = OptionTarget::from_vec(&self.target, options)?;
        Ok(self)
    }

    pub fn get_type_of_change(&self) -> &String {
        &self.type_of_change
    }

    pub fn get_target(&self) -> &String {
        &self.target
    }

    pub fn get_option(&self) -> &OptionTarget {
        &self.option
    }

    pub fn deserialize(buf: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let type_of_change = deserialization::string(buf)?;
        if type_of_change != "CREATED" && type_of_change != "UPDATED" && type_of_change != "DROPPED"
        {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid type of change for schema change",
            ));
        }
        let target = deserialization::string(buf)?;
        let option = OptionTarget::deserialize(buf, &target)?;
        Ok(Self {
            type_of_change,
            target,
            option,
        })
    }
    pub fn serialize(&self) -> Vec<u8> {
        let mut s = vec![];
        s.append(&mut serialization::string(
            &self.type_of_change,
            serialization::short,
        ));
        s.append(&mut serialization::string(
            &self.target,
            serialization::short,
        ));
        s.append(&mut self.option.serialize());
        s
    }
}

#[cfg(test)]
mod tests {
    use crate::frame::body::event::schema_change::{OptionTarget, SchemaChangeBody};

    #[test]
    fn test_deserialize_schema_change_option_single() {
        let vec = [
            &("CREATED".len() as u16).to_be_bytes()[..],
            b"CREATED",
            &("KEYSPACE".len() as u16).to_be_bytes()[..],
            b"KEYSPACE",
            &("table1".len() as u16).to_be_bytes()[..],
            b"table1",
        ];

        let sch = SchemaChangeBody {
            type_of_change: "CREATED".to_string(),
            target: "KEYSPACE".to_string(),
            option: OptionTarget::Single("table1".to_string()),
        };
        assert_eq!(
            sch,
            SchemaChangeBody::deserialize(&mut vec.concat().to_vec()).unwrap()
        )
    }

    #[test]
    fn test_deserialize_schema_change_option_double() {
        let vec = [
            &("UPDATED".len() as u16).to_be_bytes()[..],
            b"UPDATED",
            &("TABLE".len() as u16).to_be_bytes()[..],
            b"TABLE",
            &("table1".len() as u16).to_be_bytes()[..],
            b"table1",
            &("col1".len() as u16).to_be_bytes()[..],
            b"col1",
        ];
        let sch = SchemaChangeBody {
            type_of_change: "UPDATED".to_string(),
            target: "TABLE".to_string(),
            option: OptionTarget::Double("table1".to_string(), "col1".to_string()),
        };
        assert_eq!(
            sch,
            SchemaChangeBody::deserialize(&mut vec.concat().to_vec()).unwrap()
        )
    }

    #[test]
    fn test_deserialize_schema_change_option_multiple() {
        let vec = [
            &("DROPPED".len() as u16).to_be_bytes()[..],
            b"DROPPED",
            &("FUNCTION".len() as u16).to_be_bytes()[..],
            b"FUNCTION",
            &("table1".len() as u16).to_be_bytes()[..],
            b"table1",
            &("col1".len() as u16).to_be_bytes()[..],
            b"col1",
            &[0x00, 0x02],
            &("ASCII".len() as u16).to_be_bytes()[..],
            b"ASCII",
            &("INT".len() as u16).to_be_bytes()[..],
            b"INT",
        ];

        let sch = SchemaChangeBody {
            type_of_change: "DROPPED".to_string(),
            target: "FUNCTION".to_string(),
            option: OptionTarget::Multiple(
                "table1".to_string(),
                "col1".to_string(),
                vec!["ASCII".to_string(), "INT".to_string()],
            ),
        };
        assert_eq!(
            sch,
            SchemaChangeBody::deserialize(&mut vec.concat().to_vec()).unwrap()
        )
    }
    #[test]
    fn test_serialize_schema_change_option_single() {
        let sch = SchemaChangeBody {
            type_of_change: "CREATED".to_string(),
            target: "KEYSPACE".to_string(),
            option: OptionTarget::Single("table1".to_string()),
        };
        let result = [
            &("CREATED".len() as u16).to_be_bytes()[..],
            b"CREATED",
            &("KEYSPACE".len() as u16).to_be_bytes()[..],
            b"KEYSPACE",
            &("table1".len() as u16).to_be_bytes()[..],
            b"table1",
        ];
        assert_eq!(result.concat().to_vec(), sch.serialize())
    }
    #[test]
    fn test_serialize_schema_change_option_double() {
        let sch = SchemaChangeBody {
            type_of_change: "UPDATED".to_string(),
            target: "TABLE".to_string(),
            option: OptionTarget::Double("table1".to_string(), "col1".to_string()),
        };
        let result = [
            &("UPDATED".len() as u16).to_be_bytes()[..],
            b"UPDATED",
            &("TABLE".len() as u16).to_be_bytes()[..],
            b"TABLE",
            &("table1".len() as u16).to_be_bytes()[..],
            b"table1",
            &("col1".len() as u16).to_be_bytes()[..],
            b"col1",
        ];
        assert_eq!(result.concat().to_vec(), sch.serialize())
    }

    #[test]
    fn test_serialize_schema_change_option_multiple() {
        let sch = SchemaChangeBody {
            type_of_change: "DROPPED".to_string(),
            target: "FUNCTION".to_string(),
            option: OptionTarget::Multiple(
                "table1".to_string(),
                "col1".to_string(),
                vec!["ASCII".to_string(), "INT".to_string()],
            ),
        };
        let result = [
            &("DROPPED".len() as u16).to_be_bytes()[..],
            b"DROPPED",
            &("FUNCTION".len() as u16).to_be_bytes()[..],
            b"FUNCTION",
            &("table1".len() as u16).to_be_bytes()[..],
            b"table1",
            &("col1".len() as u16).to_be_bytes()[..],
            b"col1",
            &[0x00, 0x02],
            &("ASCII".len() as u16).to_be_bytes()[..],
            b"ASCII",
            &("INT".len() as u16).to_be_bytes()[..],
            b"INT",
        ];
        assert_eq!(result.concat().to_vec(), sch.serialize())
    }
}
