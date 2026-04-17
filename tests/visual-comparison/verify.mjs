#!/usr/bin/env node

/**
 * Verification script - Tests the pipeline with a single file without requiring API key
 */

import { dirname, join } from 'path';
import { fileURLToPath } from 'url';
import { renderGithubMarkdown } from './github-renderer.mjs';
import { generatePdf, checkCargoAvailable } from './pdf-generator.mjs';
import { getFirstPagePng, checkPdftoppmAvailable } from './image-converter.mjs';

const __dirname = dirname(fileURLToPath(import.meta.url));
const PROJECT_ROOT = join(__dirname, '../..');
const OUTPUTS_DIR = join(__dirname, 'outputs');

async function verify() {
  console.log('Visual Comparison Test Suite - Verification\n');

  // Check prerequisites
  console.log('Checking prerequisites...');

  if (!await checkCargoAvailable()) {
    console.error('✗ cargo not found');
    return false;
  }
  console.log('✓ cargo available');

  if (!await checkPdftoppmAvailable()) {
    console.error('✗ pdftoppm not found');
    console.error('  Install: brew install poppler');
    return false;
  }
  console.log('✓ pdftoppm available');

  // Test with sample.md
  const testFile = join(PROJECT_ROOT, 'examples/sample.md');
  console.log(`\nTesting with: ${testFile}\n`);

  try {
    // Step 1: GitHub rendering
    console.log('[1/3] Rendering with GitHub API...');
    const githubImage = join(OUTPUTS_DIR, 'images/github/sample.png');
    await renderGithubMarkdown(testFile, githubImage, {
      githubToken: process.env.GITHUB_TOKEN
    });
    console.log(`✓ Created: ${githubImage}`);

    // Step 2: Generate PDF
    console.log('\n[2/3] Generating PDF with md2pdf...');
    const pdfPath = join(OUTPUTS_DIR, 'pdfs/sample.pdf');
    await generatePdf(testFile, pdfPath);
    console.log(`✓ Created: ${pdfPath}`);

    // Step 3: Convert to PNG
    console.log('\n[3/3] Converting PDF to PNG...');
    const md2pdfImage = await getFirstPagePng(pdfPath, join(OUTPUTS_DIR, 'images/md2pdf'));
    console.log(`✓ Created: ${md2pdfImage}`);

    console.log('\n' + '='.repeat(60));
    console.log('VERIFICATION SUCCESSFUL');
    console.log('='.repeat(60));
    console.log('\nGenerated files:');
    console.log(`  GitHub render: ${githubImage}`);
    console.log(`  md2pdf PDF:    ${pdfPath}`);
    console.log(`  md2pdf PNG:    ${md2pdfImage}`);
    console.log('\nNext steps:');
    console.log('  1. Set ANTHROPIC_API_KEY environment variable');
    console.log('  2. Run: npm test -- --filter="sample.md"');
    console.log('  3. Run full suite: npm test');

    return true;
  } catch (err) {
    console.error('\n✗ Verification failed:', err.message);
    console.error(err.stack);
    return false;
  }
}

verify().then(success => {
  process.exit(success ? 0 : 1);
});
