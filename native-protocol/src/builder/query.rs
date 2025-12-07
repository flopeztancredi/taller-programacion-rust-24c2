use crate::builder::ConsistencyLvl;
use crate::errors::ErrorBody;
use crate::frame::body::Body;
use crate::frame::header::Header;
use crate::frame::{body, Frame};

pub struct QueryBuilder {
    header: Header,
    body: body::QueryBody,
}

impl QueryBuilder {
    pub fn new(header: Header) -> Self {
        QueryBuilder {
            header,
            body: Body::query(),
        }
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::Query(self.body))
    }

    pub fn set_query(mut self, query: &str) -> Result<Self, ErrorBody> {
        self.body = self.body.set_query(query);
        Ok(self)
    }

    pub fn set_consistency(mut self, consistency: ConsistencyLvl) -> Result<Self, ErrorBody> {
        self.body = self.body.set_consistency(consistency);
        Ok(self)
    }

    pub fn set_values(mut self, values: Vec<String>) -> Result<Self, ErrorBody> {
        self.body = self.body.set_values(values);
        self.body = self.body.set_flag(0x01)?;
        Ok(self)
    }

    pub fn set_skip_metadata(mut self) -> Result<Self, ErrorBody> {
        self.body = self.body.set_flag(0x02)?;
        Ok(self)
    }

    pub fn set_page_size(mut self, page_size: i32) -> Result<Self, ErrorBody> {
        self.body = self.body.set_result_page_size(page_size);
        self.body = self.body.set_flag(0x04)?;
        Ok(self)
    }

    pub fn set_paging_state(mut self, paging_state: Vec<u8>) -> Result<Self, ErrorBody> {
        self.body = self.body.set_paging_state(paging_state);
        self.body = self.body.set_flag(0x08)?;
        Ok(self)
    }

    pub fn set_serial_consistency(
        mut self,
        consistency: ConsistencyLvl,
    ) -> Result<Self, ErrorBody> {
        self.body = self.body.set_serial_consistency(consistency)?;
        self.body = self.body.set_flag(0x10)?;
        Ok(self)
    }

    pub fn set_timestamp(mut self, timestamp: i64) -> Result<Self, ErrorBody> {
        self.body = self.body.set_timestamp(timestamp);
        self.body = self.body.set_flag(0x20)?;
        Ok(self)
    }

    pub fn set_name_values(
        mut self,
        name: Vec<String>,
        values: Vec<String>,
    ) -> Result<Self, ErrorBody> {
        self.body = self.body.set_name_values(name, values)?;
        self.body = self.body.set_flag(0x40)?;
        Ok(self)
    }

    pub fn set_keyspace(mut self, keyspace: &str) -> Result<Self, ErrorBody> {
        self.body = self.body.set_keyspace(keyspace);
        self.body = self.body.set_flag(0x80)?;
        Ok(self)
    }

    pub fn set_now_in_seconds(mut self, now_in_seconds: i32) -> Result<Self, ErrorBody> {
        self.body = self.body.set_now_in_seconds(now_in_seconds);
        self.body = self.body.set_flag(0x100)?;
        Ok(self)
    }
}
