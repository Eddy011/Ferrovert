use std::io::{Cursor, Read};

use quick_xml::events::Event;

use crate::error::ReadError;
use crate::model::{Block, Document, Inline, Style};
use crate::readers::Reader;

pub(crate) struct Docx;

impl Reader for Docx {
    fn read(&self, bytes: &[u8]) -> Result<Document, ReadError> {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
        let mut xml = String::new();
        archive
            .by_name("word/document.xml")?
            .read_to_string(&mut xml)?;
        parse_document_xml(&xml)
    }
}

fn parse_document_xml(xml: &str) -> Result<Document, ReadError> {
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut blocks = Vec::new();
    let mut paragraph: Option<Vec<Inline>> = None;
    let mut text: Option<String> = None;

    loop {
        match reader.read_event()? {
            Event::Start(e) => match e.name().as_ref() {
                "w:p" => paragraph = Some(Vec::new()),
                "w:t" => text = Some(String::new()),
                _ => {}
            },
            Event::Empty(e) if e.name().as_ref() == "w:p" => {
                blocks.push(Block::Paragraph(Vec::new()))
            }
            Event::End(e) => match e.name().as_ref() {
                "w:p" => {
                    if let Some(inlines) = paragraph.take() {
                        blocks.push(Block::Paragraph(inlines));
                    }
                }
                "w:t" => {
                    if let (Some(t), Some(inlines)) = (text.take(), paragraph.as_mut()) {
                        if !t.is_empty() {
                            inlines.push(Inline::Text {
                                text: t,
                                style: plain(),
                            });
                        }
                    }
                }
                _ => {}
            },
            Event::Text(e) => {
                if let Some(t) = text.as_mut() {
                    t.push_str(&e.xml10_content());
                }
            }
            Event::GeneralRef(e) => {
                if let Some(t) = text.as_mut() {
                    if let Some(c) = e.resolve_char_ref()? {
                        t.push(c);
                    } else if let Some(s) = quick_xml::escape::resolve_predefined_entity(&e) {
                        t.push_str(s);
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    Ok(Document { blocks })
}

fn plain() -> Style {
    Style {
        bold: false,
        italic: false,
        size: None,
        font: None,
    }
}
