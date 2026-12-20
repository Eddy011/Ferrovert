#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Docx,
    Pdf,
    Png,
    Jpeg,
    Txt,
    Markdown,
    Debug,
}

pub fn detect(bytes: &[u8]) -> Option<Format> {
    todo!("Implement format detection based on file signature or content");
}
