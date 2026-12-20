use crate::model::Document;

pub(crate) mod pdf;
pub(crate) mod debug;

pub trait Writer {
    fn write(&self, doc: &Document) -> Result<Vec<u8>, crate::error::WriteError>;
}
