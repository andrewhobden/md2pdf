import { spawn } from 'child_process';
import { access, readdir } from 'fs/promises';
import { join, basename } from 'path';

/**
 * Convert PDF to PNG using pdftoppm
 * @param {string} pdfPath - Path to input PDF file
 * @param {string} outputDir - Directory for output PNG files
 * @param {number} dpi - Resolution in DPI (default 150)
 * @returns {Promise<string[]>} Array of generated PNG file paths
 */
export async function convertPdfToPng(pdfPath, outputDir, dpi = 150) {
  const baseName = basename(pdfPath, '.pdf');
  const outputPrefix = join(outputDir, baseName);

  return new Promise((resolve, reject) => {
    const args = [
      '-png',
      '-r', dpi.toString(),
      pdfPath,
      outputPrefix
    ];

    const proc = spawn('pdftoppm', args);
    let stderr = '';

    proc.stderr.on('data', (data) => {
      stderr += data.toString();
    });

    proc.on('close', async (code) => {
      if (code !== 0) {
        reject(new Error(`pdftoppm failed with code ${code}: ${stderr}`));
        return;
      }

      try {
        // pdftoppm creates files like: baseName-1.png, baseName-2.png, etc.
        const files = await readdir(outputDir);
        const pngFiles = files
          .filter(f => f.startsWith(baseName) && f.endsWith('.png'))
          .sort()
          .map(f => join(outputDir, f));

        if (pngFiles.length === 0) {
          reject(new Error('No PNG files generated'));
          return;
        }

        resolve(pngFiles);
      } catch (err) {
        reject(err);
      }
    });

    proc.on('error', (err) => {
      reject(new Error(`Failed to spawn pdftoppm: ${err.message}`));
    });
  });
}

/**
 * Get the first page PNG from a PDF conversion
 * @param {string} pdfPath - Path to input PDF file
 * @param {string} outputDir - Directory for output PNG files
 * @param {number} dpi - Resolution in DPI
 * @returns {Promise<string>} Path to first page PNG
 */
export async function getFirstPagePng(pdfPath, outputDir, dpi = 150) {
  const pngFiles = await convertPdfToPng(pdfPath, outputDir, dpi);
  return pngFiles[0];
}

/**
 * Check if pdftoppm is available
 * @returns {Promise<boolean>}
 */
export async function checkPdftoppmAvailable() {
  return new Promise((resolve) => {
    const proc = spawn('pdftoppm', ['-v']);
    proc.on('close', (code) => resolve(code === 0 || code === 99)); // 99 is version check exit code
    proc.on('error', () => resolve(false));
  });
}
