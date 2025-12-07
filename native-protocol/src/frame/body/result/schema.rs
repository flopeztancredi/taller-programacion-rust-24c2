/*use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::utils::{deserialization, serialization};

#[derive(Debug, Default, PartialEq)]
pub struct ResultSchemaChange {
    change_type: String,
    target: String,
    keyspace: String,
    object: Option<String>,
}

impl ResultSchemaChange {
    pub fn deserialize(body: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let change_type = deserialization::string(body)?;
        if change_type != "CREATED" && change_type != "UPDATED" && change_type != "DROPPED" {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid schema change type",
            ));
        }

        let target = deserialization::string(body)?;
        if target != "KEYSPACE" && target != "TABLE" && target != "TYPE" {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid schema change target",
            ));
        }

        let keyspace = deserialization::string(body)?;
        let object = if target != "KEYSPACE" {
            Some(deserialization::string(body)?)
        } else {
            None
        };

        Ok(ResultSchemaChange {
            change_type,
            target,
            keyspace,
            object,
        })
    }

    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        s.append(&mut serialization::string(
            &self.change_type,
            serialization::short,
        ));
        s.append(&mut serialization::string(
            &self.target,
            serialization::short,
        ));
        s.append(&mut serialization::string(
            &self.keyspace,
            serialization::short,
        ));
        if let Some(object) = &self.object {
            s.append(&mut serialization::string(object, serialization::short));
        }
        Ok(s)
    }

    pub fn set_change_type(mut self, change_type: &str) -> Self {
        self.change_type = change_type.to_string();
        self
    }

    pub fn set_target(mut self, target: &str) -> Self {
        self.target = target.to_string();
        self
    }

    pub fn set_keyspace(mut self, keyspace: &str) -> Self {
        self.keyspace = keyspace.to_string();
        self
    }

    pub fn set_object(mut self, object: &str) -> Result<Self, ErrorBody> {
        if self.target == "KEYSPACE" {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Object is not expected for keyspace schema change",
            ));
        }
        self.object = Some(object.to_string());
        Ok(self)
    }
}
*/
