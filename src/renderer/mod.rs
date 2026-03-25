use crate::document::Document;
use crate::error::{Error, Result};
use crate::fonts::FontMetrics;
use crate::layout::{layout_document, LayoutConfig, LayoutElementType};
use printpdf::*;
use std::io::BufWriter;
use std::path::Path;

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

/// Calculate exact word width using Adobe Font Metrics data
fn calculate_word_width_exact(word: &str, font_size: f32, monospace: bool) -> f32 {
    if monospace {
        // Courier: all characters are 600 units
        return word.len() as f32 * font_size * 0.6;
    }

    // Use exact Times Roman metrics
    let metrics = FontMetrics::times_roman();
    let units = metrics.string_width(word);
    metrics.units_to_points(units, font_size)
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
                    let mut current_y = element.rect.y;
                    let max_x = element.rect.x + element.rect.width;
                    let line_height = 14.4; // 12pt * 1.2 line height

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

                        let char_width_factor = if run.monospace {
                            0.6
                        } else if run.bold {
                            0.55
                        } else {
                            0.52
                        };

                        // Accumulate text for current line to render as single string
                        let mut line_text = String::new();
                        let mut line_start_x = x_offset;
                        let mut line_start_y = current_y;
                        let mut render_x = x_offset;  // Track where to actually render (after leading spaces)

                        // Split text into words for wrapping
                        let words: Vec<&str> = run.content.split_inclusive(|c: char| c.is_whitespace()).collect();

                        for word in words {
                            // Calculate word width using exact font metrics
                            let word_width = calculate_word_width_exact(word, run.font_size, run.monospace);

                            // Check if word fits on current line
                            if x_offset + word_width > max_x && x_offset > element.rect.x {
                                // Render accumulated text for current line
                                if !line_text.is_empty() {
                                    // Handle leading spaces - printpdf trims them
                                    let trimmed_text = line_text.trim_start();

                                    if !trimmed_text.is_empty() {
                                        let x_mm = Mm(render_x / 72.0 * 25.4);
                                        let y_mm = Mm((config.page_height - line_start_y - run.font_size) / 72.0 * 25.4);

                                        current_layer.use_text(
                                            trimmed_text.to_string(),
                                            run.font_size,
                                            x_mm,
                                            y_mm,
                                            &selected_font,
                                        );
                                    }
                                    line_text.clear();
                                }

                                // Wrap to next line
                                x_offset = element.rect.x;
                                current_y += line_height;
                                line_start_x = x_offset;
                                line_start_y = current_y;
                                render_x = x_offset;
                            }

                            // Update render position if this is a leading space
                            if line_text.is_empty() && word.chars().all(|c| c.is_whitespace()) {
                                render_x = x_offset + word_width;
                            }

                            // Add word to current line
                            line_text.push_str(word);
                            x_offset += word_width;
                        }

                        // Render any remaining text for this run
                        if !line_text.is_empty() {
                            // Handle leading spaces - printpdf trims them
                            let trimmed_text = line_text.trim_start();

                            if !trimmed_text.is_empty() {
                                let x_mm = Mm(render_x / 72.0 * 25.4);
                                let y_mm = Mm((config.page_height - line_start_y - run.font_size) / 72.0 * 25.4);

                                current_layer.use_text(
                                    trimmed_text.to_string(),
                                    run.font_size,
                                    x_mm,
                                    y_mm,
                                    &selected_font,
                                );
                            }
                        }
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
                LayoutElementType::Image { path, alt } => {
                    // Try to load and embed the image
                    if let Ok(img) = load_image(path) {
                        // Convert coordinates
                        let x_mm = Mm(element.rect.x / 72.0 * 25.4);
                        let y_mm = Mm((config.page_height - element.rect.y - element.rect.height) / 72.0 * 25.4);

                        // Calculate dimensions maintaining aspect ratio
                        let max_width_mm = Mm(element.rect.width / 72.0 * 25.4);
                        let max_height_mm = Mm(element.rect.height / 72.0 * 25.4);

                        // Get image dimensions
                        let img_width = img.width() as f32;
                        let img_height = img.height() as f32;

                        // Calculate scale factors
                        let scale_x = max_width_mm.0 / img_width;
                        let scale_y = max_height_mm.0 / img_height;

                        // Add image to the PDF
                        let image_ref = printpdf::Image::from_dynamic_image(&img);
                        image_ref.add_to_layer(
                            current_layer.clone(),
                            ImageTransform {
                                translate_x: Some(x_mm),
                                translate_y: Some(y_mm),
                                scale_x: Some(scale_x),
                                scale_y: Some(scale_y),
                                ..Default::default()
                            },
                        );
                    } else {
                        // If image loading fails, render alt text as fallback
                        let font_size = 10.0;
                        let x_mm = Mm(element.rect.x / 72.0 * 25.4);
                        let y_mm = Mm((config.page_height - element.rect.y - font_size) / 72.0 * 25.4);

                        let fallback_text = format!("[Image: {}]", alt);
                        current_layer.use_text(
                            fallback_text,
                            font_size,
                            x_mm,
                            y_mm,
                            &font_regular,
                        );
                    }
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

/// Load an image from a file path
fn load_image(path: &str) -> std::result::Result<::image::DynamicImage, ::image::ImageError> {
    // Handle both absolute and relative paths
    let image_path = Path::new(path);
    ::image::open(image_path)
}
