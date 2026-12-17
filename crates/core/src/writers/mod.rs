use crate::model::Document;

pub(crate) mod pdf;

pub trait Writer {
    fn write(&self, doc: &Document) -> Result<(), crate::error::ReadError>;
}
