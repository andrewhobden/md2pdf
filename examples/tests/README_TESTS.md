# mdpdf Test Suite - README

This directory contains comprehensive test files to evaluate mdpdf's capabilities.

## Test Files Overview

### 1. **mdpdf_test_spec.md**
**Purpose:** Specification document
**Contains:** Complete checklist of all features that should be tested
**Use:** Reference document to verify test coverage

### 2. **comprehensive_test.md**
**Purpose:** All-in-one test covering major features
**Contains:**
- Text formatting (bold, italic, strikethrough)
- All heading levels (H1-H6)
- Lists (unordered, ordered, task lists, nested)
- Links (inline, reference, auto)
- Remote images
- Code blocks with syntax highlighting (JavaScript, Python, Rust, Shell)
- Tables (simple, aligned, complex)
- Blockquotes (simple, nested, GitHub alerts)
- Horizontal rules
- Inline HTML elements
- Emoji and Unicode characters
- Mixed nested content

**Run this first** to get a general sense of mdpdf capabilities.

### 3. **table_test.md**
**Purpose:** Extensive table rendering tests
**Contains:**
- Simple tables (2x2, 3x3)
- Column alignment (left, center, right)
- Tables with formatting (bold, italic, code, links)
- Wide tables (8+ columns)
- Long tables (20+ rows)
- Tables with long content
- Numeric data tables
- Special characters in tables
- Tables with code examples
- Empty cells
- Minimal tables
- Tables in blockquotes and lists

### 4. **code_blocks_test.md**
**Purpose:** Code syntax highlighting and formatting
**Contains:**
- JavaScript, Python, Rust, Go, Java, C++ examples
- HTML, CSS, SQL
- Bash, PowerShell scripts
- YAML, JSON, TOML configuration files
- Markdown, LaTeX
- Regular expressions
- Special characters in code
- Very long code lines
- Indented code blocks
- Inline code mixed with text

### 5. **html_elements_test.md**
**Purpose:** HTML element support in Markdown
**Contains:**
- Inline formatting (strong, em, u, s, del, mark)
- Subscript and superscript (H₂O, E=mc²)
- Code elements (code, kbd, pre)
- Colored text with span styles
- HTML links and images
- Block-level HTML (div, p, blockquote)
- HTML lists (ul, ol)
- HTML tables
- HTML headings
- Line breaks and horizontal rules
- Nested HTML
- Mixed Markdown and HTML
- HTML entities (&copy;, &reg;, etc.)
- Definition lists (dl, dt, dd)
- Semantic HTML5 elements

### 6. **edge_cases_stress_test.md**
**Purpose:** Test edge cases and unusual scenarios
**Contains:**
- Empty elements
- 20-level list nesting
- 10-level blockquote nesting
- Consecutive formatting without spaces
- Very long lines (1000+ characters)
- Very long words
- Very long URLs
- Unicode stress test (Chinese, Arabic, Hebrew, emoji)
- Special characters and symbols
- Malformed syntax (unclosed tags)
- Code blocks with backticks inside
- Table edge cases
- Link edge cases
- Image edge cases
- HTML edge cases
- Mixed content chaos
- Whitespace variations
- 100-item lists

### 7. **images_diagrams_test.md**
**Purpose:** Image formats and ASCII diagrams
**Contains:**
- Remote images (various sizes and aspect ratios)
- Inline SVG (circle, gradient, star, charts)
- Data URL images (base64 PNG and SVG)
- Multiple images in sequence
- Images in lists, blockquotes, tables
- Clickable images (wrapped in links)
- ASCII art diagrams:
  - Box diagrams
  - Flow diagrams
  - Network diagrams
  - Sequence diagrams
  - Entity relationship diagrams
  - Tree structures
  - Process flows
  - Architecture diagrams
  - State machines
  - Timelines
  - Server racks
  - Dashboards
  - Bar charts and line graphs

