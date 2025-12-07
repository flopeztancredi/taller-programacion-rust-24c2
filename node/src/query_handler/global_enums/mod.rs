pub mod columns;
pub mod command;
pub mod consistency;
pub mod coordinator;
pub mod errors;
pub mod loop_enum;

pub(crate) const PAR: bool = true;
pub(crate) const LITERAL: bool = true;
pub(crate) const SUPERUSER: bool = true;

pub struct Keyspace {
    pub name: String,
    pub rf: i32,
}

impl Clone for Keyspace {
    fn clone(&self) -> Self {
        Keyspace {
            name: self.name.to_string(),
            rf: self.rf,
        }
    }
}

impl Keyspace {
    pub fn new(name: String, rf: i32) -> Self {
        Keyspace { name, rf }
    }

    pub fn get_name(&self) -> String {
        self.name.to_string()
    }

    pub fn get_rf(&self) -> i32 {
        self.rf
    }
}
