# md2pdf Visual Comparison Test Suite

Automated visual comparison testing that compares md2pdf PDF output against GitHub's official markdown rendering using Claude Opus 4.5 vision analysis.

## Overview

This test suite:
1. Renders markdown files using GitHub's API (ground truth)
2. Generates PDFs using md2pdf
3. Converts both to PNG images
4. Uses Claude Opus 4.5 to identify rendering differences
5. Categorizes issues as: ACCEPTABLE, RENDERING_ISSUE, or UNSUPPORTED
6. Generates comprehensive reports in JSON, Markdown, and HTML formats

## Prerequisites

### Required Tools
- **Node.js** (v18+)
- **Rust/Cargo** - For running md2pdf
- **poppler-utils** - For PDF to PNG conversion
  - macOS: `brew install poppler`
  - Ubuntu: `apt-get install poppler-utils`

### Environment Variables
- `ANTHROPIC_API_KEY` (required) - Claude API key for visual comparisons
- `GITHUB_TOKEN` (optional) - GitHub token for higher API rate limits (5000/hr vs 60/hr)
- `VISUAL_TEST_DPI` (optional) - Image resolution in DPI (default: 150)

## Installation

```bash
cd tests/visual-comparison
npm install
```

## Usage

### Run Full Test Suite (all 71 files)
```bash
npm test
```

### Test Single File
```bash
npm test -- --filter="sample.md"
```

### Test Subset
```bash
npm test -- --filter="examples/tests/*.md"
```

### Force Fresh Render (ignore cache)
```bash
npm test -- --no-cache
```

### Adjust Concurrency
```bash
npm test -- --concurrency=10
```

### Custom DPI
```bash
npm test -- --dpi=300
```

## Output Structure

```
outputs/
├── pdfs/                    # Generated PDF files
├── images/
│   ├── github/             # GitHub rendering screenshots
│   └── md2pdf/             # PDF page screenshots
└── reports/
    ├── comparison-results.json      # Structured data
    ├── comparison-results.md        # Human-readable summary
    └── comparison-results.html      # Interactive web report
```

## Report Formats

### HTML Report (Primary)
Interactive web interface with:
- Summary statistics and charts
- Side-by-side comparison data
- Filterable by similarity score
- Color-coded issue categories
- Open: `outputs/reports/comparison-results.html`

### Markdown Report
Human-readable summary including:
- Overall statistics
- Top 10 issues to fix
- Files grouped by similarity
- Issue categorization

### JSON Report
Complete structured data for programmatic analysis:
- Similarity scores per file
- Detailed difference arrays
- Categorized issues
- Timestamps and metadata

## Issue Categories

### ACCEPTABLE
Minor differences that don't affect readability:
- Font family variations
- Small spacing differences (<5px)
- Color shade variations

### RENDERING_ISSUE
Bugs that need fixing in md2pdf:
- Missing or truncated text
- Malformed tables/lists
- Incorrect formatting
- Broken layout

### UNSUPPORTED
Features md2pdf doesn't implement:
- HTML tags in markdown
- GitHub-specific features (task lists, mentions)
- Mermaid diagrams
- Syntax highlighting

## Cost Estimation

Using Claude Opus 4.5:
- ~$0.15 per file (2 images)
- Full suite (71 files): ~$10-12
- Runtime: ~30-60 minutes for full suite

## Caching

The suite caches:
- GitHub API renderings (by content hash)
- Generated PDFs
- PNG conversions

Use `--no-cache` to force regeneration.

## Troubleshooting

### "ANTHROPIC_API_KEY not found"
```bash
export ANTHROPIC_API_KEY=your-key-here
```

### "pdftoppm not found"
Install poppler:
```bash
# macOS
brew install poppler

# Ubuntu/Debian
sudo apt-get install poppler-utils
```

### GitHub Rate Limit Exceeded
Get a GitHub token from https://github.com/settings/tokens and set:
```bash
export GITHUB_TOKEN=your-token-here
```

### Low Similarity Scores
Check the HTML report for specific issues. Common causes:
- Missing feature implementation
- Font/styling differences
- Layout calculation bugs

## Development

### Module Structure
- `runner.mjs` - Main orchestrator and CLI
- `github-renderer.mjs` - GitHub API + Playwright screenshot
- `pdf-generator.mjs` - md2pdf wrapper
- `image-converter.mjs` - PDF to PNG via pdftoppm
- `llm-comparator.mjs` - Claude Opus 4.5 integration
- `reporter.mjs` - Report generation (JSON/HTML/MD)

### Adding New Tests
Simply add `.md` files to the `examples/` directory. They will be automatically picked up on the next run.

## Expected Results

Initial baseline metrics:
- **Average Similarity**: 80-90% expected
- **Rendering Issues**: Identifies top bugs to fix
- **Unsupported Features**: Documents missing markdown features
- **Regression Detection**: Establishes quality baseline
