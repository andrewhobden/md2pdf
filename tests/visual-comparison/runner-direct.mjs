#!/usr/bin/env node

/**
 * Direct runner - Uses Claude Code's vision instead of API calls
 * This version is designed to work with Claude Code's built-in image analysis
 */

import { glob } from 'glob';
import { basename, join, resolve, dirname } from 'path';
import { fileURLToPath } from 'url';
import pLimit from 'p-limit';
import { renderGithubMarkdown, checkRateLimit } from './github-renderer.mjs';
import { generatePdf, checkCargoAvailable } from './pdf-generator.mjs';
import { getFirstPagePng, checkPdftoppmAvailable } from './image-converter.mjs';
import { COMPARISON_PROMPT } from './llm-comparator-direct.mjs';
import { generateAllReports } from './reporter.mjs';
import { readFile, writeFile } from 'fs/promises';

const __dirname = dirname(fileURLToPath(import.meta.url));
const PROJECT_ROOT = resolve(__dirname, '../..');
const EXAMPLES_DIR = join(PROJECT_ROOT, 'examples');
const OUTPUTS_DIR = join(__dirname, 'outputs');

const PDFS_DIR = join(OUTPUTS_DIR, 'pdfs');
const GITHUB_IMAGES_DIR = join(OUTPUTS_DIR, 'images/github');
const MD2PDF_IMAGES_DIR = join(OUTPUTS_DIR, 'images/md2pdf');
const REPORTS_DIR = join(OUTPUTS_DIR, 'reports');

const DEFAULT_CONCURRENCY = 5;
const DEFAULT_DPI = parseInt(process.env.VISUAL_TEST_DPI || '150', 10);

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
    }
  }

  return options;
}

async function findMarkdownFiles(filterPattern) {
  const pattern = filterPattern || join(EXAMPLES_DIR, '**/*.md');
  const files = await glob(pattern, { absolute: true });

  if (files.length === 0) {
    throw new Error(`No markdown files found matching pattern: ${pattern}`);
  }

  return files;
}

async function processFile(mdPath, options) {
  const filename = basename(mdPath);
  const fileBase = filename.replace(/\.md$/, '');

  console.log(`  Processing: ${filename}`);

  const pdfPath = join(PDFS_DIR, `${fileBase}.pdf`);
  const githubImagePath = join(GITHUB_IMAGES_DIR, `${fileBase}.png`);
  const md2pdfImagePath = join(MD2PDF_IMAGES_DIR, `${fileBase}.png`);

  try {
    console.log(`    [1/3] Rendering with GitHub...`);
    await renderGithubMarkdown(mdPath, githubImagePath, {
      githubToken: process.env.GITHUB_TOKEN,
      useCache: !options.noCache
    });

    console.log(`    [2/3] Generating PDF...`);
    await generatePdf(mdPath, pdfPath);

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

// Export for Claude Code to use
export { COMPARISON_PROMPT };

async function main() {
  console.log('md2pdf Visual Comparison Test Suite (Direct Mode)\n');

  const options = parseArgs();

  console.log('Checking prerequisites...');

  if (!await checkCargoAvailable()) {
    console.error('ERROR: cargo not found in PATH');
    process.exit(1);
  }

  if (!await checkPdftoppmAvailable()) {
    console.error('ERROR: pdftoppm not found in PATH');
    process.exit(1);
  }

  console.log('✓ All prerequisites met\n');

  console.log('Finding markdown files...');
  const mdFiles = await findMarkdownFiles(options.filter);
  console.log(`Found ${mdFiles.length} file(s)\n`);

  console.log('Processing files:');
  const limit = pLimit(options.concurrency);
  const processPromises = mdFiles.map(mdPath =>
    limit(() => processFile(mdPath, options))
  );

  const processResults = await Promise.all(processPromises);

  const processingFailures = processResults.filter(r => !r.success);
  if (processingFailures.length > 0) {
    console.error(`\n${processingFailures.length} file(s) failed during processing`);
  }

  const successfulPairs = processResults.filter(r => r.success);
  if (successfulPairs.length === 0) {
    console.error('\nNo files were successfully processed. Exiting.');
    process.exit(1);
  }

  console.log(`\n${successfulPairs.length} file(s) ready for comparison\n`);

  // Save pairs data for Claude Code to process
  const pairsFile = join(OUTPUTS_DIR, 'pairs-to-compare.json');
  await writeFile(pairsFile, JSON.stringify(successfulPairs, null, 2));

  console.log('Image pairs ready for comparison:');
  console.log(`  Data saved to: ${pairsFile}`);
  console.log(`\nClaude Code will now analyze these image pairs.\n`);

  // Return the pairs for Claude Code to process
  return successfulPairs;
}

// Run if called directly
if (import.meta.url === `file://${process.argv[1]}`) {
  main().catch(err => {
    console.error('Fatal error:', err);
    process.exit(1);
  });
}

export { main, processFile, findMarkdownFiles };
