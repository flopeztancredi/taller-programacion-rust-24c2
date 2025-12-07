use crate::errors::ErrorBody;
use crate::frame::body::result::metadata::prepared::MetadataPrepared;
use crate::frame::body::result::metadata::result::ResultMetadata;
use crate::frame::utils::{deserialization, serialization, types};
#[derive(Debug, Default, PartialEq)]
pub struct ResultPrepared {
    query_id: types::ShortBytes,
    metadata_id: types::ShortBytes,
    metadata: MetadataPrepared,
    result_metadata: ResultMetadata,
}

impl ResultPrepared {
    pub fn new() -> Self {
        ResultPrepared {
            query_id: None,
            metadata_id: None,
            metadata: MetadataPrepared::new(),
            result_metadata: ResultMetadata::new(),
        }
    }
    pub fn set_query_id(mut self, query_id: types::ShortBytes) -> Self {
        self.query_id = query_id;
        self
    }
    pub fn set_metadata_id(mut self, metadata_id: types::ShortBytes) -> Self {
        self.metadata_id = metadata_id;
        self
    }
    pub fn set_metadata(mut self, metadata: MetadataPrepared) -> Self {
        self.metadata = metadata;
        self
    }
    pub fn set_result_metadata(mut self, result_metadata: ResultMetadata) -> Self {
        self.result_metadata = result_metadata;
        self
    }

    pub fn get_query_id(&self) -> &types::ShortBytes {
        &self.query_id
    }
    pub fn get_metadata_id(&self) -> &types::ShortBytes {
        &self.metadata_id
    }
    pub fn get_metadata(&self) -> &MetadataPrepared {
        &self.metadata
    }
    pub fn get_result_metadata(&self) -> &ResultMetadata {
        &self.result_metadata
    }

    pub fn deserialize(body: &mut Vec<u8>) -> Result<Self, ErrorBody> {
        let query_id = deserialization::short_bytes(body)?;
        let metadata_id = deserialization::short_bytes(body)?;
        let metadata = MetadataPrepared::deserialize(body)?;
        let result_metadata = ResultMetadata::deserialize(body)?;
        Ok(ResultPrepared {
            query_id,
            metadata_id,
            metadata,
            result_metadata,
        })
    }

    pub fn serialize(&self) -> Result<Vec<u8>, ErrorBody> {
        let mut s = vec![];
        s.append(&mut serialization::short_bytes(&self.query_id)?);
        s.append(&mut serialization::short_bytes(&self.metadata_id)?);
        s.append(&mut self.metadata.serialize()?);
        s.append(&mut self.result_metadata.serialize()?);
        Ok(s)
    }
}

#[cfg(test)]
mod test {}
