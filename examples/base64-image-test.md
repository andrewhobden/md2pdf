# Base64 Embedded Image Test

This document tests support for base64 data URI images embedded directly in Markdown — no external files required.

## Block Image

The image below is encoded entirely in the Markdown source as a `data:image/png;base64,...` URI:

![Colorful gradient with orange stripe](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAHgAAABQCAIAAABd+SbeAAAA90lEQVR4nO3cwQnDMBQFwa9E5aecdJYCZHANZi+ZORjji+GxR6E1852ZNWfNmft5v/hynv2y5zUE9ryL36DoiKIjio4oOqLoiKIjio4oOqLoiKIjio4oOqLoiKIjio4oOqLoiKIjio4oOqLoiKIjio4oOqLoiKIjio6s86l+9d/0HDF0xNARQ0cMHTF0xNARQ0cMHTF0xNARQ0cMHTF0xNARQ0cMHTF0xNARQ0f2+rnq5yRX/TjXkXCuI6LoiKIjio4oOqLoiKIjio4oOqLoiKIjio4oOqLoiKIjio4oOqLoiKIjio4oOqLoiKIjio4oOqLoiKKncQFaQstgkUCtCQAAAABJRU5ErkJggg==)

## Inline Image in a Paragraph

Images can also appear inline within text. Here is a small green square embedded directly: ![green square](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAIAAABLbSncAAAAFElEQVR4nGNk2BLAgA0wYRUdtBIAz9ABFE+in0gAAAAASUVORK5CYII=) — notice how it sits within the line.

## Fallback for Missing Files

For comparison, this is a regular file-path image that doesn't exist — it falls back to alt text:

![missing image](images/does-not-exist.png)

## Summary

- **Base64 block image** above: decoded from the data URI and embedded in the PDF
- **Base64 inline image**: decoded and placed inline with text
- **Missing file image**: shows alt text fallback as expected
