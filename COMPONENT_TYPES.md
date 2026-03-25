# md2pdf Supported Component Types

## Overview

md2pdf is a markdown to PDF converter that processes markdown documents through multiple layers to produce high-quality PDF output. This document details all supported component types across the processing pipeline.

## Architecture

```mermaid
graph TD
    A[Markdown Input] --> B[Parser Layer]
    B --> C[Document AST Layer]
    C --> D[Layout Layer]
    D --> E[Renderer Layer]
    E --> F[PDF Output]

    C --> C1[Block Components]
    C --> C2[Inline Components]
    C --> C3[Style Components]

    C1 --> C1A[Heading]
    C1 --> C1B[Paragraph]
    C1 --> C1C[List]
    C1 --> C1D[CodeBlock]
    C1 --> C1E[Blockquote]
    C1 --> C1F[Table]
    C1 --> C1G[HorizontalRule]
    C1 --> C1H[Image]

    C2 --> C2A[Text]
    C2 --> C2B[Code]
    C2 --> C2C[Link]
    C2 --> C2D[Image]
    C2 --> C2E[Break]

    D --> D1[Layout Elements]
    D1 --> D1A[Text]
    D1 --> D1B[TextRun]
    D1 --> D1C[HorizontalRule]
    D1 --> D1D[Image]

    style A fill:#e1f5ff
    style F fill:#e8f5e9
    style C fill:#fff3e0
    style D fill:#fce4ec
```

## 1. Document-Level Components (AST Layer)

### Block-Level Elements

Block elements are top-level markdown document structures defined in `src/document/ast.rs`.

#### 1.1 Heading
Document headings with configurable levels.

**Fields:**
- `level: u8` - Heading level (1-6)
- `content: Vec<Inline>` - Heading text content

**Example:**
```markdown
# Level 1 Heading
## Level 2 Heading
```

#### 1.2 Paragraph
Standard text paragraphs containing inline elements.

**Fields:**
- `Vec<Inline>` - Paragraph content

**Example:**
```markdown
This is a paragraph with **bold** and *italic* text.
```

#### 1.3 List
Ordered and unordered lists with nested items.

**Fields:**
- `ordered: bool` - True for numbered lists, false for bullet lists
- `items: Vec<Vec<Block>>` - List items (can contain nested blocks)

**Example:**
```markdown
- Unordered item 1
- Unordered item 2

1. Ordered item 1
2. Ordered item 2
```

#### 1.4 CodeBlock
Code snippets with optional syntax highlighting language.

**Fields:**
- `language: Option<String>` - Programming language identifier
- `code: String` - Code content

**Special Feature:** CodeBlocks with language "mermaid" are rendered as diagrams using `mmdc`.

**Example:**
````markdown
```rust
fn main() {
    println!("Hello, world!");
}
```
````

#### 1.5 Blockquote
Quoted text blocks, can contain nested blocks.

**Fields:**
- `Vec<Block>` - Blockquote content

**Example:**
```markdown
> This is a blockquote.
> It can span multiple lines.
```

#### 1.6 Table
Markdown tables with headers and data rows.

**Fields:**
- `headers: Vec<Vec<Inline>>` - Table header cells
- `rows: Vec<Vec<Vec<Inline>>>` - Table body rows and cells

**Example:**
```markdown
| Header 1 | Header 2 |
|----------|----------|
| Cell 1   | Cell 2   |
| Cell 3   | Cell 4   |
```

#### 1.7 HorizontalRule
Visual separator line.

**Fields:** None (simple variant)

**Example:**
```markdown
---
```

#### 1.8 Image (Block)
Block-level image display.

**Fields:**
- `url: String` - Image file path or URL
- `alt: String` - Alternative text description

**Example:**
```markdown
![Alt text](image.png)
```

### Inline-Level Elements

Inline elements appear within text content and other block elements.

#### 2.1 Text
Styled text content with formatting options.

