mod geometry;
#[cfg(test)]
mod tests;

pub use geometry::*;

use crate::document::Document;
use crate::fonts::FontMetrics;

/// Layout configuration
#[derive(Debug, Clone)]
pub struct LayoutConfig {
    pub page_width: f32,
    pub page_height: f32,
    pub margin_top: f32,
    pub margin_bottom: f32,
    pub margin_left: f32,
    pub margin_right: f32,
    pub line_height: f32,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        // A4 page size in points (72 points per inch)
        Self {
            page_width: 595.0,   // 8.27 inches
            page_height: 842.0,  // 11.69 inches
            margin_top: 72.0,    // 1 inch
            margin_bottom: 72.0,
            margin_left: 72.0,
            margin_right: 72.0,
            line_height: 1.2,
        }
    }
}

impl LayoutConfig {
    pub fn content_width(&self) -> f32 {
        self.page_width - self.margin_left - self.margin_right
    }

    pub fn content_height(&self) -> f32 {
        self.page_height - self.margin_top - self.margin_bottom
    }
}

/// A positioned element on a page
#[derive(Debug, Clone)]
pub struct LayoutElement {
    pub rect: Rect,
    pub element_type: LayoutElementType,
}

#[derive(Debug, Clone)]
pub enum LayoutElementType {
    Text {
        content: String,
        font_size: f32,
        bold: bool,
        italic: bool,
        monospace: bool,
    },
    TextRun(Vec<StyledText>),
    HorizontalRule,
    Image {
        path: String,
        alt: String,
    },
}

#[derive(Debug, Clone)]
pub struct StyledText {
    pub content: String,
    pub font_size: f32,
    pub bold: bool,
    pub italic: bool,
    pub monospace: bool,
}

/// Result of laying out a document
#[derive(Debug)]
pub struct Layout {
    pub pages: Vec<Page>,
    pub config: LayoutConfig,
}

#[derive(Debug)]
pub struct Page {
    pub elements: Vec<LayoutElement>,
}

impl Page {
    pub fn new() -> Self {
        Self {
            elements: Vec::new(),
        }
    }
}

