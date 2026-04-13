use crate::document::{Document, Block};
use crate::error::{Error, Result};
use crate::fonts::FontMetrics;
use crate::layout::{layout_document, LayoutConfig, LayoutElementType};
use printpdf::*;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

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

    // Use exact Helvetica metrics
    let metrics = FontMetrics::helvetica();
    let units = metrics.string_width(word);
    metrics.units_to_points(units, font_size)
}

/// Process mermaid diagrams in the document, converting them to images
fn process_mermaid_diagrams(document: &mut Document, base_dir: Option<&Path>) -> Result<Vec<String>> {
    let mut mermaid_counter = 0;
    let mut temp_files = Vec::new();

    for block in &mut document.blocks {
        if let Block::CodeBlock { language: Some(lang), code } = block {
            if lang == "mermaid" {
                // Generate a unique temp file name
                let temp_dir = std::env::temp_dir();
                let mmd_file = temp_dir.join(format!("mermaid_{}.mmd", mermaid_counter));
                let png_file = temp_dir.join(format!("mermaid_{}.png", mermaid_counter));
                mermaid_counter += 1;

                // Write mermaid code to temp file
                if let Ok(mut file) = std::fs::File::create(&mmd_file) {
                    let _ = file.write_all(code.as_bytes());
                    drop(file); // Ensure file is closed before running mmdc

                    // Try to run mmdc to generate PNG
                    let output = Command::new("mmdc")
                        .arg("-i")
                        .arg(&mmd_file)
                        .arg("-o")
                        .arg(&png_file)
                        .arg("-b")
                        .arg("white")
                        .arg("-s")
                        .arg("3")  // Scale factor for higher resolution
                        .output();

                    // Clean up temp mmd file
                    let _ = std::fs::remove_file(&mmd_file);

                    if let Ok(result) = output {
                        if result.status.success() && png_file.exists() {
                            let png_path = png_file.to_string_lossy().to_string();
                            // Replace code block with image block
                            *block = Block::Image {
                                url: png_path.clone(),
                                alt: "Mermaid Diagram".to_string(),
                            };
                            temp_files.push(png_path);
                        } else {
                            eprintln!("Mermaid rendering failed: {:?}", String::from_utf8_lossy(&result.stderr));
                        }
                        // If mmdc failed, leave as code block (fallback)
                    }
                }
            }
        }
    }

    Ok(temp_files)
}

