use crate::format::Format;
use crate::format::Format::Docx;
use crate::readers::Reader;
use crate::writers::Writer;

pub(crate) fn reader_for(format: Format) -> Option<Box<dyn Reader>> {
    match format {
        Docx => Some(Box::new(crate::readers::docx::Docx)),
        _ => None,
    }
}

pub(crate) fn writer_for(format: Format) -> Option<Box<dyn Writer>> {
    match format {
        Format::Pdf => Some(Box::new(crate::writers::pdf::Pdf)),
        _ => None,
    }
}