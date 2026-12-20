use crate::model::Document;

pub(crate) mod docx;

pub trait Reader {
    fn read(&self, bytes: &[u8]) -> Result<Document, crate::error::ReadError>;
}
