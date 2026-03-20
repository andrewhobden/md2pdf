use crate::document::Document;
use crate::error::{Error, Result};
use crate::layout::{layout_document, LayoutConfig, LayoutElementType};
use printpdf::*;
use std::io::BufWriter;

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

    // Use built-in fonts (for now)
    let font = doc.add_builtin_font(BuiltinFont::TimesRoman)
        .map_err(|e| Error::Pdf(format!("Failed to load font: {:?}", e)))?;

    let font_bold = doc.add_builtin_font(BuiltinFont::TimesBold)
        .map_err(|e| Error::Pdf(format!("Failed to load bold font: {:?}", e)))?;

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
                    ..
                } => {
                    let selected_font = if *bold { font_bold.clone() } else { font.clone() };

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
                LayoutElementType::HorizontalRule => {
                    // TODO: Draw horizontal line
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
