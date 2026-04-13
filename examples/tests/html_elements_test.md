# HTML Elements Test

This document tests HTML element rendering when embedded in Markdown.

## 1. Basic Inline Text Formatting

### Strong and Bold
- HTML strong: <strong>This is strong</strong>
- HTML b: <b>This is bold</b>
- Markdown: **This is bold**
- Mixed: **Markdown bold with <strong>nested HTML strong</strong>**

### Emphasis and Italic
- HTML em: <em>This is emphasized</em>
- HTML i: <i>This is italic</i>
- Markdown: *This is italic*
- Mixed: *Markdown italic with <em>nested HTML em</em>*

### Underline and Delete
- Underline: <u>This text is underlined</u>
- Strike: <s>This is strikethrough s tag</s>
- Delete: <del>This is deleted text</del>
- Markdown strike: ~~This is markdown strikethrough~~

### Mark (Highlight)
- Basic mark: <mark>This text is highlighted</mark>
- Mark with text: This is <mark>highlighted in yellow</mark> typically

---

## 2. Subscript and Superscript

### Scientific Formulas
- Water formula: H<sub>2</sub>O
- Carbon dioxide: CO<sub>2</sub>
- Sulfuric acid: H<sub>2</sub>SO<sub>4</sub>

### Mathematical Expressions
- Powers: 2<sup>8</sup> = 256
- Einstein: E = mc<sup>2</sup>
- Exponents: x<sup>2</sup> + y<sup>2</sup> = z<sup>2</sup>

### Mixed
- Complex: (a<sub>1</sub> + b<sub>2</sub>)<sup>n</sup>
- Footnote reference<sup>[1]</sup>

---

## 3. Code Elements

### Inline Code
- HTML code tag: <code>const x = 42;</code>
- Markdown code: `const y = 100;`
- Mixed: <code>function() { return `template literal`; }</code>

### Keyboard Input
- Save: <kbd>Ctrl</kbd>+<kbd>S</kbd>
- Copy: <kbd>Ctrl</kbd>+<kbd>C</kbd>
- Paste: <kbd>Ctrl</kbd>+<kbd>V</kbd>
- Quit: <kbd>Ctrl</kbd>+<kbd>Q</kbd>
- Mac: <kbd>⌘</kbd>+<kbd>C</kbd>

### Preformatted Text
<pre>
This is preformatted text.
    It preserves    spaces    and
        indentation.
Line breaks are also preserved.
</pre>

---

## 4. Span with Styles

### Colored Text
- Red text: <span style="color: red">This is red</span>
- Blue text: <span style="color: blue">This is blue</span>
- Green text: <span style="color: green">This is green</span>
- Custom RGB: <span style="color: rgb(255, 0, 255)">Magenta</span>
- Hex color: <span style="color: #ff6600">Orange</span>

### Background Colors
- Yellow highlight: <span style="background-color: yellow">Highlighted</span>
- Light blue: <span style="background-color: lightblue">Light blue background</span>

### Font Sizes (if supported)
- Large: <span style="font-size: 20px">Large text</span>
- Small: <span style="font-size: 10px">Small text</span>

---

## 5. Links and Anchors

