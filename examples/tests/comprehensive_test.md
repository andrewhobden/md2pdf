# Comprehensive mdpdf Test Document

This document tests all major Markdown features supported by mdpdf.

## 1. Text Formatting

This is a paragraph with **bold text**, *italic text*, ***bold and italic***, and ~~strikethrough~~.

You can also use `inline code` within paragraphs. Here's some text with <mark>highlighted</mark> content using HTML.

Mathematical notation: E = mc<sup>2</sup>, H<sub>2</sub>O, and keyboard shortcuts like <kbd>Ctrl</kbd>+<kbd>C</kbd>.

---

## 2. Headings Hierarchy

### Level 3 Heading
#### Level 4 Heading
##### Level 5 Heading
###### Level 6 Heading

---

## 3. Lists

### Unordered List
- First item
- Second item
  - Nested item 2.1
  - Nested item 2.2
    - Deep nested 2.2.1
    - Deep nested 2.2.2
- Third item

### Ordered List
1. First step
2. Second step
3. Third step
   1. Sub-step 3.1
   2. Sub-step 3.2
4. Fourth step

### Task List
- [x] Completed task
- [x] Another completed task
- [ ] Incomplete task
- [ ] Todo item
  - [x] Nested completed
  - [ ] Nested incomplete

### Mixed List
1. Ordered item
   - Unordered nested
   - Another unordered
2. Another ordered
   1. Nested ordered
   2. Another nested ordered
      - Mixed nesting works!

---

## 4. Links

Here are different types of links:

- Inline link: [Visit OpenAI](https://www.openai.com)
- Link with title: [Google](https://www.google.com "Search Engine")
- Autolink: <https://github.com>
- Email link: <test@example.com>
- Internal link: [Back to top](#comprehensive-mdpdf-test-document)

---

## 5. Images

![Placeholder Image](https://picsum.photos/400/200?random=10)

![Another Image](https://picsum.photos/300/150?random=11)

---

## 6. Code Blocks

### JavaScript
```javascript
function fibonacci(n) {
  if (n <= 1) return n;
  return fibonacci(n - 1) + fibonacci(n - 2);
}

console.log(fibonacci(10)); // Output: 55
```

### Python
```python
def quicksort(arr):
    if len(arr) <= 1:
        return arr
    pivot = arr[len(arr) // 2]
    left = [x for x in arr if x < pivot]
    middle = [x for x in arr if x == pivot]
    right = [x for x in arr if x > pivot]
    return quicksort(left) + middle + quicksort(right)

print(quicksort([3, 6, 8, 10, 1, 2, 1]))
```

### Rust
```rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5];
    let sum: i32 = numbers.iter().sum();
    println!("Sum: {}", sum);
}
```

### Shell
```bash
#!/bin/bash
for i in {1..5}; do
  echo "Iteration $i"
  sleep 1
done
```

---

## 7. Tables

### Simple Table

| Name | Age | City |
|------|-----|------|
| Alice | 30 | New York |
| Bob | 25 | Los Angeles |
| Charlie | 35 | Chicago |

### Table with Alignment

| Left Aligned | Center Aligned | Right Aligned |
|:-------------|:--------------:|--------------:|
| Text | Text | Text |
| More text | Centered | 123 |
| Data | Info | 456.78 |

### Complex Table

| Feature | Supported | Notes |
|---------|:---------:|-------|
| **Bold** | ✅ | Works in tables |
| *Italic* | ✅ | Also works |
| `Code` | ✅ | Inline code too |
| [Links](https://example.com) | ✅ | Links work |
| ~~Strike~~ | ✅ | Strikethrough works |

---

## 8. Blockquotes

Simple blockquote:

> This is a blockquote.
> It can span multiple lines.
>
> And multiple paragraphs.

Nested blockquote:

> First level
> > Second level
> > > Third level
> >
> > Back to second level
>
> Back to first level

### GitHub-Style Alerts

> [!NOTE]
> This is a note. Use it to highlight important information.

> [!TIP]
> This is a helpful tip for users.

> [!IMPORTANT]
> This is important information that users should be aware of.

> [!WARNING]
> This is a warning about potential issues.

> [!CAUTION]
> This is a caution about dangerous operations.

---

## 9. Horizontal Rules

Three ways to create horizontal rules:

Method 1:
---

Method 2:
***

Method 3:
___

---

## 10. Inline HTML

Here's some <strong>strong HTML</strong>, <em>emphasized HTML</em>, and <u>underlined HTML</u>.

You can use <span style="color: red">colored text</span> and <mark>highlighted text</mark>.

Chemical formula: H<sub>2</sub>O, and exponents: 2<sup>10</sup> = 1024.

---

## 11. Special Characters & Emoji

### Emoji
😀 😃 😄 😁 😆 😅 😂 🤣 🎉 🎊 🎈 🎁 🎂
🚀 🛸 ✈️ 🚁 🚂 🚗 🚕 🚙 🚌 🚎 🏎️ 🚓
❤️ 💛 💚  💙 💜 🖤 🤍 🤎 ⭐ ✨ 💫 ⚡

### Unicode Symbols
© Copyright
® Registered
™ Trademark
← → ↑ ↓ ↔ ↕
⇐ ⇒ ⇑ ⇓ ⇔
• Bullet
‣ Triangular bullet
✓ Check mark
✗ X mark
★ ☆ Stars

### Mathematical Symbols
± Plus-minus
× Multiplication
÷ Division
≠ Not equal
≤ ≥ Less/Greater than or equal
∞ Infinity
∑ Summation
∫ Integral
√ Square root
π Pi
α β γ δ Greek letters

---

## 12. Mixed Content Example

Here's a complex example combining multiple features:

1. **First item** with *emphasis*

   > A blockquote inside a list
   > with `inline code`

   ```javascript
   // Code block in a list
   const x = 42;
   ```

   | Column 1 | Column 2 |
   |----------|----------|
   | Data | More data |

2. **Second item** with a [link](https://example.com)

   - Nested list
   - With multiple items
     1. And ordered nesting
     2. Multiple levels

---

## 13. Edge Cases

### Long Lines
This is a very long line that should wrap properly in the PDF output. Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat.

### Consecutive Formatting
**Bold***Italic*~~Strike~~`Code`**Bold** with no spaces.

### Special Characters in Code
`<html>`, `&nbsp;`, `"quotes"`, `'apostrophes'`, `` `backticks` ``

### Empty Lines



Multiple empty lines above.

---

## Summary

This document has tested:
- ✅ Text formatting (bold, italic, strikethrough)
- ✅ Headings (H1-H6)
- ✅ Lists (unordered, ordered, task, nested)
- ✅ Links (inline, reference, auto)
- ✅ Images (remote URLs)
- ✅ Code blocks (multiple languages)
- ✅ Tables (simple, aligned, complex)
- ✅ Blockquotes (simple, nested, GitHub alerts)
- ✅ Horizontal rules
- ✅ Inline HTML
- ✅ Emoji and special characters
- ✅ Mixed nested content
- ✅ Edge cases

**End of comprehensive test document.**
