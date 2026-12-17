use crate::error::ConversionError;
use crate::format::Format;

mod error;
mod format;
mod model;
mod readers;
mod registry;
mod writers;

pub fn convert(input: &[u8], from: Option<Format>, to: Format) -> Result<Vec<u8>, ConversionError> {
    todo!("Implement conversion logic based on input format and desired output format");
}
