#[derive(Debug,)]
pub struct Document {
    pub blocks: Vec<Block>,
}
#[derive(Debug)]
pub enum Block {
    Paragraph(Vec<Inline>),
    /// Temp
    Heading(),
}
#[derive(Debug)]
pub enum Inline {
    Text { text: String, style: Style },
    LineBreak,
}
#[derive(Debug)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub size: Option<f32>,
    pub font: Option<String>,
}