pub fn render_to_pdf(document: &Document, base_dir: Option<PathBuf>) -> Result<Vec<u8>> {
    // Process mermaid diagrams before layout
    let mut processed_doc = document.clone();
    let temp_files = process_mermaid_diagrams(&mut processed_doc, base_dir.as_deref())?;

    // Create layout
    let config = LayoutConfig::default();
    let layout = layout_document(&processed_doc, config.clone());

    // Create PDF document
    let (pdf_doc, initial_page, initial_layer) = PdfDocument::new(
        "md2pdf Output",
        Mm(config.page_width / 72.0 * 25.4),
        Mm(config.page_height / 72.0 * 25.4),
        "Layer 1",
    );

    // Use built-in fonts
    let font_regular = pdf_doc.add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| Error::Pdf(format!("Failed to load font: {:?}", e)))?;

    let font_bold = pdf_doc.add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| Error::Pdf(format!("Failed to load bold font: {:?}", e)))?;

    let font_italic = pdf_doc.add_builtin_font(BuiltinFont::HelveticaOblique)
        .map_err(|e| Error::Pdf(format!("Failed to load italic font: {:?}", e)))?;

    let font_bold_italic = pdf_doc.add_builtin_font(BuiltinFont::HelveticaBoldOblique)
        .map_err(|e| Error::Pdf(format!("Failed to load bold italic font: {:?}", e)))?;

    let font_mono = pdf_doc.add_builtin_font(BuiltinFont::Courier)
        .map_err(|e| Error::Pdf(format!("Failed to load monospace font: {:?}", e)))?;

    // Render first page
    let mut current_page = initial_page;
    let mut current_layer = pdf_doc.get_page(current_page).get_layer(initial_layer);

    for (page_idx, page) in layout.pages.iter().enumerate() {
        // Add new page if needed
        if page_idx > 0 {
            let (new_page, new_layer) = pdf_doc.add_page(
                Mm(config.page_width / 72.0 * 25.4),
                Mm(config.page_height / 72.0 * 25.4),
                "Layer 1",
            );
            current_page = new_page;
            current_layer = pdf_doc.get_page(current_page).get_layer(new_layer);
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
                        let at_line_start = x_offset == element.rect.x;  // Check if we're at the very start of a line

                        // Split text into words for wrapping
                        let words: Vec<&str> = run.content.split_inclusive(|c: char| c.is_whitespace()).collect();

                        for word in words {
                            // Calculate word width using exact font metrics
                            let word_width = calculate_word_width_exact(word, run.font_size, run.monospace);

                            // Check if word fits on current line
                            if x_offset + word_width > max_x && x_offset > element.rect.x {
                                // Render accumulated text for current line
                                if !line_text.is_empty() {
                                    // Only trim leading spaces if at the very start of a line (printpdf trims them)
                                    let text_to_render = if at_line_start {
                                        line_text.trim_start()
                                    } else {
                                        line_text.as_str()
                                    };

                                    if !text_to_render.is_empty() {
                                        let x_mm = Mm(render_x / 72.0 * 25.4);
                                        let y_mm = Mm((config.page_height - line_start_y - run.font_size) / 72.0 * 25.4);

                                        current_layer.use_text(
                                            text_to_render.to_string(),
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
                            } else if x_offset + word_width > max_x && x_offset == element.rect.x {
                                // Word is too long to fit even at line start - force break
                                // This prevents text from going offscreen
                                if !line_text.is_empty() {
                                    let text_to_render = if at_line_start {
                                        line_text.trim_start()
                                    } else {
                                        line_text.as_str()
                                    };
                                    if !text_to_render.is_empty() {
                                        let x_mm = Mm(render_x / 72.0 * 25.4);
                                        let y_mm = Mm((config.page_height - line_start_y - run.font_size) / 72.0 * 25.4);

                                        current_layer.use_text(
                                            text_to_render.to_string(),
                                            run.font_size,
                                            x_mm,
                                            y_mm,
                                            &selected_font,
                                        );
                                    }
                                    line_text.clear();

                                    // Move to next line for the long word
                                    x_offset = element.rect.x;
                                    current_y += line_height;
                                    line_start_x = x_offset;
                                    line_start_y = current_y;
                                    render_x = x_offset;
                                }
                                // Render the long word even if it overflows (better than skipping it)
                                // but truncate if necessary
                                let available_width = max_x - x_offset;
                                if word_width > available_width * 2.0 {
                                    // Word is extremely long - truncate with ellipsis
                                    let mut truncated = String::new();
                                    let mut current_width = 0.0;
                                    let ellipsis_width = calculate_word_width_exact("...", run.font_size, run.monospace);

                                    for ch in word.chars() {
                                        let ch_width = calculate_word_width_exact(&ch.to_string(), run.font_size, run.monospace);
                                        if current_width + ch_width + ellipsis_width > available_width {
                                            truncated.push_str("...");
                                            break;
                                        }
                                        truncated.push(ch);
                                        current_width += ch_width;
                                    }

                                    let x_mm = Mm(x_offset / 72.0 * 25.4);
                                    let y_mm = Mm((config.page_height - current_y - run.font_size) / 72.0 * 25.4);
                                    current_layer.use_text(
                                        truncated,
                                        run.font_size,
                                        x_mm,
                                        y_mm,
                                        &selected_font,
                                    );

                                    // Move to next line
                                    x_offset = element.rect.x;
                                    current_y += line_height;
                                    line_start_x = x_offset;
                                    line_start_y = current_y;
                                    render_x = x_offset;
                                    continue; // Skip adding to line_text
                                }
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
                            // Only trim leading spaces if at the very start of a line (printpdf trims them)
                            let text_to_render = if at_line_start {
                                line_text.trim_start()
                            } else {
                                line_text.as_str()
                            };

                            if !text_to_render.is_empty() {
                                let x_mm = Mm(render_x / 72.0 * 25.4);
                                let y_mm = Mm((config.page_height - line_start_y - run.font_size) / 72.0 * 25.4);

                                current_layer.use_text(
                                    text_to_render.to_string(),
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
                LayoutElementType::Line { thickness } => {
                    current_layer.set_outline_thickness(*thickness);
                    let line = printpdf::Line {
                        points: vec![
                            (Point::new(Mm(element.rect.x / 72.0 * 25.4), Mm((config.page_height - element.rect.y) / 72.0 * 25.4)), false),
                            (Point::new(Mm((element.rect.x + element.rect.width) / 72.0 * 25.4), Mm((config.page_height - element.rect.y - element.rect.height) / 72.0 * 25.4)), false),
                        ],
                        is_closed: false,
                    };
                    current_layer.add_line(line);
                    current_layer.set_outline_thickness(0.5); // reset
                }
                LayoutElementType::Image { path, alt } => {
                    // Try to load and embed the image
                    if let Ok(img) = load_image(path, base_dir.as_deref()) {
                        // Get image dimensions in pixels
                        let img_width_px = img.width() as f32;
                        let img_height_px = img.height() as f32;

                        // Calculate target dimensions in points (maintaining aspect ratio)
                        let max_width_pt = element.rect.width;
                        let max_height_pt = element.rect.height;

                        // Calculate scale to fit within bounds
                        let scale_x = max_width_pt / img_width_px;
                        let scale_y = max_height_pt / img_height_px;
                        let scale_pt = scale_x.min(scale_y); // Use smaller scale to maintain aspect ratio

                        // Calculate actual dimensions after scaling
                        let final_width_pt = img_width_px * scale_pt;
                        let final_height_pt = img_height_px * scale_pt;

                        // Convert to mm for printpdf (72 points = 1 inch = 25.4mm)
                        let x_mm = Mm(element.rect.x / 72.0 * 25.4);
                        let y_mm = Mm((config.page_height - element.rect.y - final_height_pt) / 72.0 * 25.4);

                        // printpdf expects dimensions in mm, not scale factors
                        // Convert final dimensions from points to mm
                        let width_mm = final_width_pt / 72.0 * 25.4;
                        let height_mm = final_height_pt / 72.0 * 25.4;

                        // Calculate DPI-based scale for printpdf
                        // printpdf uses 300 DPI as reference, so scale relative to that
                        let dpi = 300.0;
                        let scale_x_dpi = (width_mm / 25.4) * dpi / img_width_px;
                        let scale_y_dpi = (height_mm / 25.4) * dpi / img_height_px;

                        // Add image to the PDF
                        let image_ref = printpdf::Image::from_dynamic_image(&img);
                        image_ref.add_to_layer(
                            current_layer.clone(),
                            ImageTransform {
                                translate_x: Some(x_mm),
                                translate_y: Some(y_mm),
                                scale_x: Some(scale_x_dpi),
                                scale_y: Some(scale_y_dpi),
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
    pdf_doc.save(&mut writer)
        .map_err(|e| Error::Pdf(format!("Failed to save PDF: {:?}", e)))?;

    let result = writer.into_inner().map_err(|e| Error::Pdf(format!("Failed to get buffer: {:?}", e)))?;

    // Clean up temporary mermaid image files
    for temp_file in temp_files {
        let _ = std::fs::remove_file(temp_file);
    }

    Ok(result)
}

/// Load an image from a file path or base64 data URI, resolving relative paths against base_dir
fn load_image(path: &str, base_dir: Option<&Path>) -> std::result::Result<::image::DynamicImage, ::image::ImageError> {
    use base64::Engine as _;

    // Handle base64 data URIs: data:image/<format>;base64,<data>
    if path.starts_with("data:") {
        if let Some(comma_pos) = path.find(',') {
            let header = &path[..comma_pos]; // e.g. "data:image/png;base64"
            let data = &path[comma_pos + 1..]; // the base64 string

            if header.contains(";base64") {
                let bytes = base64::engine::general_purpose::STANDARD
                    .decode(data)
                    .map_err(|e| ::image::ImageError::IoError(
                        std::io::Error::new(std::io::ErrorKind::InvalidData, e)
                    ))?;

                let format = if header.contains("image/png") {
                    Some(::image::ImageFormat::Png)
                } else if header.contains("image/jpeg") || header.contains("image/jpg") {
                    Some(::image::ImageFormat::Jpeg)
                } else if header.contains("image/gif") {
                    Some(::image::ImageFormat::Gif)
                } else if header.contains("image/webp") {
                    Some(::image::ImageFormat::WebP)
                } else {
                    None
                };

                return match format {
                    Some(fmt) => ::image::load_from_memory_with_format(&bytes, fmt),
                    None => ::image::load_from_memory(&bytes),
                };
            }
        }
        return Err(::image::ImageError::IoError(
            std::io::Error::new(std::io::ErrorKind::InvalidData, "unsupported data URI")
        ));
    }

    // File path: resolve relative paths against base_dir
    let image_path = Path::new(path);
    let resolved_path = if image_path.is_relative() {
        if let Some(base) = base_dir {
            base.join(image_path)
        } else {
            image_path.to_path_buf()
        }
    } else {
        image_path.to_path_buf()
    };

    ::image::open(&resolved_path)
}
