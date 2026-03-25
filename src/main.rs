use clap::Parser;
use std::path::PathBuf;

mod document;
mod error;
mod fonts;
mod layout;
mod parser;
mod renderer;
mod style;

/// Convert Markdown files to PDF
#[derive(Parser, Debug)]
#[command(name = "md2pdf")]
#[command(about = "A command-line tool to convert Markdown files to PDF", long_about = None)]
struct Args {
    /// Input Markdown file
    #[arg(value_name = "INPUT")]
    input: PathBuf,

    /// Output PDF file
    #[arg(short, long, value_name = "OUTPUT")]
    output: Option<PathBuf>,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    if args.verbose {
        println!("Converting {} to PDF...", args.input.display());
    }

    // Determine output path
    let output_path = match args.output {
        Some(path) => path,
        None => {
            let mut path = args.input.clone();
            path.set_extension("pdf");
            path
        }
    };

    // Read input markdown file
    let markdown_content = std::fs::read_to_string(&args.input)
        .map_err(|e| format!("Failed to read input file: {}", e))?;

    if args.verbose {
        println!("Parsing markdown...");
    }

    // Parse markdown to events
    let events = parser::parse_markdown(&markdown_content);

    if args.verbose {
        println!("Building document structure...");
    }

    // Build document AST
    let document = document::build_document(events);

    if args.verbose {
        println!("Generating PDF...");
    }

    // Get the directory of the input file for resolving relative image paths
    let base_dir = args.input.parent().map(|p| p.to_path_buf());

    // Layout and render to PDF
    let pdf_data = renderer::render_to_pdf(&document, base_dir)?;

    // Write output PDF
    std::fs::write(&output_path, pdf_data)
        .map_err(|e| format!("Failed to write output file: {}", e))?;

    if args.verbose {
        println!("Successfully created {}", output_path.display());
    }

    Ok(())
}
