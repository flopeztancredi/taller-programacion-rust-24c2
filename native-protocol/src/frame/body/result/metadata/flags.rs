use crate::errors::{ErrorBody, ErrorCode};
use crate::frame::utils::{deserialization, serialization};

#[derive(Debug, PartialEq, Default)]
pub struct MetadataFlags {
    global_table_spec: bool,
    has_more_pages: bool,
    no_metadata: bool,
    new_metadata: bool,
}

impl MetadataFlags {
    /// Crea un nuevo MetadataFlags a partir de un i32 que representa los flags.
    /// con la siguiente mascara:                                                           
    /// 0x0001 -> global_table_spec                                                                         
    /// 0x0002 -> has_more_pages                                                                            
    /// 0x0004 -> no_metadata                                                                                   
    /// 0x0008 -> new_metadata                                                                          
    pub fn new(flags: i32) -> Self {
        MetadataFlags {
            global_table_spec: flags & 0x0001 != 0x0000,
            has_more_pages: flags & 0x0002 != 0x0000,
            no_metadata: flags & 0x0004 != 0x0000,
            new_metadata: flags & 0x0008 != 0x0000,
        }
    }

    /// Deserializa un MetadataFlags de un vector de bytes, segun el layout de CQL.
    /// Que es un [int] que representa los flags.
    /// con la siguiente mascara:                                                                   
    /// 0x0001 -> global_table_spec                                                             
    /// 0x0002 -> has_more_pages                                                                
    /// 0x0004 -> no_metadata                                                   
    /// 0x0008 -> new_metadata                                                          
    ///
    /// # Errores
    /// Devuelve error si no_metadata y new_metadata estan activados al mismo tiempo.
    pub fn deserialize(body: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let flags = deserialization::int(body)?;
        let global_table_spec = flags & 0x0001 != 0x0000;
        let has_more_pages = flags & 0x0002 != 0x0000;
        let no_metadata = flags & 0x0004 != 0x0000;
        let new_metadata = flags & 0x0008 != 0x0000;

        if no_metadata && new_metadata {
            return Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid metadata flags",
            ));
        }

        Ok(MetadataFlags {
            global_table_spec,
            has_more_pages,
            no_metadata,
            new_metadata,
        })
    }

    /// Serializa un MetadataFlags a un vector de bytes, segun el layout de CQL.
    /// Que es un [int] que representa los flags.
    /// con la siguiente mascara:
    /// 0x0001 -> global_table_spec
    /// 0x0002 -> has_more_pages
    /// 0x0004 -> no_metadata
    /// 0x0008 -> new_metadata
    pub fn serialize(&self) -> Vec<u8> {
        let mut flags = 0;
        flags = if self.global_table_spec {
            flags | 0x0001
        } else {
            flags
        };
        flags = if self.has_more_pages {
            flags | 0x0002
        } else {
            flags
        };
        flags = if self.no_metadata {
            flags | 0x0004
        } else {
            flags
        };
        flags = if self.new_metadata {
            flags | 0x0008
        } else {
            flags
        };
        serialization::int(flags)
    }

    pub fn get_global_table_spec(&self) -> bool {
        self.global_table_spec
    }

    pub fn get_has_more_pages(&self) -> bool {
        self.has_more_pages
    }

    pub fn get_no_metadata(&self) -> bool {
        self.no_metadata
    }

    pub fn get_new_metadata(&self) -> bool {
        self.new_metadata
    }
}

// Setters
impl MetadataFlags {
    pub fn set_flag(mut self, flag: i32) -> Result<Self, ErrorBody> {
        self.global_table_spec = flag & 0x0001 != 0x0000;
        self.has_more_pages = flag & 0x0002 != 0x0000;
        self.no_metadata = flag & 0x0004 != 0x0000;
        self.new_metadata = flag & 0x0008 != 0x0000;

        if self.no_metadata && self.new_metadata {
            Err(ErrorBody::new(
                ErrorCode::Protocol,
                "Invalid metadata flags. Flags no_metada and metadata_changed cannot coexist",
            ))
        } else {
            Ok(self)
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_deserialize() {
        let expected = MetadataFlags {
            global_table_spec: true,
            has_more_pages: false,
            no_metadata: false,
            new_metadata: true,
        };
        let mut body = [0x00, 0x00, 0x00, 0x09].to_vec();
        assert_eq!(MetadataFlags::deserialize(&mut body).unwrap(), expected);
    }

    #[test]
    fn test_serialize() {
        let flags = MetadataFlags {
            global_table_spec: true,
            has_more_pages: false,
            no_metadata: false,
            new_metadata: true,
        };
        let expected = [0x00, 0x00, 0x00, 0x09].to_vec();
        assert_eq!(flags.serialize(), expected);
    }

    #[test]
    fn test_set_flag() {
        let flags = MetadataFlags::default();
        let expected = MetadataFlags {
            global_table_spec: true,
            has_more_pages: false,
            no_metadata: false,
            new_metadata: true,
        };
        assert_eq!(flags.set_flag(0x0009).unwrap(), expected);
    }

    #[test]
    fn test_set_flag_error() {
        let flags = MetadataFlags {
            global_table_spec: true,
            has_more_pages: false,
            no_metadata: false,
            new_metadata: true,
        };

        assert_eq!(flags.set_flag(0x000C).is_err(), true);
    }
}