**Fields:**
- `content: String` - Text content
- `style: InlineStyle` - Text styling

**InlineStyle Fields:**
- `emphasis: bool` - Italic formatting
- `strong: bool` - Bold formatting
- `code: bool` - Monospace formatting

**Example:**
```markdown
Regular text, **bold text**, *italic text*, ***bold italic***
```

#### 2.2 Code (Inline)
Inline code or monospace text.

**Fields:**
- `String` - Code content

**Example:**
```markdown
Use the `println!()` macro for output.
```

#### 2.3 Link
Hyperlinks with text and optional title.

**Fields:**
- `url: String` - Link destination
- `title: Option<String>` - Link title (tooltip)
- `text: Vec<Inline>` - Link text content

**Example:**
```markdown
[Link text](https://example.com "Optional title")
```

#### 2.4 Image (Inline)
Inline image display.

**Fields:**
- `url: String` - Image file path or URL
- `alt: String` - Alternative text description

**Example:**
```markdown
![Alt text](image.png)
```

#### 2.5 Break
Line break within text.

**Fields:** None (simple variant)

**Example:**
```markdown
Line one
Line two (two spaces create a line break)
```

## 2. Layout Components (Layout Layer)

Layout components represent positioned elements ready for PDF rendering, defined in `src/layout/mod.rs`.

### Layout Element Types

#### 3.1 Text (Layout)
Simple text element with position and styling.

**Fields:**
- `content: String` - Text content
- `font_size: f32` - Font size in points
- `bold: bool` - Bold formatting flag
- `italic: bool` - Italic formatting flag
- `monospace: bool` - Monospace font flag

#### 3.2 TextRun
Multiple styled text segments rendered as a cohesive unit.

**Fields:**
- `Vec<StyledText>` - Collection of styled text segments

**StyledText Fields:**
- `content: String` - Text content
- `font_size: f32` - Font size in points
- `bold: bool` - Bold formatting
- `italic: bool` - Italic formatting
- `monospace: bool` - Monospace formatting

#### 3.3 HorizontalRule (Layout)
Rendered horizontal line.

**Fields:** None

#### 3.4 Image (Layout)
Positioned image element.

**Fields:**
- `path: String` - Image file path
- `alt: String` - Alternative text

### Geometric Components

#### LayoutElement
Container for positioned elements on a page.

**Fields:**
- `rect: Rect` - Element position and dimensions
- `element_type: LayoutElementType` - Element content type

#### Point
2D coordinate position.

**Fields:**
- `x: f32` - Horizontal position
- `y: f32` - Vertical position

#### Rect
Rectangle with position and dimensions.

**Fields:**
- `x: f32` - Left position
- `y: f32` - Top position
- `width: f32` - Rectangle width
- `height: f32` - Rectangle height

## 3. Style Components

Style configuration for document rendering, defined in `src/style/mod.rs`.

### Font Family
Supported font families:
- **Serif** - Times Roman
- **SansSerif** - Default sans-serif
- **Monospace** - Courier

### Color
RGB color representation.

**Fields:**
- `r: u8` - Red component (0-255)
- `g: u8` - Green component (0-255)
- `b: u8` - Blue component (0-255)

**Predefined Colors:**
- `BLACK` - RGB(0, 0, 0)
- `WHITE` - RGB(255, 255, 255)
- `GRAY` - RGB(128, 128, 128)

### Theme
Document theme configuration.

**Fields:**
- `default_font: FontFamily` - Default font family
- `default_font_size: f32` - Base font size
- `heading_color: Color` - Heading text color
- `text_color: Color` - Body text color
- `code_background: Color` - Code block background color

## 4. Configuration Components

### Layout Configuration
Page layout and spacing settings.

