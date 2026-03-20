mod ast;

pub use ast::*;

use pulldown_cmark::Event;

/// Build document AST from markdown events
pub fn build_document(events: Vec<Event>) -> Document {
    let mut builder = DocumentBuilder::new();
    builder.process_events(events);
    builder.build()
}

struct DocumentBuilder {
    blocks: Vec<Block>,
    current_paragraph: Vec<Inline>,
    in_heading: bool,
    heading_level: u8,
    in_emphasis: bool,
    in_strong: bool,
    in_code: bool,
}

impl DocumentBuilder {
    fn new() -> Self {
        Self {
            blocks: Vec::new(),
            current_paragraph: Vec::new(),
            in_heading: false,
            heading_level: 1,
            in_emphasis: false,
            in_strong: false,
            in_code: false,
        }
    }

    fn process_events(&mut self, events: Vec<Event>) {
        use pulldown_cmark::{Event::*, Tag, TagEnd};

        for event in events {
            match event {
                Start(tag) => match tag {
                    Tag::Heading { level, .. } => {
                        self.in_heading = true;
                        self.heading_level = level as u8;
                    }
                    Tag::Paragraph => {
                        self.current_paragraph.clear();
                    }
                    Tag::Emphasis => {
                        self.in_emphasis = true;
                    }
                    Tag::Strong => {
                        self.in_strong = true;
                    }
                    Tag::CodeBlock(_) => {
                        // Handle code blocks
                    }
                    _ => {}
                },
                End(tag_end) => match tag_end {
                    TagEnd::Heading(_) => {
                        let inlines = std::mem::take(&mut self.current_paragraph);
                        self.blocks.push(Block::Heading {
                            level: self.heading_level,
                            content: inlines,
                        });
                        self.in_heading = false;
                    }
                    TagEnd::Paragraph => {
                        let inlines = std::mem::take(&mut self.current_paragraph);
                        if !inlines.is_empty() {
                            self.blocks.push(Block::Paragraph(inlines));
                        }
                    }
                    TagEnd::Emphasis => {
                        self.in_emphasis = false;
                    }
                    TagEnd::Strong => {
                        self.in_strong = false;
                    }
                    _ => {}
                },
                Text(text) => {
                    let style = InlineStyle {
                        emphasis: self.in_emphasis,
                        strong: self.in_strong,
                        code: self.in_code,
                    };
                    self.current_paragraph.push(Inline::Text {
                        content: text.to_string(),
                        style,
                    });
                }
                Code(code) => {
                    self.current_paragraph.push(Inline::Code(code.to_string()));
                }
                SoftBreak | HardBreak => {
                    self.current_paragraph.push(Inline::Break);
                }
                _ => {}
            }
        }
    }

    fn build(self) -> Document {
        Document {
            blocks: self.blocks,
        }
    }
}