/// Layout engine - converts document AST to positioned elements
pub fn layout_document(document: &Document, config: LayoutConfig) -> Layout {
    let mut pages = vec![Page::new()];
    let mut current_y = config.margin_top;
    let content_width = config.content_width();

    for block in &document.blocks {
        use crate::document::Block;

        match block {
            Block::Heading { level, content } => {
                let font_size = match level {
                    1 => 24.0,
                    2 => 20.0,
                    3 => 16.0,
                    4 => 14.0,
                    5 => 12.0,
                    _ => 10.0,
                };

                // Build text runs for heading to support wrapping
                let mut text_runs = Vec::new();
                for inline in content {
                    match inline {
                        crate::document::Inline::Text { content: text, .. } => {
                            text_runs.push(StyledText {
                                content: text.clone(),
                                font_size,
                                bold: true,
                                italic: false,
                                monospace: false,
                            });
                        }
                        crate::document::Inline::Code(code) => {
                            text_runs.push(StyledText {
                                content: code.clone(),
                                font_size: font_size * 0.9,
                                bold: true,
                                italic: false,
                                monospace: true,
                            });
                        }
                        _ => {}
                    }
                }

                // Calculate actual height needed for multi-line heading
                let text_height = calculate_text_height(
                    &text_runs,
                    font_size,
                    content_width,
                    config.line_height,
                );

                let element = LayoutElement {
                    rect: Rect {
                        x: config.margin_left,
                        y: current_y,
                        width: content_width,
                        height: text_height,
                    },
                    element_type: LayoutElementType::TextRun(text_runs),
                };

                pages.last_mut().unwrap().elements.push(element);
                current_y += text_height + 10.0;
            }
            Block::Paragraph(inlines) => {
                let font_size = 12.0;

                // Check if paragraph contains images
                let has_images = inlines.iter().any(|inline| matches!(inline, crate::document::Inline::Image { .. }));

                if has_images {
                    // Render images and other content separately
                    for inline in inlines {
                        if let crate::document::Inline::Image { url, alt } = inline {
                            let image_height = 200.0; // Default image height
                            let element = LayoutElement {
                                rect: Rect {
                                    x: config.margin_left,
                                    y: current_y,
                                    width: content_width,
                                    height: image_height,
                                },
                                element_type: LayoutElementType::Image {
                                    path: url.clone(),
                                    alt: alt.clone(),
                                },
                            };
                            pages.last_mut().unwrap().elements.push(element);
                            current_y += image_height + 10.0;
                        }
                    }
                } else {
                    let text_runs = build_text_runs(inlines, font_size);

                    // Calculate actual height needed for multi-line text
                    let text_height = calculate_text_height(
                        &text_runs,
                        font_size,
                        content_width,
                        config.line_height,
                    );

                    let element = LayoutElement {
                        rect: Rect {
                            x: config.margin_left,
                            y: current_y,
                            width: content_width,
                            height: text_height,
                        },
                        element_type: LayoutElementType::TextRun(text_runs),
                    };

                    pages.last_mut().unwrap().elements.push(element);
                    current_y += text_height + 8.0;
                }
            }
            Block::CodeBlock { code, .. } => {
                let font_size = 10.0;
                let lines: Vec<&str> = code.lines().collect();

                for line in lines {
                    let element = LayoutElement {
                        rect: Rect {
                            x: config.margin_left + 10.0,
                            y: current_y,
                            width: content_width - 20.0,
                            height: font_size * config.line_height,
                        },
                        element_type: LayoutElementType::Text {
                            content: line.to_string(),
                            font_size,
                            bold: false,
                            italic: false,
                            monospace: true,
                        },
                    };

                    pages.last_mut().unwrap().elements.push(element);
                    current_y += font_size * config.line_height;

                    // Check if we need a new page
                    if current_y > config.page_height - config.margin_bottom {
                        pages.push(Page::new());
                        current_y = config.margin_top;
                    }
                }

                current_y += 10.0; // Extra spacing after code block
            }
            Block::List { ordered, items } => {
                for (idx, item_blocks) in items.iter().enumerate() {
                    let prefix = if *ordered {
                        format!("{}. ", idx + 1)
                    } else {
                        "• ".to_string()
                    };

                    // Render the list item prefix
                    let font_size = 12.0;
                    let prefix_element = LayoutElement {
                        rect: Rect {
                            x: config.margin_left + 10.0,
                            y: current_y,
                            width: 30.0,
                            height: font_size * config.line_height,
                        },
                        element_type: LayoutElementType::Text {
                            content: prefix,
                            font_size,
                            bold: false,
                            italic: false,
                            monospace: false,
                        },
                    };
                    pages.last_mut().unwrap().elements.push(prefix_element);

                    // Render the list item content
                    let mut item_height = font_size * config.line_height;
                    for item_block in item_blocks {
                        if let Block::Paragraph(inlines) = item_block {
                            let text_runs = build_text_runs(inlines, font_size);

                            // Calculate actual height for list item text
                            let text_height = calculate_text_height(
                                &text_runs,
                                font_size,
                                content_width - 40.0,
                                config.line_height,
                            );
                            item_height = item_height.max(text_height);

                            let element = LayoutElement {
                                rect: Rect {
                                    x: config.margin_left + 40.0,
                                    y: current_y,
                                    width: content_width - 40.0,
                                    height: text_height,
                                },
                                element_type: LayoutElementType::TextRun(text_runs),
                            };
                            pages.last_mut().unwrap().elements.push(element);
                        }
                    }

                    current_y += item_height + 4.0;

                    // Check if we need a new page
                    if current_y > config.page_height - config.margin_bottom {
                        pages.push(Page::new());
                        current_y = config.margin_top;
                    }
                }

                current_y += 6.0; // Extra spacing after list
            }
            Block::Blockquote(blocks) => {
                // Add a visual indicator for blockquote
                let font_size = 12.0;

                for block in blocks {
                    if let Block::Paragraph(inlines) = block {
                        let text_runs = build_text_runs(inlines, font_size);

                        // Calculate actual height for blockquote text
                        let text_height = calculate_text_height(
                            &text_runs,
                            font_size,
                            content_width - 40.0,
                            config.line_height,
                        );

                        let element = LayoutElement {
                            rect: Rect {
                                x: config.margin_left + 20.0,
                                y: current_y,
                                width: content_width - 40.0,
                                height: text_height,
                            },
                            element_type: LayoutElementType::TextRun(text_runs),
                        };
                        pages.last_mut().unwrap().elements.push(element);
                        current_y += text_height + 4.0;
                    }

                    // Check if we need a new page
                    if current_y > config.page_height - config.margin_bottom {
                        pages.push(Page::new());
                        current_y = config.margin_top;
                    }
                }

                current_y += 8.0; // Extra spacing after blockquote
            }
            Block::HorizontalRule => {
                let element = LayoutElement {
                    rect: Rect {
                        x: config.margin_left,
                        y: current_y,
                        width: content_width,
                        height: 2.0,
                    },
                    element_type: LayoutElementType::HorizontalRule,
                };
                pages.last_mut().unwrap().elements.push(element);
                current_y += 20.0; // Spacing after horizontal rule

                // Check if we need a new page
                if current_y > config.page_height - config.margin_bottom {
                    pages.push(Page::new());
                    current_y = config.margin_top;
                }
            }
            Block::Table { headers, rows } => {
                let font_size = 10.0;
                let cell_padding = 4.0;
                let border_width = 1.0;

                // Calculate column widths (equal width for simplicity)
                let num_columns = headers.len().max(
                    rows.iter().map(|r| r.len()).max().unwrap_or(0)
                );

                if num_columns == 0 {
                    continue;
                }

                let table_width = content_width - 20.0;
                let column_width = table_width / num_columns as f32;

                // Render header row
                let mut x_offset = config.margin_left + 10.0;
                let mut max_row_height = font_size * config.line_height;

                for header_cell in headers.iter() {
                    let text_runs = build_text_runs(header_cell, font_size);

                    // Calculate height for this cell
                    let cell_height = calculate_text_height(
                        &text_runs,
                        font_size,
                        column_width - cell_padding * 2.0,
                        config.line_height,
                    );
                    max_row_height = max_row_height.max(cell_height);

                    let element = LayoutElement {
                        rect: Rect {
                            x: x_offset + cell_padding,
                            y: current_y + cell_padding,
                            width: column_width - cell_padding * 2.0,
                            height: cell_height,
                        },
                        element_type: LayoutElementType::TextRun(text_runs),
                    };
                    pages.last_mut().unwrap().elements.push(element);

                    x_offset += column_width;
                }

                current_y += max_row_height + cell_padding * 2.0 + border_width;

                // Render data rows
                for row in rows {
                    x_offset = config.margin_left + 10.0;
                    let mut row_height = font_size * config.line_height;

                    for cell in row.iter().take(num_columns) {
                        let text_runs = build_text_runs(cell, font_size);

                        // Calculate height for this cell
                        let cell_height = calculate_text_height(
                            &text_runs,
                            font_size,
                            column_width - cell_padding * 2.0,
                            config.line_height,
                        );
                        row_height = row_height.max(cell_height);

                        let element = LayoutElement {
                            rect: Rect {
                                x: x_offset + cell_padding,
                                y: current_y + cell_padding,
                                width: column_width - cell_padding * 2.0,
                                height: cell_height,
                            },
                            element_type: LayoutElementType::TextRun(text_runs),
                        };
                        pages.last_mut().unwrap().elements.push(element);

                        x_offset += column_width;
                    }

                    current_y += row_height + cell_padding * 2.0 + border_width;

                    // Check if we need a new page
                    if current_y > config.page_height - config.margin_bottom {
                        pages.push(Page::new());
                        current_y = config.margin_top;
                    }
                }

                current_y += 10.0; // Extra spacing after table
            }
            Block::Image { url, alt } => {
                // Layout image block
                let image_height = 300.0; // Default max height for block images
                let element = LayoutElement {
                    rect: Rect {
                        x: config.margin_left,
                        y: current_y,
                        width: content_width,
                        height: image_height,
                    },
                    element_type: LayoutElementType::Image {
                        path: url.clone(),
                        alt: alt.clone(),
                    },
                };
                pages.last_mut().unwrap().elements.push(element);
                current_y += image_height + 20.0; // Extra spacing after image
            }
        }

        // Check if we need a new page
        if current_y > config.page_height - config.margin_bottom {
            pages.push(Page::new());
            current_y = config.margin_top;
        }
    }

    Layout { pages, config }
}