**Fields:**
- `page_width: f32` - Page width (default: 595 points, A4)
- `page_height: f32` - Page height (default: 842 points, A4)
- `margin_top: f32` - Top margin (default: 72 points, 1 inch)
- `margin_bottom: f32` - Bottom margin (default: 72 points, 1 inch)
- `margin_left: f32` - Left margin (default: 72 points, 1 inch)
- `margin_right: f32` - Right margin (default: 72 points, 1 inch)
- `line_height: f32` - Line spacing multiplier (default: 1.2)

## 5. Document Structure Components

### Document
Root document structure.

**Fields:**
- `blocks: Vec<Block>` - Document content blocks

### Layout
Complete layout result.

**Fields:**
- `pages: Vec<Page>` - Rendered pages
- `config: LayoutConfig` - Layout configuration

### Page
Individual page in the document.

**Fields:**
- `elements: Vec<LayoutElement>` - Page content elements

## 6. Error Types

Error handling for document processing, defined in `src/error.rs`.

### Error Variants
- **Io(std::io::Error)** - File input/output errors
- **Pdf(String)** - PDF generation errors
- **Layout(String)** - Layout computation errors
- **Image(String)** - Image processing errors

## 7. Processing Pipeline

```mermaid
sequenceDiagram
    participant MD as Markdown File
    participant P as Parser
    participant AST as Document AST
    participant L as Layout Engine
    participant R as Renderer
    participant PDF as PDF File

    MD->>P: Read markdown
    P->>P: pulldown_cmark parsing
    P->>AST: Create Block/Inline tree
    AST->>AST: Apply InlineStyle
    AST->>L: Convert to LayoutElements
    L->>L: Calculate positions & sizes
    L->>L: Handle page breaks
    L->>R: Positioned elements
    R->>R: Render with printpdf
    R->>R: Apply fonts & colors
    R->>PDF: Generate PDF output
```

## 8. Special Features

### Mermaid Diagram Support
Code blocks with language identifier "mermaid" are automatically rendered as images:

1. Mermaid code is extracted from the CodeBlock
2. External `mmdc` tool is invoked to generate PNG
3. Generated image is embedded in the PDF

**Requirements:**
- `mermaid-cli` must be installed (`npm install -g @mermaid-js/mermaid-cli`)

### Font Support
The renderer uses PDF standard fonts:
- **Times Roman** - Regular, Bold, Italic, Bold-Italic
- **Courier** - Monospace text and code blocks

## Summary Statistics

| Category | Count | Types |
|----------|-------|-------|
| Block-Level Components | 8 | Heading, Paragraph, List, CodeBlock, Blockquote, Table, HorizontalRule, Image |
| Inline-Level Components | 5 | Text, Code, Link, Image, Break |
| Layout Element Types | 4 | Text, TextRun, HorizontalRule, Image |
| Font Families | 3 | Serif, SansSerif, Monospace |
| Error Types | 4 | Io, Pdf, Layout, Image |

## Component Hierarchy

```mermaid
classDiagram
    class Document {
        +Vec~Block~ blocks
    }

    class Block {
        <<enumeration>>
        Heading
        Paragraph
        List
        CodeBlock
        Blockquote
        Table
        HorizontalRule
        Image
    }

    class Inline {
        <<enumeration>>
        Text
        Code
        Link
        Image
        Break
    }

    class InlineStyle {
        +bool emphasis
        +bool strong
        +bool code
    }

    class LayoutElement {
        +Rect rect
        +LayoutElementType element_type
    }

    class LayoutElementType {
        <<enumeration>>
        Text
        TextRun
        HorizontalRule
        Image
    }

    class Layout {
        +Vec~Page~ pages
        +LayoutConfig config
    }

    class Page {
        +Vec~LayoutElement~ elements
    }

    Document --> Block
    Block --> Inline
    Inline --> InlineStyle
    Layout --> Page
    Page --> LayoutElement
    LayoutElement --> LayoutElementType
```

---

**Generated:** 2026-03-25
**Project:** md2pdf - Markdown to PDF Converter
**Repository:** https://github.com/user/md2pdf
