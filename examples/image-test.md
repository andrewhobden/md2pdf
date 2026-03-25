# Image Support Test Document

This document demonstrates **md2pdf's** image embedding capabilities with various examples.

## 1. Block-Level Images

Block-level images appear as standalone elements, similar to paragraphs.

### Large Image Example

![Red rectangular image](images/red-rect.png)

The image above should be scaled to fit within the page margins while maintaining its aspect ratio.

### Wide Image Example

![Blue wide image demonstrating horizontal scaling](images/blue-rect.png)

This wider image demonstrates how md2pdf handles images with different aspect ratios.

## 2. Inline Images

You can also embed images inline within text, like this: ![Small icon](images/small-icon.png) which appears within the paragraph flow.

Here's another example with multiple inline images: ![Icon 1](images/small-icon.png) and ![Icon 2](images/small-icon.png) appearing in the same sentence.

## 3. Images with Descriptive Alt Text

![A green square image used for testing color rendering and aspect ratio preservation](images/green-square.png)

The alt text above provides a detailed description of the image, which serves as:
- Accessibility information
- Fallback text if the image fails to load
- Context for screen readers

## 4. Multiple Images in Sequence

When you need to display several images, they can be placed one after another:

![Red rectangle](images/red-rect.png)

![Blue wide rectangle](images/blue-rect.png)

![Green square](images/green-square.png)

## 5. Images in Lists

Images can also be embedded within list items:

- **First item** with an image:
  ![Red image in list](images/red-rect.png)

- **Second item** with text before the image
  Some descriptive text here.
  ![Blue image in list](images/blue-rect.png)

- **Third item** with inline image: ![Small icon](images/small-icon.png) embedded in text

## 6. Mixed Content

You can mix images with other markdown elements:

### Code Block Followed by Image

```rust
fn load_image(path: &str) -> Result<Image> {
    image::open(path)
}
```

![Green square showing code output](images/green-square.png)

### Blockquote with Image Reference

> "A picture is worth a thousand words"
>
> ![Visual representation](images/blue-rect.png)

### Table with Image Reference

| Feature | Status | Example |
|---------|--------|---------|
| PNG Support | ✅ Supported | ![Icon](images/small-icon.png) |
| JPEG Support | ✅ Supported | See examples above |
| Scaling | ✅ Automatic | Maintains aspect ratio |

## 7. Image Error Handling

If an image path is invalid, md2pdf displays the alt text as fallback:

![This image does not exist - you should see this alt text instead](images/nonexistent-image.png)

The above image path is intentionally broken to demonstrate the fallback behavior.

## 8. Mermaid Diagram (Special Image Support)

md2pdf has special support for Mermaid diagrams, which are automatically rendered as images:

```mermaid
graph LR
    A[Load MD File] --> B[Parse Markdown]
    B --> C[Build AST]
    C --> D[Layout Elements]
    D --> E[Render PDF]
    E --> F[Output File]

    style A fill:#FF6B6B
    style F fill:#4ECDC4
```

The Mermaid diagram above is converted to an image during PDF generation (requires `mermaid-cli`).

## 9. Image Path Types

md2pdf supports both relative and absolute image paths:

- **Relative paths**: `images/red-rect.png` (relative to the markdown file)
- **Absolute paths**: `/Users/username/Pictures/image.png` (full system path)

### Relative Path Example

![Relative path image](images/green-square.png)

## 10. Technical Details

### Supported Image Formats

md2pdf supports all formats provided by the `image` crate:

- PNG (Portable Network Graphics)
- JPEG/JPG (Joint Photographic Experts Group)
- GIF (Graphics Interchange Format)
- BMP (Bitmap)
- TIFF (Tagged Image File Format)
- WebP (Web Picture format)
- ICO (Icon files)
- PNM (Portable Any Map)

### Scaling Behavior

Images are automatically scaled according to these rules:

1. **Inline images** (within paragraphs): Maximum height of 200 points
2. **Block images** (standalone): Maximum height of 300 points
3. **Aspect ratio**: Always preserved during scaling
4. **Page width**: Images never exceed the content width (page width minus margins)

### Example: Testing Different Sizes

Small icon (100x100): ![Small](images/small-icon.png)

Square image (300x300): ![Medium square](images/green-square.png)

Wide image (600x200): ![Wide](images/blue-rect.png)

Standard image (400x300): ![Standard](images/red-rect.png)

## Summary

This document demonstrates md2pdf's comprehensive image support, including:

- ✅ Block-level images
- ✅ Inline images within text
- ✅ Multiple image formats (PNG, JPEG, GIF, etc.)
- ✅ Automatic scaling with aspect ratio preservation
- ✅ Alt text fallback for missing images
- ✅ Images in lists, tables, and blockquotes
- ✅ Mermaid diagram rendering
- ✅ Both relative and absolute paths

All images are embedded directly in the PDF output for easy distribution and viewing.

---

**Test Document Generated:** 2026-03-25
**Project:** md2pdf - Markdown to PDF Converter
