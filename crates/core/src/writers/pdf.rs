use crate::writers::Writer;
use printpdf::*;
use crate::model::*;
use skrifa::*;
pub struct Pdf;
/// only one page is supported for now!
/// TODO: Imlement line breaks
impl Writer for Pdf {
    fn write(&self, doc: &crate::model::Document) -> Result<Vec<u8>, crate::error::WriteError> {
        let mut document = PdfDocument::new("Converted Document");
        let margin_left_right = Mm(25.0);
        let margin_top_bottom = Mm(25.0);
        let mut pages:Vec<PdfPage> = Vec::new();
        let mut page_ops: Vec<Op> = Vec::new();
        for thing in doc.blocks.iter() {
            let mut operation: Vec<Op> = match thing {
                Block::Paragraph(block) => {
                    let mut var : Vec<Op> = Vec::new();
                    var.push(Op::StartTextSection);
                    //TODO:  implement styles and fonts loading currently only supports Helvetica 18pt
                    var.push(    Op::SetFont {
                        font: PdfFontHandle::Builtin(BuiltinFont::Helvetica),
                        size: Pt(18.0),
                    });
                    var.push(Op::SetTextCursor { pos: Point::new(margin_left_right, Mm(258.0)) });
                    for inline in block.iter() {
                        match inline {
                            Inline::Text {text, style} => {
                                let mut text_ops = write_long_text(text.clone(), BuiltinFont::Helvetica.font(), Pt(18.0), Mm(210.0), Mm(258.0), margin_left_right);
                                var.append(&mut text_ops);
                            }
                            Inline::LineBreak => {

                            }
                            _ => {
                                return Err(crate::error::WriteError::UnsupportedFeature(
                                    "PDF writer is not yet implemented".to_string(),
                                ));
                            }
                        }

                    }
                    var
                }
                Block::Heading() => {
                    return Err(crate::error::WriteError::UnsupportedFeature(
                        "PDF writer is not yet implemented".to_string(),
                    ));
                }
                _ => unreachable!()
            };
            page_ops.append(operation.as_mut());
        }

        let page = PdfPage::new(Mm(210.0), Mm(297.0), page_ops);

        pages.push(page);

        let mut warnings = Vec::new();

        let bytes: Vec<u8> = document
            .with_pages(pages)
            .save(&PdfSaveOptions::default(), &mut warnings);

        return Ok(bytes);

        return Err(crate::error::WriteError::UnsupportedFeature(
            "PDF writer is not yet implemented".to_string(),
        ));
    }
}


fn write_long_text(string: String, font: Font,size: Pt, size_x: Mm, size_y: Mm, margin_sides:Mm) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let mut current_line = String::new();
    let mut current_line_lenght = 0;

    ops
}