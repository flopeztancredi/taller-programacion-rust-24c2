use crate::builder::{CQLValue, ResultKind};
use crate::errors::ErrorBody;
use crate::frame::body::result::metadata::ColumnSpec;
use crate::frame::body::result::ResultBody;
use crate::frame::{body::Body, header::Header, Frame};

/// Adaptador para el cuerpo de un resultado.
///
/// Provee métodos para obtener información del cuerpo de un resultado.
#[derive(Debug)]
pub struct ResultAdapter {
    header: Header,
    body: ResultBody,
}

impl ResultAdapter {
    pub fn new(header: Header, body: ResultBody) -> Self {
        ResultAdapter { header, body }
    }

    pub fn build(self) -> Frame {
        Frame::new(self.header, Body::Result(self.body))
    }

    pub fn get_rows(&self) -> Result<Vec<Vec<CQLValue>>, ErrorBody> {
        self.body.get_rows()
    }

    pub fn get_columns(&self) -> Result<&Vec<ColumnSpec>, ErrorBody> {
        self.body.get_columns()
    }

    pub fn kind(&self) -> ResultKind {
        match self.body {
            ResultBody::Void => ResultKind::Void,
            ResultBody::Rows(_) => ResultKind::Rows,
            ResultBody::Prepared(_) => ResultKind::Prepared,
            ResultBody::SchemaChange(_) => ResultKind::SchemaChange,
            ResultBody::SetKeyspace(_) => ResultKind::SetKeyspace,
        }
    }
}
