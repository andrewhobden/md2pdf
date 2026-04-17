#!/usr/bin/env node

import { glob } from 'glob';
import { basename, join, resolve, dirname } from 'path';
import { fileURLToPath } from 'url';
import pLimit from 'p-limit';
import { renderGithubMarkdown, checkRateLimit } from './github-renderer.mjs';
import { generatePdf, checkCargoAvailable } from './pdf-generator.mjs';
import { getFirstPagePng, checkPdftoppmAvailable } from './image-converter.mjs';
import { batchCompare } from './llm-comparator.mjs';
import { generateAllReports } from './reporter.mjs';

const __dirname = dirname(fileURLToPath(import.meta.url));
const PROJECT_ROOT = resolve(__dirname, '../..');
const EXAMPLES_DIR = join(PROJECT_ROOT, 'examples');
const OUTPUTS_DIR = join(__dirname, 'outputs');

const PDFS_DIR = join(OUTPUTS_DIR, 'pdfs');
const GITHUB_IMAGES_DIR = join(OUTPUTS_DIR, 'images/github');
const MD2PDF_IMAGES_DIR = join(OUTPUTS_DIR, 'images/md2pdf');
const REPORTS_DIR = join(OUTPUTS_DIR, 'reports');

// Configuration
const DEFAULT_CONCURRENCY = 5;
const DEFAULT_DPI = parseInt(process.env.VISUAL_TEST_DPI || '150', 10);

/**
 * Parse command line arguments
 */
function parseArgs() {
  const args = process.argv.slice(2);
  const options = {
    filter: null,
    noCache: false,
    concurrency: DEFAULT_CONCURRENCY,
    dpi: DEFAULT_DPI
  };

  for (let i = 0; i < args.length; i++) {
    const arg = args[i];

    if (arg.startsWith('--filter=')) {
      options.filter = arg.split('=')[1];
    } else if (arg === '--no-cache') {
      options.noCache = true;
    } else if (arg.startsWith('--concurrency=')) {
      options.concurrency = parseInt(arg.split('=')[1], 10);
    } else if (arg.startsWith('--dpi=')) {
      options.dpi = parseInt(arg.split('=')[1], 10);
    } else if (arg === '--help' || arg === '-h') {
      console.log(`
md2pdf Visual Comparison Test Suite

Usage: npm test [options]

Options:
  --filter=<pattern>       Process only files matching glob pattern
                          Example: --filter="sample.md"
                          Example: --filter="examples/tests/*.md"

  --no-cache              Force regeneration of all images and PDFs

  --concurrency=<n>       Number of concurrent LLM comparisons (default: 5)

  --dpi=<n>              Image resolution in DPI (default: 150)

  --help, -h             Show this help message

Environment Variables:
  ANTHROPIC_API_KEY      Required: Claude API key for comparisons
  GITHUB_TOKEN           Optional: GitHub token for higher rate limits
  VISUAL_TEST_DPI        Default DPI for image conversion

Examples:
  npm test                                    # Run all 71 files
  npm test -- --filter="sample.md"           # Test single file
  npm test -- --filter="examples/tests/*.md" # Test subset
  npm test -- --no-cache                     # Force fresh render
      `.trim());
      process.exit(0);
    }
  }

  return options;
}

/**
 * Find all markdown files to test
 */
async function findMarkdownFiles(filterPattern) {
  const pattern = filterPattern || join(EXAMPLES_DIR, '**/*.md');
  const files = await glob(pattern, { absolute: true });

  if (files.length === 0) {
    throw new Error(`No markdown files found matching pattern: ${pattern}`);
  }

  return files;
}

/**
 * Process a single markdown file
 */
async function processFile(mdPath, options) {
  const filename = basename(mdPath);
  const fileBase = filename.replace(/\.md$/, '');

  console.log(`  Processing: ${filename}`);

  // Define output paths
  const pdfPath = join(PDFS_DIR, `${fileBase}.pdf`);
  const githubImagePath = join(GITHUB_IMAGES_DIR, `${fileBase}.png`);
  const md2pdfImagePath = join(MD2PDF_IMAGES_DIR, `${fileBase}.png`);

  try {
    // Step 1: Generate GitHub rendering
    console.log(`    [1/3] Rendering with GitHub...`);
    await renderGithubMarkdown(mdPath, githubImagePath, {
      githubToken: process.env.GITHUB_TOKEN,
      useCache: !options.noCache
    });

    // Step 2: Generate PDF with md2pdf
    console.log(`    [2/3] Generating PDF...`);
    await generatePdf(mdPath, pdfPath);

    // Step 3: Convert PDF to PNG
    console.log(`    [3/3] Converting PDF to PNG...`);
    await getFirstPagePng(pdfPath, MD2PDF_IMAGES_DIR, options.dpi);

    console.log(`    ✓ Complete`);

    return {
      filename,
      github: githubImagePath,
      md2pdf: md2pdfImagePath,
      success: true
    };
  } catch (err) {
    console.error(`    ✗ Error: ${err.message}`);
    return {
      filename,
      success: false,
      error: err.message
    };
  }
}

/**
 * Main execution flow
 */
