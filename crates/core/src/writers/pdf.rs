use crate::writers::Writer;

pub struct Pdf;

impl Writer for Pdf {
    fn write(&self, doc: &crate::model::Document) -> Result<Vec<u8>, crate::error::WriteError> {
        // Implement the logic to write a Document struct into a PDF file
        todo!("Implement PDF writing logic");
    }
}
