use crate::format::Format;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConversionError {
    #[error("Unsupported feature: {0}")]
    UnsupportedFeature(String),
    #[error("Unsupported input format: {0:?}")]
    UnsupportedInputFormat(Format),
    #[error("Unsupported output format: {0:?}")]
    UnsupportedOutputFormat(Format),
    #[error("Error reading input document: {0}")]
    ReadError(#[from] ReadError),
    #[error("Error writing output document: {0}")]
    WriteError(#[from] WriteError),
}

#[derive(Error, Debug)]
pub enum ReadError {
    #[error("Unsupported feature: {0}")]
    UnsupportedFeature(String),
    #[error("Could not open Document, possibly due to wrong document: {0}")]
    InvalidZip(#[from] zip::result::ZipError),
    #[error("Could not read Document, possibly due to corruption: {0}")]
    InvalidDocument(#[from] std::io::Error),
    #[error("Could not parse Document XML: {0}")]
    InvalidXml(#[from] quick_xml::Error),
}

#[derive(Error, Debug)]
pub enum WriteError {
    #[error("Unsupported feature: {0}")]
    UnsupportedFeature(String),
}
