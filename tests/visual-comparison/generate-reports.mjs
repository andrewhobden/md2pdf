import { generateMarkdownReport, generateHtmlReport } from './reporter.mjs';
import { readFile } from 'fs/promises';

const jsonPath = 'outputs/reports/comparison-results.json';
const results = JSON.parse(await readFile(jsonPath, 'utf-8'));

await generateMarkdownReport(results.results, 'outputs/reports/comparison-results.md');
await generateHtmlReport(results.results, 'outputs/reports/comparison-results.html');

console.log('Reports generated successfully!');
