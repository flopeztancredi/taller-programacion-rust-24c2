use crate::frame::body::query::QueryBody;
use crate::frame::utils::types::ConsistencyLvl;
use crate::frame::{body::Body, header::Header, Frame};

/// Adaptador para el cuerpo de una consulta.
///
/// Provee métodos para obtener información del cuerpo de una consulta.
#[derive(Debug)]
pub struct QueryAdapter {
    header: Header,
    body: QueryBody,
}

impl QueryAdapter {
    pub fn new(header: Header, body: QueryBody) -> Self {
        QueryAdapter { header, body }
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::Query(self.body))
    }

    pub fn get_query(&self) -> String {
        self.body.get_query().to_string()
    }

    pub fn get_consistency(&self) -> &ConsistencyLvl {
        self.body.get_consistency()
    }

    pub fn get_timestamp(&self) -> i64 {
        self.body.get_timestamp().unwrap_or(0)
    }

    pub fn set_keyspace(mut self, keyspace: &str) -> Self {
        self.body = self.body.set_keyspace(keyspace);
        self
    }

    pub fn set_timestamp(mut self, timestamp: i64) -> Self {
        self.body = self.body.set_timestamp(timestamp);
        self
    }

    pub fn get_w_keyspace(&self) -> bool {
        self.body.get_w_keyspace()
    }

    pub fn get_keyspace(&self) -> &Option<String> {
        self.body.get_keyspace()
    }
}
