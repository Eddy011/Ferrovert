pub struct Document {
    pub blocks: Vec<Block>,
}

pub enum Block {
    Paragraph(Vec<Inline>),
}

pub enum Inline {
    Text { text: String, style: Style },
    LineBreak,
}

pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub size: Option<f32>,
    pub font: Option<String>,
}