### 8. **mermaid_diagrams_test.md**
**Purpose:** Test Mermaid diagram support (if available)
**Contains:**
- Flowcharts (simple and complex with subgraphs)
- Sequence diagrams
- Class diagrams
- State diagrams
- Entity relationship diagrams
- Gantt charts
- Pie charts
- Git graphs
- User journey maps
- Requirement diagrams
- Mindmaps
- Timelines
- Quadrant charts
- C4 architecture diagrams
- Sankey diagrams
- XY charts
- ASCII fallback diagrams

**Note:** Mermaid support depends on the Markdown processor. These may render as code blocks if not supported.

## How to Test

### Quick Test
```bash
# Test basic functionality
mdpdf tests/comprehensive_test.md -o output/comprehensive.pdf
```

### Full Test Suite
```bash
# Create output directory
mkdir -p output

# Test all files
mdpdf tests/comprehensive_test.md -o output/comprehensive.pdf
mdpdf tests/table_test.md -o output/tables.pdf
mdpdf tests/code_blocks_test.md -o output/code.pdf
mdpdf tests/html_elements_test.md -o output/html.pdf
mdpdf tests/edge_cases_stress_test.md -o output/edge_cases.pdf
mdpdf tests/images_diagrams_test.md -o output/images.pdf
mdpdf tests/mermaid_diagrams_test.md -o output/mermaid.pdf
```

### Test with Different Configurations
```bash
# Test different page sizes
mdpdf tests/comprehensive_test.md -o output/a4.pdf --page-size a4
mdpdf tests/comprehensive_test.md -o output/letter.pdf --page-size letter

# Test different margins
mdpdf tests/comprehensive_test.md -o output/margins.pdf --margin 0.5in

# Test different fonts
mdpdf tests/comprehensive_test.md -o output/font.pdf --font-size 12
```

## What to Check in Output PDFs

### Visual Quality
- [ ] Text is readable and properly formatted
- [ ] Code blocks have syntax highlighting
- [ ] Tables are properly aligned
- [ ] Images render correctly
- [ ] Emoji display properly
- [ ] Special characters render correctly

### Layout
- [ ] Page breaks occur at appropriate places
- [ ] Margins are consistent
- [ ] Headers/footers (if configured)
- [ ] No content overflow or clipping
- [ ] Nested elements maintain proper indentation

### Functionality
- [ ] Links are clickable
- [ ] Internal anchors work
- [ ] Table of contents (if generated)
- [ ] Page numbering (if enabled)

### Performance
- [ ] Conversion speed is acceptable
- [ ] PDF file size is reasonable
- [ ] Memory usage during conversion

## Known Limitations to Test

1. **Mermaid Diagrams:** May not be supported - check if they render as images or code blocks
2. **Local Images:** Testing with remote URLs; local file support may vary
3. **Complex HTML:** Some advanced HTML/CSS may not render
4. **Math Equations:** Support may be limited
5. **Deep Nesting:** Very deep nesting (20+ levels) may have rendering issues

## Reporting Issues

If you find issues while testing, document:
1. **Test file name** and section
2. **Expected behavior**
3. **Actual behavior**
4. **PDF screenshot** if applicable
5. **Command used** (with all flags)
6. **mdpdf version**

## Test Priority

**High Priority** (test these first):
1. `comprehensive_test.md` - Overall functionality
2. `code_blocks_test.md` - Code rendering (often used)
3. `table_test.md` - Table formatting (commonly needed)

**Medium Priority:**
4. `html_elements_test.md` - HTML support
5. `images_diagrams_test.md` - Image handling

**Low Priority** (advanced features):
6. `edge_cases_stress_test.md` - Edge cases
7. `mermaid_diagrams_test.md` - Advanced diagrams

## Success Criteria

mdpdf passes testing if:
- ✅ All basic Markdown features render correctly
- ✅ Code blocks have proper formatting and highlighting
- ✅ Tables are readable and properly aligned
- ✅ Images display correctly (remote URLs)
- ✅ PDF is well-formatted and usable
- ✅ No crashes or errors during conversion
- ⚠️ Advanced features (Mermaid, complex HTML) are bonus

Good luck testing! 🚀
