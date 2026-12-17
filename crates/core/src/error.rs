use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConversionError {}

#[derive(Error, Debug)]
pub enum ReadError {
    #[error("Could not open Document, possibly due to wrong document: {0}")]
    InvalidZip(#[from] zip::result::ZipError),
    #[error("Could not read Document, possibly due to corruption: {0}")]
    InvalidDocument(#[from] std::io::Error),
    #[error("Could not parse Document XML: {0}")]
    InvalidXml(#[from] quick_xml::Error),
}
