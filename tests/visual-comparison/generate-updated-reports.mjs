import { generateMarkdownReport, generateHtmlReport } from './reporter.mjs';
import { readFile } from 'fs/promises';

const jsonPath = 'outputs/reports/comparison-results-updated.json';
const data = JSON.parse(await readFile(jsonPath, 'utf-8'));

await generateMarkdownReport(data.results, 'outputs/reports/comparison-results-updated.md');
await generateHtmlReport(data.results, 'outputs/reports/comparison-results-updated.html');

console.log('Updated reports generated successfully!');