/// Extract plain text from inline elements (simplified for now)
fn extract_text(inlines: &[crate::document::Inline]) -> String {
    use crate::document::Inline;

    inlines
        .iter()
        .map(|inline| match inline {
            Inline::Text { content, .. } => content.as_str(),
            Inline::Code(code) => code.as_str(),
            Inline::Break => "\n",
            _ => "",
        })
        .collect()
}

/// Calculate exact word width using Adobe Font Metrics data
fn calculate_word_width_exact(word: &str, font_size: f32, monospace: bool) -> f32 {
    if monospace {
        // Courier: all characters are 600 units
        return word.len() as f32 * font_size * 0.6;
    }

    // Use exact Helvetica metrics
    let metrics = FontMetrics::helvetica();
    let units = metrics.string_width(word);
    metrics.units_to_points(units, font_size)
}

/// Calculate the actual height required for text runs with word wrapping
pub fn calculate_text_height(
    runs: &[StyledText],
    base_font_size: f32,
    max_width: f32,
    line_height_multiplier: f32,
) -> f32 {
    let mut total_lines = 1.0;
    let mut current_line_width = 0.0;

    for run in runs {
        let char_width_factor = if run.monospace {
            0.6
        } else if run.bold {
            0.55
        } else {
            0.52
        };

        // Split text into words (same logic as renderer)
        let words: Vec<&str> = run.content
            .split_inclusive(|c: char| c.is_whitespace())
            .collect();

        for word in words {
            // Calculate word width using exact font metrics
            let word_width = calculate_word_width_exact(word, run.font_size, run.monospace);

            // Check if word fits on current line
            if current_line_width + word_width > max_width && current_line_width > 0.0 {
                total_lines += 1.0;
                current_line_width = word_width;
            } else {
                current_line_width += word_width;
            }
        }
    }

    base_font_size * line_height_multiplier * total_lines
}

/// Build styled text runs from inline elements
pub fn build_text_runs(inlines: &[crate::document::Inline], base_font_size: f32) -> Vec<StyledText> {
    use crate::document::Inline;

    let mut runs = Vec::new();

    for inline in inlines {
        match inline {
            Inline::Text { content, style } => {
                runs.push(StyledText {
                    content: content.clone(),
                    font_size: base_font_size,
                    bold: style.strong,
                    italic: style.emphasis,
                    monospace: style.code,
                });
            }
            Inline::Code(code) => {
                runs.push(StyledText {
                    content: code.clone(),
                    font_size: base_font_size * 0.9,
                    bold: false,
                    italic: false,
                    monospace: true,
                });
            }
            Inline::Break => {
                runs.push(StyledText {
                    content: "\n".to_string(),
                    font_size: base_font_size,
                    bold: false,
                    italic: false,
                    monospace: false,
                });
            }
            _ => {}
        }
    }

    runs
}
