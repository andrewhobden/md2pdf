# mdpdf Test Specification

This document enumerates all Markdown features and capabilities that should be tested in mdpdf.

## Text Formatting

- [ ] **Bold text** (`**bold**` or `__bold__`)
- [ ] *Italic text* (`*italic*` or `_italic_`)
- [ ] ***Bold and italic*** (`***both***`)
- [ ] ~~Strikethrough~~ (`~~strikethrough~~`)
- [ ] `Inline code` (`` `code` ``)
- [ ] Regular paragraph text
- [ ] Line breaks and spacing
- [ ] Horizontal rules (`---` or `***`)

## Headings

- [ ] # Heading 1
- [ ] ## Heading 2
- [ ] ### Heading 3
- [ ] #### Heading 4
- [ ] ##### Heading 5
- [ ] ###### Heading 6

## Lists

### Unordered Lists
- [ ] Simple unordered list
- [ ] Nested unordered lists (2-3 levels)
- [ ] Deep nesting (5+ levels)
- [ ] Mixed content in list items

### Ordered Lists
- [ ] Simple ordered list
- [ ] Nested ordered lists
- [ ] Mixed ordered/unordered nesting

### Task Lists
- [ ] Unchecked tasks
- [ ] Checked tasks
- [ ] Nested task lists

### Definition Lists
- [ ] Term and definition pairs
- [ ] Multiple definitions per term

## Links

- [ ] Inline links: `[text](url)`
- [ ] Reference links: `[text][ref]`
- [ ] Auto-links: `<http://example.com>`
- [ ] Internal anchor links: `[link](#heading)`
- [ ] Links with titles: `[text](url "title")`

## Images

- [ ] Local images: `![alt](local.png)`
- [ ] Remote images: `![alt](https://...)`
- [ ] Data URL images (base64)
- [ ] SVG images
- [ ] Images with alt text
- [ ] Image sizing/dimensions

## Code Blocks

- [ ] Fenced code blocks with language
- [ ] Syntax highlighting (JavaScript, Python, Rust, etc.)
- [ ] Code blocks without language
- [ ] Indented code blocks
- [ ] Code blocks with long lines
- [ ] Code blocks with special characters

## Tables

- [ ] Simple tables
- [ ] Tables with alignment (left, center, right)
- [ ] Tables with complex content
- [ ] Tables with code blocks in cells
- [ ] Tables with links and images
- [ ] Wide tables (many columns)
- [ ] Long tables (many rows)

## Blockquotes

- [ ] Simple blockquotes
- [ ] Nested blockquotes
- [ ] Blockquotes with other elements
- [ ] GitHub-style alerts:
  - [ ] `[!NOTE]`
  - [ ] `[!TIP]`
  - [ ] `[!IMPORTANT]`
  - [ ] `[!WARNING]`
  - [ ] `[!CAUTION]`

## Math Expressions

- [ ] Inline math: `$x^2$`
- [ ] Block math: `$$...$$`
- [ ] Complex equations
- [ ] Math symbols and Greek letters

## HTML Elements

### Inline HTML
- [ ] `<strong>`, `<b>`, `<em>`, `<i>`
- [ ] `<u>`, `<s>`, `<del>`, `<mark>`
- [ ] `<sup>`, `<sub>`
- [ ] `<code>`, `<kbd>`, `<pre>`
- [ ] `<a href="">`, `<img src="">`
- [ ] `<span>` with attributes
- [ ] Color: `<span style="color: red">`

### Block HTML
- [ ] `<div>` containers
- [ ] `<p>` paragraphs
- [ ] `<blockquote>`
- [ ] `<h1>` through `<h6>`
- [ ] `<ul>`, `<ol>`, `<li>`
- [ ] `<table>`, `<tr>`, `<td>`, `<th>`
- [ ] `<br>`, `<hr>`

## Special Features

- [ ] Emoji: 😀 🎉 ⭐ 🚀
- [ ] Unicode characters: ©, ®, ™, →, ⇒
- [ ] Special symbols: •, ‣, ⁂
- [ ] Bidirectional text (RTL/LTR)
- [ ] Mixed languages (English, 中文, العربية, עברית)
- [ ] Footnotes (if supported)
- [ ] Table of contents (if supported)

## Layout & Formatting

- [ ] Page breaks
- [ ] Headers and footers (via config)
- [ ] Custom margins (via config)
- [ ] Custom page sizes (via config)
- [ ] Custom fonts (via config)
- [ ] Font sizes (via config)

## Edge Cases

- [ ] Very long documents (100+ pages)
- [ ] Very long lines (1000+ characters)
- [ ] Deeply nested structures
- [ ] Malformed Markdown
- [ ] Mixed Markdown and HTML
- [ ] Special characters needing escape
- [ ] Empty elements
- [ ] Consecutive formatting
- [ ] Overlapping HTML tags

## Performance Tests

- [ ] Small files (< 1KB)
- [ ] Medium files (10-100KB)
- [ ] Large files (1MB+)
- [ ] Many images (50+)
- [ ] Complex tables (100+ rows)
- [ ] Deep nesting (10+ levels)

## Output Quality

- [ ] Font rendering
- [ ] Image quality
- [ ] Table layout
- [ ] Code syntax highlighting colors
- [ ] Spacing and margins
- [ ] Line heights
- [ ] Page breaks in appropriate places
- [ ] Link appearance and underlines

---

**Testing Strategy:**
1. Create individual test files for each category
2. Create combined test files with multiple features
3. Test edge cases and error conditions
4. Verify PDF output quality
5. Test configuration options
6. Performance benchmarking
