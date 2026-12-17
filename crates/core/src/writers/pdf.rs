use crate::writers::Writer;

pub struct Pdf;


impl Writer for Pdf {
    fn write(&self, doc: &crate::model::Document) -> Result<(), crate::error::ReadError> {
        // Implement the logic to write a Document struct into a PDF file
        todo!("Implement PDF writing logic");
    }
}
