use crate::error::ConversionError;
use crate::format::Format;

mod error;
pub mod format;
mod model;
mod readers;
mod registry;
mod writers;

pub fn convert(input: &[u8], from: Format, to: Format) -> Result<Vec<u8>, ConversionError> {
    let document = match registry::reader_for(from) {
        Ok(reader) => reader
            .read(input)
            .map_err(|e| ConversionError::ReadError(e))?,
        Err(e) => return Err(e),
    };
    let output: Vec<u8> = match registry::writer_for(to) {
        Ok(writer) => writer
            .write(&document)
            .map_err(|e| ConversionError::WriteError(e))?,
        Err(e) => return Err(e),
    };
    Ok(output)
}