### Standard Links
- HTML link: <a href="https://www.google.com">Google</a>
- Markdown link: [GitHub](https://github.com)
- Link with title: <a href="https://example.com" title="Example site">Example</a>

### Email Links
- Email: <a href="mailto:test@example.com">test@example.com</a>
- With subject: <a href="mailto:test@example.com?subject=Hello">Email with subject</a>

---

## 6. Images

### HTML Images
<img src="https://picsum.photos/300/200?random=13" alt="HTML Image">

### Markdown Images
![Markdown Image](https://picsum.photos/300/200?random=14)

### Image with Attributes
<img src="https://picsum.photos/400/100?random=15" alt="Wide image" width="400">

---

## 7. Block-Level HTML

### Divs
<div>
This is a div container.
It can contain multiple paragraphs.

And other content.
</div>

<div style="border: 1px solid black; padding: 10px;">
A div with border and padding (if styles are supported).
</div>

### HTML Paragraphs
<p>This is an HTML paragraph.</p>
<p>This is another paragraph with <strong>bold</strong> and <em>italic</em> text.</p>

### Blockquotes
<blockquote>
This is an HTML blockquote.
It can span multiple lines.
</blockquote>

---

## 8. Lists (HTML)

### Unordered List
<ul>
  <li>First item</li>
  <li>Second item</li>
  <li>Third item
    <ul>
      <li>Nested item 1</li>
      <li>Nested item 2</li>
    </ul>
  </li>
  <li>Fourth item</li>
</ul>

### Ordered List
<ol>
  <li>First step</li>
  <li>Second step</li>
  <li>Third step
    <ol>
      <li>Sub-step A</li>
      <li>Sub-step B</li>
    </ol>
  </li>
  <li>Fourth step</li>
</ol>

---

## 9. HTML Tables

### Basic HTML Table
<table>
  <tr>
    <th>Header 1</th>
    <th>Header 2</th>
    <th>Header 3</th>
  </tr>
  <tr>
    <td>Row 1, Col 1</td>
    <td>Row 1, Col 2</td>
    <td>Row 1, Col 3</td>
  </tr>
  <tr>
    <td>Row 2, Col 1</td>
    <td>Row 2, Col 2</td>
    <td>Row 2, Col 3</td>
  </tr>
</table>

### Table with Styles
<table border="1">
  <thead>
    <tr>
      <th>Name</th>
      <th>Age</th>
      <th>City</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong>Alice</strong></td>
      <td>30</td>
      <td><em>New York</em></td>
    </tr>
    <tr>
      <td><strong>Bob</strong></td>
      <td>25</td>
      <td><em>Los Angeles</em></td>
    </tr>
  </tbody>
</table>

---

## 10. Headings (HTML)

<h1>HTML Heading 1</h1>
<h2>HTML Heading 2</h2>
<h3>HTML Heading 3</h3>
<h4>HTML Heading 4</h4>
<h5>HTML Heading 5</h5>
<h6>HTML Heading 6</h6>

---

## 11. Line Breaks and Horizontal Rules

### Line Breaks
Line 1<br>
Line 2<br>
Line 3

Paragraph with<br>multiple<br>breaks.

### Horizontal Rules
Before HR
<hr>
After HR

Another paragraph
<hr>
And another

---

## 12. Nested HTML

### Complex Nesting
<div>
  <h3>Container Title</h3>
  <p>This is a <strong>paragraph</strong> with <em>multiple</em> <u>formatting</u> options.</p>
  <ul>
    <li>Item with <code>code</code></li>
    <li>Item with <mark>highlight</mark></li>
    <li>Item with <a href="#">link</a></li>
  </ul>
  <p>Mathematical: E = mc<sup>2</sup>, H<sub>2</sub>O</p>
</div>

---

## 13. Mixed Markdown and HTML

This paragraph uses **markdown bold**, *markdown italic*, and <u>HTML underline</u> together.

Here's a list mixing both:
- Markdown item with <strong>HTML strong</strong>
- **Markdown bold** with <em>HTML em</em>
- <code>HTML code</code> with `markdown code`
- <span style="color: red">Colored</span> **bold** *italic* text

---

## 14. Special HTML Entities

### Common Entities
- Less than: &lt;
- Greater than: &gt;
- Ampersand: &amp;
- Quote: &quot;
- Apostrophe: &apos;
- Non-breaking space: Hello&nbsp;World
- Copyright: &copy;
- Registered: &reg;
- Trademark: &trade;

### Arrows and Symbols
- Left arrow: &larr;
- Right arrow: &rarr;
- Up arrow: &uarr;
- Down arrow: &darr;
- Left-right arrow: &harr;
- Double right arrow: &rArr;

### Math Symbols
- Plus-minus: &plusmn;
- Multiplication: &times;
- Division: &divide;
- Not equal: &ne;
- Less than or equal: &le;
- Greater than or equal: &ge;
- Infinity: &infin;

---

## 15. Definitions and Descriptions

<dl>
  <dt>HTML</dt>
  <dd>HyperText Markup Language - the standard markup language for web pages</dd>

  <dt>CSS</dt>
  <dd>Cascading Style Sheets - used for styling HTML documents</dd>

  <dt>JavaScript</dt>
  <dd>A programming language for web development</dd>
  <dd>Also known as ECMAScript</dd>
</dl>

---

## 16. Abbreviations and Citations

### Abbreviations
- <abbr title="HyperText Markup Language">HTML</abbr>
- <abbr title="Cascading Style Sheets">CSS</abbr>
- <abbr title="JavaScript">JS</abbr>

### Citations
<cite>The Elements of Typographic Style</cite> by Robert Bringhurst

<q>This is a short quotation</q> with q tag.

---

## 17. Details and Summary (if supported)

<details>
  <summary>Click to expand</summary>
  <p>This content is hidden by default.</p>
  <p>It can contain multiple paragraphs.</p>
  <ul>
    <li>And lists</li>
    <li>And other elements</li>
  </ul>
</details>

---

## 18. Forms Elements (basic rendering)

<form>
  <label for="name">Name:</label>
  <input type="text" id="name" name="name" value="John Doe">
  <br>
  <label for="email">Email:</label>
  <input type="email" id="email" name="email" value="john@example.com">
  <br>
  <input type="checkbox" id="subscribe" name="subscribe" checked>
  <label for="subscribe">Subscribe to newsletter</label>
  <br>
  <button type="submit">Submit</button>
</form>

---

## 19. Semantic HTML5

<article>
  <header>
    <h2>Article Title</h2>
    <p>By <strong>Author Name</strong> on <time datetime="2024-01-15">January 15, 2024</time></p>
  </header>
  <section>
    <p>This is the article content.</p>
  </section>
  <footer>
    <p>Tags: <span>HTML</span>, <span>Tutorial</span></p>
  </footer>
</article>

---

## 20. Complex Mixed Content

<div>
  <h3>Dashboard Statistics</h3>

  <table>
    <tr>
      <td><strong>Users</strong></td>
      <td><code>1,234</code></td>
      <td><span style="color: green">↑ 12%</span></td>
    </tr>
    <tr>
      <td><strong>Revenue</strong></td>
      <td><code>$45,678</code></td>
      <td><span style="color: red">↓ 3%</span></td>
    </tr>
    <tr>
      <td><strong>Conversions</strong></td>
      <td><code>8.5%</code></td>
      <td><span style="color: green">↑ 1.2%</span></td>
    </tr>
  </table>

  <p>
    <small>Data as of <time>2024-01-15</time></small>
  </p>
</div>

---

**End of HTML elements test.**
