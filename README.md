# MS2PDF

A command-line tool to convert Markdown files to PDF.

## Installation

```bash
cargo install --path .
```

## Usage

```bash
# Convert a markdown file to PDF
ms2pdf input.md -o output.pdf

# Output defaults to same name with .pdf extension
ms2pdf document.md
```

## Features

- Headings (H1-H6)
- Paragraphs with emphasis (bold, italic)
- Lists (ordered and unordered)
- Code blocks
- Tables
- Images
- Blockquotes

## Development Status

This project is in active development. Basic features are being implemented.
