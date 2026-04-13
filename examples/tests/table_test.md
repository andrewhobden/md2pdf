# Advanced Table Test

This document extensively tests table rendering capabilities.

## 1. Basic Tables

### Simple 2x2 Table
| Header 1 | Header 2 |
|----------|----------|
| Cell 1   | Cell 2   |
| Cell 3   | Cell 4   |

### Simple 3x3 Table
| Name | Age | Country |
|------|-----|---------|
| Alice | 30 | USA |
| Bob | 25 | UK |
| Charlie | 35 | Canada |

---

## 2. Column Alignment

| Left | Center | Right |
|:-----|:------:|------:|
| L1 | C1 | R1 |
| L2 | C2 | R2 |
| L3 | C3 | R3 |
| This is left aligned | This is centered | This is right aligned |
| Short | Medium text | Very long text here |

---

## 3. Tables with Inline Formatting

| Feature | Example | Supported |
|---------|---------|:---------:|
| **Bold** | `**bold**` | ✅ |
| *Italic* | `*italic*` | ✅ |
| ~~Strike~~ | `~~strike~~` | ✅ |
| `Code` | `` `code` `` | ✅ |
| ***Bold+Italic*** | `***both***` | ✅ |

---

## 4. Tables with Links and Images

| Type | Content | Description |
|------|---------|-------------|
| Link | [GitHub](https://github.com) | External link |
| Link | [Google](https://google.com) | Search engine |
| Image | ![Icon](https://picsum.photos/50/50?random=12) | Small image |

---

## 5. Wide Tables

| Col1 | Col2 | Col3 | Col4 | Col5 | Col6 | Col7 | Col8 |
|------|------|------|------|------|------|------|------|
| A1 | B1 | C1 | D1 | E1 | F1 | G1 | H1 |
| A2 | B2 | C2 | D2 | E2 | F2 | G2 | H2 |
| A3 | B3 | C3 | D3 | E3 | F3 | G3 | H3 |

---

## 6. Long Tables

| ID | Name | Description |
|----|------|-------------|
| 1 | Item One | First item description |
| 2 | Item Two | Second item description |
| 3 | Item Three | Third item description |
| 4 | Item Four | Fourth item description |
| 5 | Item Five | Fifth item description |
| 6 | Item Six | Sixth item description |
| 7 | Item Seven | Seventh item description |
| 8 | Item Eight | Eighth item description |
| 9 | Item Nine | Ninth item description |
| 10 | Item Ten | Tenth item description |
| 11 | Item Eleven | Eleventh item description |
| 12 | Item Twelve | Twelfth item description |
| 13 | Item Thirteen | Thirteenth item description |
| 14 | Item Fourteen | Fourteenth item description |
| 15 | Item Fifteen | Fifteenth item description |
| 16 | Item Sixteen | Sixteenth item description |
| 17 | Item Seventeen | Seventeenth item description |
| 18 | Item Eighteen | Eighteenth item description |
| 19 | Item Nineteen | Nineteenth item description |
| 20 | Item Twenty | Twentieth item description |

---

## 7. Tables with Long Content

| Column | Content |
|--------|---------|
| Short | This is a relatively short cell |
| Medium | This is a medium length cell with enough text to wrap to multiple lines in the PDF output |
| Long | Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. |
| Very Long | Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum. |

---

## 8. Complex Content Table

| Feature | Syntax | Example | Notes |
|---------|--------|---------|-------|
| Headers | `# H1` to `###### H6` | # Heading | Six levels |
| Lists | `- item` or `1. item` | - Item<br>- Item | Unordered/ordered |
| Links | `[text](url)` | [Link](https://example.com) | Inline links |
| Images | `![alt](url)` | ![Img](https://picsum.photos/30/30?random=18) | Alt text |
| Code | `` `code` `` | `const x = 1;` | Inline code |
| Bold | `**text**` | **bold** | Strong emphasis |
| Italic | `*text*` | *italic* | Emphasis |

---

## 9. Numeric Data Table

| Year | Revenue ($M) | Profit ($M) | Margin (%) | Growth (%) |
|-----:|-------------:|------------:|-----------:|-----------:|
| 2019 | 100.5 | 15.2 | 15.1 | - |
| 2020 | 125.3 | 20.1 | 16.0 | 24.7 |
| 2021 | 156.8 | 28.5 | 18.2 | 25.1 |
| 2022 | 198.4 | 38.9 | 19.6 | 26.5 |
| 2023 | 245.7 | 52.3 | 21.3 | 23.8 |

---

## 10. Table with Special Characters

| Symbol | Name | HTML Entity | Unicode |
|:------:|------|-------------|---------|
| © | Copyright | `&copy;` | U+00A9 |
| ® | Registered | `&reg;` | U+00AE |
| ™ | Trademark | `&trade;` | U+2122 |
| → | Right Arrow | `&rarr;` | U+2192 |
| ← | Left Arrow | `&larr;` | U+2190 |
| ✓ | Check Mark | - | U+2713 |
| ✗ | X Mark | - | U+2717 |
| ★ | Star | - | U+2605 |
| ♠ | Spade | `&spades;` | U+2660 |
| ♣ | Club | `&clubs;` | U+2663 |

---

## 11. Programming Language Comparison Table

| Language | Typing | Paradigm | Performance | Use Case |
|----------|:------:|----------|:-----------:|----------|
| **JavaScript** | Dynamic | Multi-paradigm | ⭐⭐⭐ | Web development |
| **Python** | Dynamic | Multi-paradigm | ⭐⭐ | Data science, scripting |
| **Rust** | Static | Multi-paradigm | ⭐⭐⭐⭐⭐ | Systems programming |
| **Java** | Static | OOP | ⭐⭐⭐⭐ | Enterprise applications |
| **Go** | Static | Procedural | ⭐⭐⭐⭐ | Backend services |
| **C++** | Static | Multi-paradigm | ⭐⭐⭐⭐⭐ | Game dev, systems |
| **TypeScript** | Static | Multi-paradigm | ⭐⭐⭐ | Large-scale web apps |
| **Swift** | Static | Multi-paradigm | ⭐⭐⭐⭐ | iOS development |

---

## 12. Table with Code Examples

| Language | Hello World |
|----------|-------------|
| JavaScript | `console.log("Hello, World!");` |
| Python | `print("Hello, World!")` |
| Rust | `println!("Hello, World!");` |
| Go | `fmt.Println("Hello, World!")` |
| Ruby | `puts "Hello, World!"` |
| C | `printf("Hello, World!\n");` |

---

## 13. Empty Cells Test

| A | B | C |
|---|---|---|
| Filled | | Filled |
| | Empty | |
| All | Three | Filled |
| | | All empty |

---

## 14. Minimal Table

| A |
|---|
| 1 |

---

## 15. Table in Blockquote

> Here's a table inside a blockquote:
>
> | Item | Value |
> |------|------:|
> | Apple | $1.50 |
> | Banana | $0.75 |
> | Orange | $1.25 |

---

## 16. Table in List

1. First item
2. Second item with table:

| Column 1 | Column 2 |
|----------|----------|
| Data 1 | Data 2 |
| Data 3 | Data 4 |

3. Third item

---

**End of table tests.**
