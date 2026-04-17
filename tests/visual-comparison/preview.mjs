import { renderGithubMarkdown } from './github-renderer.mjs';
import { generatePdf } from './pdf-generator.mjs';
import { getFirstPagePng } from './image-converter.mjs';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const PROJECT_ROOT = join(__dirname, '../..');

const files = ['sample.md', 'full-test.md'];

console.log('Generating visual outputs (no LLM comparison)...\n');

for (const file of files) {
  console.log(`Processing ${file}...`);
  const mdPath = join(PROJECT_ROOT, 'examples', file);
  const baseName = file.replace('.md', '');
  
  try {
    // GitHub render
    const githubPath = join(__dirname, 'outputs/images/github', `${baseName}.png`);
    await renderGithubMarkdown(mdPath, githubPath, { useCache: false });
    console.log(`  ✓ GitHub: ${githubPath}`);
    
    // PDF
    const pdfPath = join(__dirname, 'outputs/pdfs', `${baseName}.pdf`);
    await generatePdf(mdPath, pdfPath);
    console.log(`  ✓ PDF: ${pdfPath}`);
    
    // PNG
    const pngPath = await getFirstPagePng(pdfPath, join(__dirname, 'outputs/images/md2pdf'));
    console.log(`  ✓ PNG: ${pngPath}\n`);
  } catch (err) {
    console.error(`  ✗ Error: ${err.message}\n`);
  }
}

console.log('Preview complete! Compare images manually:');
console.log('  GitHub renders: outputs/images/github/');
console.log('  md2pdf renders: outputs/images/md2pdf/');
