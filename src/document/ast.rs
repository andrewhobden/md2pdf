/// Document represents the complete AST of a markdown document
#[derive(Debug, Clone)]
pub struct Document {
    pub blocks: Vec<Block>,
}

/// Block-level elements
#[derive(Debug, Clone)]
pub enum Block {
    Heading {
        level: u8,
        content: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    List {
        ordered: bool,
        items: Vec<Vec<Block>>,
    },
    CodeBlock {
        language: Option<String>,
        code: String,
    },
    Blockquote(Vec<Block>),
    Table {
        headers: Vec<Vec<Inline>>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    HorizontalRule,
    Image {
        url: String,
        alt: String,
    },
    Columns {
        columns: Vec<Vec<Block>>,
    },
}

/// Inline-level elements
#[derive(Debug, Clone)]
pub enum Inline {
    Text {
        content: String,
        style: InlineStyle,
    },
    Code(String),
    Link {
        url: String,
        title: Option<String>,
        text: Vec<Inline>,
    },
    Image {
        url: String,
        alt: String,
    },
    Break,
}

/// Inline text styling
#[derive(Debug, Clone, Copy, Default)]
pub struct InlineStyle {
    pub emphasis: bool,  // italic
    pub strong: bool,    // bold
    pub code: bool,      // monospace
}
