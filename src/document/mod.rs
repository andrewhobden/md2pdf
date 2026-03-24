mod ast;
#[cfg(test)]
mod tests;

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
    current_code_block: String,
    code_block_language: Option<String>,
    current_list_items: Vec<Vec<Block>>,
    in_ordered_list: bool,
    blockquote_blocks: Vec<Block>,
    in_blockquote: bool,
    table_headers: Vec<Vec<Inline>>,
    table_rows: Vec<Vec<Vec<Inline>>>,
    current_table_row: Vec<Vec<Inline>>,
    in_table: bool,
    in_table_head: bool,
    current_image_url: Option<String>,
    current_image_alt: String,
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
            current_code_block: String::new(),
            code_block_language: None,
            current_list_items: Vec::new(),
            in_ordered_list: false,
            blockquote_blocks: Vec::new(),
            in_blockquote: false,
            table_headers: Vec::new(),
            table_rows: Vec::new(),
            current_table_row: Vec::new(),
            in_table: false,
            in_table_head: false,
            current_image_url: None,
            current_image_alt: String::new(),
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
                    Tag::CodeBlock(kind) => {
                        self.current_code_block.clear();
                        self.code_block_language = match kind {
                            pulldown_cmark::CodeBlockKind::Fenced(lang) => {
                                Some(lang.to_string())
                            }
                            pulldown_cmark::CodeBlockKind::Indented => None,
                        };
                    }
                    Tag::List(first_item) => {
                        self.current_list_items.clear();
                        self.in_ordered_list = first_item.is_some();
                    }
                    Tag::Item => {
                        // Start a new list item
                    }
                    Tag::BlockQuote { .. } => {
                        self.blockquote_blocks.clear();
                        self.in_blockquote = true;
                    }
                    Tag::Table(_) => {
                        self.table_headers.clear();
                        self.table_rows.clear();
                        self.in_table = true;
                    }
                    Tag::TableHead => {
                        self.in_table_head = true;
                    }
                    Tag::TableRow => {
                        self.current_table_row.clear();
                    }
                    Tag::TableCell => {
                        self.current_paragraph.clear();
                    }
                    Tag::Image { dest_url, .. } => {
                        self.current_image_url = Some(dest_url.to_string());
                        self.current_image_alt.clear();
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
                            if self.in_blockquote {
                                self.blockquote_blocks.push(Block::Paragraph(inlines));
                            } else {
                                self.blocks.push(Block::Paragraph(inlines));
                            }
                        }
                    }
                    TagEnd::Emphasis => {
                        self.in_emphasis = false;
                    }
                    TagEnd::Strong => {
                        self.in_strong = false;
                    }
                    TagEnd::CodeBlock => {
                        let code = std::mem::take(&mut self.current_code_block);
                        let language = self.code_block_language.take();
                        self.blocks.push(Block::CodeBlock { language, code });
                    }
                    TagEnd::List(_) => {
                        let items = std::mem::take(&mut self.current_list_items);
                        if !items.is_empty() {
                            self.blocks.push(Block::List {
                                ordered: self.in_ordered_list,
                                items,
                            });
                        }
                    }
                    TagEnd::Item => {
                        // For simplicity, treat each list item as a paragraph
                        let inlines = std::mem::take(&mut self.current_paragraph);
                        if !inlines.is_empty() {
                            self.current_list_items.push(vec![Block::Paragraph(inlines)]);
                        }
                    }
                    TagEnd::BlockQuote(_) => {
                        let blocks = std::mem::take(&mut self.blockquote_blocks);
                        if !blocks.is_empty() {
                            self.blocks.push(Block::Blockquote(blocks));
                        }
                        self.in_blockquote = false;
                    }
                    TagEnd::Table => {
                        let headers = std::mem::take(&mut self.table_headers);
                        let rows = std::mem::take(&mut self.table_rows);
                        if !headers.is_empty() {
                            self.blocks.push(Block::Table { headers, rows });
                        }
                        self.in_table = false;
                    }
                    TagEnd::TableHead => {
                        self.in_table_head = false;
                    }
                    TagEnd::TableRow => {
                        let row = std::mem::take(&mut self.current_table_row);
                        if !row.is_empty() {
                            if self.in_table_head {
                                self.table_headers = row;
                            } else {
                                self.table_rows.push(row);
                            }
                        }
                    }
                    TagEnd::TableCell => {
                        let cell = std::mem::take(&mut self.current_paragraph);
                        if !cell.is_empty() {
                            self.current_table_row.push(cell);
                        } else {
                            // Empty cell
                            self.current_table_row.push(Vec::new());
                        }
                    }
                    TagEnd::Image => {
                        if let Some(url) = self.current_image_url.take() {
                            let alt = std::mem::take(&mut self.current_image_alt);
                            self.current_paragraph.push(Inline::Image { url, alt });
                        }
                    }
                    _ => {}
                },
                Text(text) => {
                    if !self.current_code_block.is_empty() || self.code_block_language.is_some() {
                        // Accumulate code block content
                        self.current_code_block.push_str(&text);
                    } else if self.current_image_url.is_some() {
                        // Accumulate image alt text
                        self.current_image_alt.push_str(&text);
                    } else {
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
                }
                Code(code) => {
                    self.current_paragraph.push(Inline::Code(code.to_string()));
                }
                SoftBreak | HardBreak => {
                    self.current_paragraph.push(Inline::Break);
                }
                Rule => {
                    self.blocks.push(Block::HorizontalRule);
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
