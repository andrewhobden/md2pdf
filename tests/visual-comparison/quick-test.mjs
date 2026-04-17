#!/usr/bin/env node

/**
 * Quick test script - Runs comparison on 3 sample files for validation
 */

import { spawn } from 'child_process';

const testFiles = [
  'examples/sample.md',
  'examples/full-test.md',
  'examples/image-test.md'
];

console.log('Quick Test - Running comparison on 3 sample files\n');
console.log('Testing files:');
testFiles.forEach(f => console.log(`  - ${f}`));
console.log('');

// Build filter pattern
const pattern = `{${testFiles.join(',')}}`;

const proc = spawn('node', ['runner.mjs', `--filter=${pattern}`], {
  stdio: 'inherit',
  env: process.env
});

proc.on('close', (code) => {
  if (code === 0) {
    console.log('\n✓ Quick test complete!');
    console.log('\nNext steps:');
    console.log('  1. Review: outputs/reports/comparison-results.html');
    console.log('  2. Validate LLM categorization quality');
    console.log('  3. Run full suite: npm test');
  }
  process.exit(code);
});
