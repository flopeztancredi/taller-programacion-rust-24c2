use crate::errors::ErrorBody;
use crate::frame::utils::{deserialization, serialization};

#[derive(Debug, Default, PartialEq)]
pub struct ResultSetKeyspace {
    keyspace: String,
}

impl ResultSetKeyspace {
    /// Crea un nuevo ResultSetKeyspace de un `str` que representa el keyspace.
    pub fn new(keyspace: &str) -> Self {
        ResultSetKeyspace {
            keyspace: keyspace.to_string(),
        }
    }

    /// Deserializa un ResultSetKeyspace de un vector de bytes, segun el layout de CQL.
    /// Que es un [string] luego del codigo
    pub fn deserialize(body: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let keyspace = deserialization::string(body)?;
        Ok(ResultSetKeyspace { keyspace })
    }

    /// Serializa un ResultSetKeyspace a un vector de bytes, segun el layout de CQL.
    /// Que es un [string] que representa el keyspace.
    pub fn serialize(&self) -> Vec<u8> {
        serialization::string(&self.keyspace, serialization::short)
    }

    pub fn set_keyspace(mut self, keyspace: &str) -> Self {
        self.keyspace = keyspace.to_string();
        self
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_deserialize() {
        let expected = ResultSetKeyspace::new("keyspace1");
        let mut body = [&[0x00, 0x09][..], b"keyspace1"].concat();
        assert_eq!(ResultSetKeyspace::deserialize(&mut body).unwrap(), expected);
    }

    #[test]
    fn test_serialize() {
        let keyspace = ResultSetKeyspace::new("keyspace1");
        let expected = [&[0x00, 0x09][..], b"keyspace1"].concat();
        assert_eq!(keyspace.serialize(), expected);
    }

    #[test]
    fn test_set_keyspace() {
        let keyspace = ResultSetKeyspace::new("keyspace1");
        let expected = ResultSetKeyspace::new("keyspace2");
        assert_eq!(keyspace.set_keyspace("keyspace2"), expected);
    }
}
