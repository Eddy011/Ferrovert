use crate::format::Format;
use crate::format::Format::Docx;
use crate::readers::Reader;
use crate::writers::Writer;

pub(crate) fn reader_for(format: Format) -> Result<Box<dyn Reader>, crate::error::ConversionError> {
    match format {
        Docx => Ok(Box::new(crate::readers::docx::Docx)),
        _ => Err(crate::error::ConversionError::UnsupportedInputFormat(
            format,
        )),
    }
}

pub(crate) fn writer_for(format: Format) -> Result<Box<dyn Writer>, crate::error::ConversionError> {
    match format {
        Format::Debug => Ok(Box::new(crate::writers::debug::Debug)),
        Format::Pdf => Ok(Box::new(crate::writers::pdf::Pdf)),
        _ => Err(crate::error::ConversionError::UnsupportedOutputFormat(
            format,
        )),
    }
}
