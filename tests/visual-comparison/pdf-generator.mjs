import { spawn } from 'child_process';
import { access } from 'fs/promises';
import { resolve, dirname } from 'path';
import { fileURLToPath } from 'url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const PROJECT_ROOT = resolve(__dirname, '../..');

/**
 * Generate PDF from markdown using md2pdf
 * @param {string} mdPath - Path to input markdown file
 * @param {string} outputPath - Path for output PDF file
 * @returns {Promise<string>} Path to generated PDF
 */
export async function generatePdf(mdPath, outputPath) {
  // Verify input file exists
  try {
    await access(mdPath);
  } catch (err) {
    throw new Error(`Input markdown file not found: ${mdPath}`);
  }

  return new Promise((resolve, reject) => {
    const args = ['run', '--', mdPath, '-o', outputPath];

    const proc = spawn('cargo', args, {
      cwd: PROJECT_ROOT,
      stdio: ['ignore', 'pipe', 'pipe']
    });

    let stdout = '';
    let stderr = '';

    proc.stdout.on('data', (data) => {
      stdout += data.toString();
    });

    proc.stderr.on('data', (data) => {
      stderr += data.toString();
    });

    proc.on('close', async (code) => {
      if (code !== 0) {
        reject(new Error(`md2pdf failed with code ${code}:\nstdout: ${stdout}\nstderr: ${stderr}`));
        return;
      }

      // Verify output was created
      try {
        await access(outputPath);
        resolve(outputPath);
      } catch (err) {
        reject(new Error(`PDF was not created at ${outputPath}`));
      }
    });

    proc.on('error', (err) => {
      reject(new Error(`Failed to spawn cargo: ${err.message}`));
    });
  });
}

/**
 * Check if cargo is available
 * @returns {Promise<boolean>}
 */
export async function checkCargoAvailable() {
  return new Promise((resolve) => {
    const proc = spawn('cargo', ['--version']);
    proc.on('close', (code) => resolve(code === 0));
    proc.on('error', () => resolve(false));
  });
}
