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

/// Tracks what kind of `<div>` we're inside
enum DivKind {
    FlexContainer,
    Column,
    Plain,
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
    // HTML div column tracking
    div_stack: Vec<DivKind>,
    column_buffer: Vec<Block>,
    pending_columns: Vec<Vec<Block>>,
    // Inline HTML style tracking
    inline_html_stack: Vec<String>,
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
            div_stack: Vec::new(),
            column_buffer: Vec::new(),
            pending_columns: Vec::new(),
            inline_html_stack: Vec::new(),
        }
    }

    /// Route a completed block to the correct destination.
    fn push_block(&mut self, block: Block) {
        if self.in_blockquote {
            self.blockquote_blocks.push(block);
        } else if self.div_stack.iter().any(|d| matches!(d, DivKind::Column)) {
            self.column_buffer.push(block);
        } else {
            self.blocks.push(block);
        }
    }

    /// Merge markdown-level style flags with any open inline HTML tags.
    fn effective_style(&self) -> InlineStyle {
        InlineStyle {
            emphasis: self.in_emphasis
                || self.inline_html_stack.iter().any(|t| t == "i" || t == "em"),
            strong: self.in_strong
                || self.inline_html_stack.iter().any(|t| t == "b" || t == "strong"),
            code: self.in_code
                || self.inline_html_stack.iter().any(|t| t == "code"),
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
                    Tag::Item => {}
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
                        self.push_block(Block::Heading {
                            level: self.heading_level,
                            content: inlines,
                        });
                        self.in_heading = false;
                    }
                    TagEnd::Paragraph => {
                        let inlines = std::mem::take(&mut self.current_paragraph);
                        if !inlines.is_empty() {
                            self.push_block(Block::Paragraph(inlines));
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
                        self.push_block(Block::CodeBlock { language, code });
                    }
                    TagEnd::List(_) => {
                        let items = std::mem::take(&mut self.current_list_items);
                        if !items.is_empty() {
                            self.push_block(Block::List {
                                ordered: self.in_ordered_list,
                                items,
                            });
                        }
                    }
                    TagEnd::Item => {
                        let inlines = std::mem::take(&mut self.current_paragraph);
                        if !inlines.is_empty() {
                            self.current_list_items.push(vec![Block::Paragraph(inlines)]);
                        }
                    }
                    TagEnd::BlockQuote(_) => {
                        let blocks = std::mem::take(&mut self.blockquote_blocks);
                        self.in_blockquote = false; // must be before push_block
                        if !blocks.is_empty() {
                            self.push_block(Block::Blockquote(blocks));
                        }
                    }
                    TagEnd::Table => {
                        let headers = std::mem::take(&mut self.table_headers);
                        let rows = std::mem::take(&mut self.table_rows);
                        if !headers.is_empty() {
                            self.push_block(Block::Table { headers, rows });
                        }
                        self.in_table = false;
                    }
                    TagEnd::TableHead => {
                        // pulldown-cmark puts header cells directly inside TableHead
                        // (no TableRow wrapper), so flush current_table_row here.
                        let row = std::mem::take(&mut self.current_table_row);
                        if !row.is_empty() {
                            self.table_headers = row;
                        }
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
                        self.current_code_block.push_str(&text);
                    } else if self.current_image_url.is_some() {
                        self.current_image_alt.push_str(&text);
                    } else {
                        let style = self.effective_style();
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
                    self.push_block(Block::HorizontalRule);
                }
                Html(html) => {
                    let s = html.trim();
                    // <br> anywhere in a block context
                    if is_br_tag(s) {
                        self.current_paragraph.push(Inline::Break);
                    } else if s.starts_with("</div") || s.starts_with("</DIV") {
                        match self.div_stack.pop() {
                            Some(DivKind::Column) => {
                                let col = std::mem::take(&mut self.column_buffer);
                                self.pending_columns.push(col);
                            }
                            Some(DivKind::FlexContainer) => {
                                let cols = std::mem::take(&mut self.pending_columns);
                                if !cols.is_empty() {
                                    self.push_block(Block::Columns { columns: cols });
                                }
                            }
                            _ => {}
                        }
                    } else if s.starts_with("<div") || s.starts_with("<DIV") {
                        if html_style_has_flex(s) {
                            self.div_stack.push(DivKind::FlexContainer);
                            self.pending_columns.clear();
                        } else if self.div_stack.iter().rev().any(|d| matches!(d, DivKind::FlexContainer)) {
                            self.div_stack.push(DivKind::Column);
                            self.column_buffer.clear();
                        } else {
                            self.div_stack.push(DivKind::Plain);
                        }
                    }
                    // All other HTML block tags are silently ignored
                }
                InlineHtml(html) => {
                    let s = html.trim();
                    if is_br_tag(s) {
                        self.current_paragraph.push(Inline::Break);
                    } else if s.starts_with("</") {
                        // Closing inline tag — pop from stack
                        let name = s
                            .trim_start_matches("</")
                            .trim_end_matches('>')
                            .trim()
                            .to_lowercase();
                        if let Some(pos) = self.inline_html_stack.iter().rposition(|t| t == &name) {
                            self.inline_html_stack.remove(pos);
                        }
                    } else if s.starts_with('<') && !s.starts_with("<!--") {
                        // Opening inline tag
                        let inner = s
                            .trim_start_matches('<')
                            .trim_end_matches('>')
                            .trim_end_matches('/');
                        let name = inner
                            .split_whitespace()
                            .next()
                            .unwrap_or("")
                            .to_lowercase();
                        if matches!(name.as_str(), "b" | "strong" | "i" | "em" | "code") {
                            self.inline_html_stack.push(name);
                        }
                        // <u>, <s>, <del>, <sup>, <sub>, <mark> etc. — not supported
                    }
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

/// Returns true for `<br>`, `<br/>`, `<br />` (case-insensitive).
fn is_br_tag(s: &str) -> bool {
    let lower = s.to_lowercase();
    lower == "<br>" || lower == "<br/>" || lower == "<br />"
}

/// Returns true if the `<div>` tag's style indicates a flex/grid column container.
fn html_style_has_flex(tag: &str) -> bool {
    if let Some(p) = tag.find("style=") {
        let rest = &tag[p + 6..];
        let q = rest.chars().next().unwrap_or('"');
        if let Some(end) = rest[1..].find(q) {
            let style = &rest[1..=end];
            return style.contains("display:flex")
                || style.contains("display: flex")
                || style.contains("display:grid")
                || style.contains("display: grid")
                || style.contains("column-count");
        }
    }
    false
}
