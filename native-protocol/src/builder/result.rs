use crate::builder::{CQLType, CQLValue, ResultKind};
use crate::errors::ErrorBody;
use crate::frame::body::Body;
use crate::frame::header::Header;
use crate::frame::{body, Frame};

pub struct ResultBuilder {
    header: Header,
    body: body::ResultBody,
}

impl ResultBuilder {
    pub fn new(header: Header, kind: ResultKind) -> Self {
        ResultBuilder {
            header,
            body: Body::result(kind),
        }
    }

    pub fn from(header: Header, body: body::ResultBody) -> Self {
        ResultBuilder { header, body }
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::Result(self.body))
    }

    pub fn set_global_table_spec(mut self, keyspace: &str, table: &str) -> Result<Self, ErrorBody> {
        self.body = self.body.set_global_table_spec(keyspace, table)?;
        self.body = self.body.set_flag(0x01)?;
        Ok(self)
    }

    pub fn set_paging_state(mut self, paging_state: Vec<u8>) -> Result<Self, ErrorBody> {
        self.body = self.body.set_paging_state(paging_state)?;
        self.body = self.body.set_flag(0x02)?;
        Ok(self)
    }

    pub fn set_result_no_metadata(mut self) -> Result<Self, ErrorBody> {
        self.body = self.body.set_flag(0x04)?;
        Ok(self)
    }

    pub fn set_new_metadata(mut self, new_metadata_id: i32) -> Result<Self, ErrorBody> {
        self.body = self.body.set_new_metadata(new_metadata_id)?;
        self.body = self.body.set_flag(0x08)?;
        Ok(self)
    }

    pub fn add_col(
        mut self,
        name: &str,
        cql_type: CQLType,
        keyspace: Option<&str>,
        table: Option<&str>,
    ) -> Result<Self, ErrorBody> {
        self.body = self.body.add_col(name, cql_type, keyspace, table)?;
        Ok(self)
    }

    pub fn add_row(mut self, values: Vec<CQLValue>) -> Result<Self, ErrorBody> {
        self.body = self.body.add_row(values)?;
        Ok(self)
    }

    pub fn add_rows(mut self, rows: Vec<Vec<CQLValue>>) -> Result<Self, ErrorBody> {
        self.body = self.body.add_rows(rows)?;
        Ok(self)
    }

    pub fn set_keyspace(mut self, keyspace: &str) -> Result<Self, ErrorBody> {
        self.body = self.body.set_keyspace(keyspace)?;
        Ok(self)
    }

    pub fn set_schema_change(
        mut self,
        change: &str,
        target: &str,
        option: Vec<String>,
    ) -> Result<Self, ErrorBody> {
        self.body = self.body.set_schema_change(change, target, option)?;
        Ok(self)
    }
}
