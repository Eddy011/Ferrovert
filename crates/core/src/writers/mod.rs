use crate::model::Document;

mod pdf;

pub trait Writer {
    fn write(&self, doc: &Document) -> Result<(), crate::error::ReadError>;
}
