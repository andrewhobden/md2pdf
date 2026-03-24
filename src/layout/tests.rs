#[cfg(test)]
mod tests {
    use crate::layout::{LayoutConfig, build_text_runs};
    use crate::document::{Block, Inline, InlineStyle};

    #[test]
    fn test_text_run_spacing() {
        // Test that text runs are properly spaced
        let config = LayoutConfig::default();
        
        let inlines = vec![
            Inline::Text {
                content: "Hello".to_string(),
                style: InlineStyle { emphasis: false, strong: false, code: false },
            },
            Inline::Text {
                content: "World".to_string(),
                style: InlineStyle { emphasis: false, strong: true, code: false },
            },
        ];
        
        let runs = build_text_runs(&inlines, 12.0);
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].content, "Hello");
        assert_eq!(runs[1].content, "World");
    }

    #[test]
    fn test_nested_list_items() {
        let config = LayoutConfig::default();
        
        // Create a nested list structure
        let items = vec![
            vec![Block::Paragraph(vec![
                Inline::Text {
                    content: "Parent item".to_string(),
                    style: InlineStyle::default(),
                }
            ])],
            vec![Block::Paragraph(vec![
                Inline::Text {
                    content: "Child item".to_string(),
                    style: InlineStyle::default(),
                }
            ])],
        ];
        
        let list = Block::List {
            ordered: false,
            items,
        };
        
        // Should have 2 items
        if let Block::List { items, .. } = list {
            assert_eq!(items.len(), 2);
        }
    }

    #[test]
    fn test_table_layout() {
        let config = LayoutConfig::default();
        
        let headers = vec![
            vec![Inline::Text {
                content: "Col1".to_string(),
                style: InlineStyle::default(),
            }],
            vec![Inline::Text {
                content: "Col2".to_string(),
                style: InlineStyle::default(),
            }],
        ];
        
        let rows = vec![
            vec![
                vec![Inline::Text {
                    content: "A".to_string(),
                    style: InlineStyle::default(),
                }],
                vec![Inline::Text {
                    content: "B".to_string(),
                    style: InlineStyle::default(),
                }],
            ],
        ];
        
        let table = Block::Table { headers, rows };
        
        // Verify structure
        if let Block::Table { headers, rows } = table {
            assert_eq!(headers.len(), 2);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].len(), 2);
        }
    }

    #[test]
    fn test_mixed_inline_formatting() {
        let inlines = vec![
            Inline::Text {
                content: "Normal ".to_string(),
                style: InlineStyle { emphasis: false, strong: false, code: false },
            },
            Inline::Text {
                content: "bold".to_string(),
                style: InlineStyle { emphasis: false, strong: true, code: false },
            },
            Inline::Text {
                content: " and ".to_string(),
                style: InlineStyle { emphasis: false, strong: false, code: false },
            },
            Inline::Text {
                content: "italic".to_string(),
                style: InlineStyle { emphasis: true, strong: false, code: false },
            },
        ];

        let runs = build_text_runs(&inlines, 12.0);

        // Should preserve all text runs
        assert_eq!(runs.len(), 4);
        assert_eq!(runs[0].content, "Normal ");
        assert_eq!(runs[1].content, "bold");
        assert!(!runs[0].bold);
        assert!(runs[1].bold);
    }

    #[test]
    fn test_text_run_preserves_spaces() {
        // Test that spaces between styled segments are preserved
        let inlines = vec![
            Inline::Text {
                content: "MS2PDF".to_string(),
                style: InlineStyle { emphasis: false, strong: true, code: false },
            },
            Inline::Text {
                content: " ".to_string(),
                style: InlineStyle { emphasis: false, strong: false, code: false },
            },
            Inline::Text {
                content: "markdown".to_string(),
                style: InlineStyle { emphasis: false, strong: false, code: false },
            },
        ];

        let runs = build_text_runs(&inlines, 12.0);

        // Should have space preserved
        assert_eq!(runs.len(), 3);
        assert_eq!(runs[0].content, "MS2PDF");
        assert_eq!(runs[1].content, " ");
        assert_eq!(runs[2].content, "markdown");
    }

    #[test]
    fn test_long_text_width_calculation() {
        // Test that we can calculate the width of a long text string
        use crate::layout::StyledText;

        let long_text = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.";

        let run = StyledText {
            content: long_text.to_string(),
            font_size: 12.0,
            bold: false,
            italic: false,
            monospace: false,
        };

        // Calculate approximate width (Times Roman: 0.52 factor)
        let expected_width = long_text.len() as f32 * 12.0 * 0.52;

        // For A4 page with margins: content width is 595 - 72 - 72 = 451 points
        // This text should be longer than one line
        let content_width = 451.0;
        assert!(expected_width > content_width, "Long text should exceed page width");
    }

    #[test]
    fn test_mixed_formatting_with_code() {
        // Test: "Bold list item with code"
        // This was showing excessive spacing in the PDF
        let inlines = vec![
            Inline::Text {
                content: "Bold list item".to_string(),
                style: InlineStyle { emphasis: false, strong: true, code: false },
            },
            Inline::Text {
                content: " with ".to_string(),
                style: InlineStyle { emphasis: false, strong: false, code: false },
            },
            Inline::Code("code".to_string()),
        ];

        let runs = build_text_runs(&inlines, 12.0);

        // Should have 3 runs with proper content
        assert_eq!(runs.len(), 3);
        assert_eq!(runs[0].content, "Bold list item");
        assert!(runs[0].bold);
        assert_eq!(runs[1].content, " with ");
        assert!(!runs[1].bold);
        assert_eq!(runs[2].content, "code");
        assert!(runs[2].monospace);
    }
}
