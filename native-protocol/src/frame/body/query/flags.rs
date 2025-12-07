use crate::errors::ErrorBody;
use crate::frame::utils::{deserialization, serialization};

#[derive(Debug, PartialEq, Default)]
pub struct QueryFlags {
    pub values: bool,
    pub skip_metadata: bool,
    pub page_size: bool,
    pub with_paging_state: bool,
    pub w_serial_consistency: bool,
    pub w_default_timestamp: bool,
    pub w_name_values: bool,
    pub w_keyspace: bool,
    pub w_now_in_seconds: bool,
}

impl QueryFlags {
    /// Deserializa las flags de un `i32` y las convierte en un QueryFlags segun la mascara de bits:                                
    /// values:                 0x0001                                                                                           
    /// skip_metadata:          0x0002                                                                                          
    /// page_size:              0x0004                                                                                                          
    /// with_paging_state:      0x0008                                                                                          
    /// w_serial_consistency:   0x0010                                                                                                  
    /// w_default_timestamp:    0x0020                                                                                                  
    /// w_name_values:          0x0040                                                                                              
    /// w_keyspace:             0x0080                                                                                                      
    /// w_now_in_seconds:       0x0100                                                                                                          
    pub fn deserialize(buf: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let flags = deserialization::int(buf)?;
        Ok(QueryFlags {
            values: flags & 0x0001 != 0,
            skip_metadata: flags & 0x0002 != 0,
            page_size: flags & 0x0004 != 0,
            with_paging_state: flags & 0x0008 != 0,
            w_serial_consistency: flags & 0x0010 != 0,
            w_default_timestamp: flags & 0x0020 != 0,
            w_name_values: flags & 0x0040 != 0,
            w_keyspace: flags & 0x0080 != 0,
            w_now_in_seconds: flags & 0x0100 != 0,
        })
    }

    /// Serializa las flags de un QueryFlags en un [int] segun la mascara de bits:                                            
    /// values:                 0x0001                                                                                               
    /// skip_metadata:          0x0002                                                                                              
    /// page_size:              0x0004                                                                                                  
    /// with_paging_state:      0x0008                                                                                                      
    /// w_serial_consistency:   0x0010                                                                                                          
    /// w_default_timestamp:    0x0020                                                                                          
    /// w_name_values:          0x0040                                                                                          
    /// w_keyspace:             0x0080                                                                                              
    /// w_now_in_seconds:       0x0100                                                                                                  
    pub fn serialize(&self) -> Vec<u8> {
        let mut flags = 0;
        flags = if self.values { flags | 0x01 } else { flags };
        flags = if self.skip_metadata {
            flags | 0x02
        } else {
            flags
        };
        flags = if self.page_size { flags | 0x04 } else { flags };
        flags = if self.with_paging_state {
            flags | 0x08
        } else {
            flags
        };
        flags = if self.w_serial_consistency {
            flags | 0x10
        } else {
            flags
        };
        flags = if self.w_default_timestamp {
            flags | 0x20
        } else {
            flags
        };
        flags = if self.w_name_values {
            flags | 0x40
        } else {
            flags
        };
        flags = if self.w_keyspace { flags | 0x80 } else { flags };
        flags = if self.w_now_in_seconds {
            flags | 0x100
        } else {
            flags
        };
        serialization::int(flags)
    }

    pub fn set_flag(&mut self, flag: i32, value: bool) {
        match flag {
            0x0001 => self.values = value,
            0x0002 => self.skip_metadata = value,
            0x0004 => self.page_size = value,
            0x0008 => self.with_paging_state = value,
            0x0010 => self.w_serial_consistency = value,
            0x0020 => self.w_default_timestamp = value,
            0x0040 => self.w_name_values = value,
            0x0080 => self.w_keyspace = value,
            0x0100 => self.w_now_in_seconds = value,
            _ => (),
        }
    }
}

impl From<i32> for QueryFlags {
    fn from(flags: i32) -> Self {
        Self {
            values: flags & 0x0001 != 0,
            skip_metadata: flags & 0x0002 != 0,
            page_size: flags & 0x0004 != 0,
            with_paging_state: flags & 0x0008 != 0,
            w_serial_consistency: flags & 0x0010 != 0,
            w_default_timestamp: flags & 0x0020 != 0,
            w_name_values: flags & 0x0040 != 0,
            w_keyspace: flags & 0x0080 != 0,
            w_now_in_seconds: flags & 0x0100 != 0,
        }
    }
}
