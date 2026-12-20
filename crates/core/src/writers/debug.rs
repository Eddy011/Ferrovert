use crate::writers::Writer;

pub struct Debug;

impl Writer for Debug {
    fn write(&self, doc: &crate::model::Document) -> Result<Vec<u8>, crate::error::WriteError> {
        Ok(format!("{:?}", doc).into_bytes().to_vec())
    }
}