async function main() {
  console.log('md2pdf Visual Comparison Test Suite\n');

  // Parse arguments
  const options = parseArgs();

  // Check prerequisites
  console.log('Checking prerequisites...');

  const apiKey = process.env.ANTHROPIC_API_KEY;
  if (!apiKey) {
    console.error('ERROR: ANTHROPIC_API_KEY environment variable is required');
    console.error('Set it with: export ANTHROPIC_API_KEY=your-key-here');
    process.exit(1);
  }

  if (!await checkCargoAvailable()) {
    console.error('ERROR: cargo not found in PATH');
    console.error('Install Rust from: https://rustup.rs/');
    process.exit(1);
  }

  if (!await checkPdftoppmAvailable()) {
    console.error('ERROR: pdftoppm not found in PATH');
    console.error('Install poppler-utils:');
    console.error('  macOS: brew install poppler');
    console.error('  Ubuntu: apt-get install poppler-utils');
    process.exit(1);
  }

  // Check GitHub rate limit
  try {
    const rateLimit = await checkRateLimit(process.env.GITHUB_TOKEN);
    console.log(`GitHub API: ${rateLimit.remaining}/${rateLimit.limit} requests remaining`);
    if (rateLimit.remaining < 10) {
      console.warn('WARNING: Low GitHub API rate limit remaining');
      console.warn(`Resets at: ${rateLimit.reset.toLocaleString()}`);
    }
  } catch (err) {
    console.warn('Warning: Could not check GitHub rate limit:', err.message);
  }

  console.log('✓ All prerequisites met\n');

  // Find markdown files
  console.log('Finding markdown files...');
  const mdFiles = await findMarkdownFiles(options.filter);
  console.log(`Found ${mdFiles.length} file(s)\n`);

  // Process all files with concurrency control
  console.log('Processing files:');
  const limit = pLimit(options.concurrency);
  const processPromises = mdFiles.map(mdPath =>
    limit(() => processFile(mdPath, options))
  );

  const processResults = await Promise.all(processPromises);

  // Check for processing failures
  const processingFailures = processResults.filter(r => !r.success);
  if (processingFailures.length > 0) {
    console.error(`\n${processingFailures.length} file(s) failed during processing`);
    processingFailures.forEach(f => {
      console.error(`  - ${f.filename}: ${f.error}`);
    });
  }

  // Get successful pairs for comparison
  const successfulPairs = processResults.filter(r => r.success);
  if (successfulPairs.length === 0) {
    console.error('\nNo files were successfully processed. Exiting.');
    process.exit(1);
  }

  console.log(`\n${successfulPairs.length} file(s) ready for comparison\n`);

  // Run LLM comparisons
  console.log('Running LLM comparisons with Claude Opus 4.5...');
  console.log(`Processing ${successfulPairs.length} files with concurrency=${options.concurrency}`);

  let comparisonProgress = 0;
  const comparisonResults = await batchCompare(
    successfulPairs,
    apiKey,
    options.concurrency,
    (current, total) => {
      comparisonProgress = current;
      process.stdout.write(`\r  Progress: ${current}/${total} (${Math.round(current/total*100)}%)`);
    }
  );

  console.log('\n✓ Comparisons complete\n');

  // Combine processing failures with comparison results
  const allResults = [
    ...comparisonResults,
    ...processingFailures.map(f => ({
      filename: f.filename,
      success: false,
      error: f.error
    }))
  ];

  // Generate reports
  console.log('Generating reports...');
  await generateAllReports(allResults, REPORTS_DIR);

  console.log(`  ✓ JSON:     ${REPORTS_DIR}/comparison-results.json`);
  console.log(`  ✓ Markdown: ${REPORTS_DIR}/comparison-results.md`);
  console.log(`  ✓ HTML:     ${REPORTS_DIR}/comparison-results.html`);

  // Print summary
  const successful = allResults.filter(r => r.success);
  const failed = allResults.filter(r => !r.success);

  if (successful.length > 0) {
    const avgSimilarity = successful.reduce((sum, r) => sum + r.similarity_score, 0) / successful.length;

    console.log('\n' + '='.repeat(60));
    console.log('SUMMARY');
    console.log('='.repeat(60));
    console.log(`Total files:          ${allResults.length}`);
    console.log(`Successful:           ${successful.length}`);
    console.log(`Failed:               ${failed.length}`);
    console.log(`Average similarity:   ${avgSimilarity.toFixed(1)}%`);

    const renderingIssues = successful.reduce((sum, r) =>
      sum + (r.differences?.filter(d => d.category === 'RENDERING_ISSUE').length || 0), 0
    );
    const unsupportedFeatures = successful.reduce((sum, r) =>
      sum + (r.differences?.filter(d => d.category === 'UNSUPPORTED').length || 0), 0
    );

    console.log(`Rendering issues:     ${renderingIssues}`);
    console.log(`Unsupported features: ${unsupportedFeatures}`);
    console.log('='.repeat(60));
  }

  console.log(`\nView detailed results: file://${REPORTS_DIR}/comparison-results.html`);
}

// Run main function
main().catch(err => {
  console.error('Fatal error:', err);
  process.exit(1);
});
