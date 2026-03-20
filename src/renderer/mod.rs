use crate::document::Document;
use crate::error::{Error, Result};
use crate::layout::{layout_document, LayoutConfig, LayoutElementType};
use printpdf::*;
use std::io::BufWriter;

fn select_font(
    bold: bool,
    italic: bool,
    monospace: bool,
    regular: &IndirectFontRef,
    bold_font: &IndirectFontRef,
    italic_font: &IndirectFontRef,
    bold_italic_font: &IndirectFontRef,
    mono_font: &IndirectFontRef,
) -> IndirectFontRef {
    if monospace {
        mono_font.clone()
    } else if bold && italic {
        bold_italic_font.clone()
    } else if bold {
        bold_font.clone()
    } else if italic {
        italic_font.clone()
    } else {
        regular.clone()
    }
}

pub fn render_to_pdf(document: &Document) -> Result<Vec<u8>> {
    // Create layout
    let config = LayoutConfig::default();
    let layout = layout_document(document, config.clone());

    // Create PDF document
    let (doc, initial_page, initial_layer) = PdfDocument::new(
        "MS2PDF Output",
        Mm(config.page_width / 72.0 * 25.4),
        Mm(config.page_height / 72.0 * 25.4),
        "Layer 1",
    );

    // Use built-in fonts
    let font_regular = doc.add_builtin_font(BuiltinFont::TimesRoman)
        .map_err(|e| Error::Pdf(format!("Failed to load font: {:?}", e)))?;

    let font_bold = doc.add_builtin_font(BuiltinFont::TimesBold)
        .map_err(|e| Error::Pdf(format!("Failed to load bold font: {:?}", e)))?;

    let font_italic = doc.add_builtin_font(BuiltinFont::TimesItalic)
        .map_err(|e| Error::Pdf(format!("Failed to load italic font: {:?}", e)))?;

    let font_bold_italic = doc.add_builtin_font(BuiltinFont::TimesBoldItalic)
        .map_err(|e| Error::Pdf(format!("Failed to load bold italic font: {:?}", e)))?;

    let font_mono = doc.add_builtin_font(BuiltinFont::Courier)
        .map_err(|e| Error::Pdf(format!("Failed to load monospace font: {:?}", e)))?;

    // Render first page
    let mut current_page = initial_page;
    let mut current_layer = doc.get_page(current_page).get_layer(initial_layer);

    for (page_idx, page) in layout.pages.iter().enumerate() {
        // Add new page if needed
        if page_idx > 0 {
            let (new_page, new_layer) = doc.add_page(
                Mm(config.page_width / 72.0 * 25.4),
                Mm(config.page_height / 72.0 * 25.4),
                "Layer 1",
            );
            current_page = new_page;
            current_layer = doc.get_page(current_page).get_layer(new_layer);
        }

        // Render elements on this page
        for element in &page.elements {
            match &element.element_type {
                LayoutElementType::Text {
                    content,
                    font_size,
                    bold,
                    italic,
                    monospace,
                } => {
                    let selected_font = select_font(
                        *bold,
                        *italic,
                        *monospace,
                        &font_regular,
                        &font_bold,
                        &font_italic,
                        &font_bold_italic,
                        &font_mono,
                    );

                    // Convert coordinates (PDF uses bottom-left origin)
                    let x_mm = Mm(element.rect.x / 72.0 * 25.4);
                    let y_mm = Mm((config.page_height - element.rect.y - font_size) / 72.0 * 25.4);

                    current_layer.use_text(
                        content.clone(),
                        *font_size,
                        x_mm,
                        y_mm,
                        &selected_font,
                    );
                }
                LayoutElementType::TextRun(runs) => {
                    let mut x_offset = element.rect.x;
                    let base_y = element.rect.y;

                    for run in runs {
                        let selected_font = select_font(
                            run.bold,
                            run.italic,
                            run.monospace,
                            &font_regular,
                            &font_bold,
                            &font_italic,
                            &font_bold_italic,
                            &font_mono,
                        );

                        let x_mm = Mm(x_offset / 72.0 * 25.4);
                        let y_mm = Mm((config.page_height - base_y - run.font_size) / 72.0 * 25.4);

                        current_layer.use_text(
                            run.content.clone(),
                            run.font_size,
                            x_mm,
                            y_mm,
                            &selected_font,
                        );

                        // Approximate text width (rough estimate)
                        x_offset += run.content.len() as f32 * run.font_size * 0.5;
                    }
                }
LayoutElementType::HorizontalRule => {
                    // Draw a horizontal line
                    let line = printpdf::Line {
                        points: vec![
                            (Point::new(Mm(element.rect.x / 72.0 * 25.4), Mm((config.page_height - element.rect.y) / 72.0 * 25.4)), false),
                            (Point::new(Mm((element.rect.x + element.rect.width) / 72.0 * 25.4), Mm((config.page_height - element.rect.y) / 72.0 * 25.4)), false),
                        ],
                        is_closed: false,
                    };
                    current_layer.add_line(line);
                }
            }
        }
    }

    // Save to bytes
    let buffer = Vec::new();
    let mut writer = BufWriter::new(buffer);
    doc.save(&mut writer)
        .map_err(|e| Error::Pdf(format!("Failed to save PDF: {:?}", e)))?;

    Ok(writer.into_inner().map_err(|e| Error::Pdf(format!("Failed to get buffer: {:?}", e)))?)
}
