import Anthropic from '@anthropic-ai/sdk';
import { readFile } from 'fs/promises';

const MODEL = 'claude-opus-4-5-20251101';
const MAX_TOKENS = 4096;

const COMPARISON_PROMPT = `You are comparing two renderings of the same markdown document:
1. Image 1: GitHub's official markdown rendering
2. Image 2: md2pdf tool rendering (converts markdown to PDF)

Analyze both images and categorize all differences into three types:

**ACCEPTABLE**: Minor differences that don't affect readability or correctness:
- Font family differences (e.g., system fonts vs embedded fonts)
- Very minor spacing differences (<5px)
- Color shade variations
- Subtle line height differences

**RENDERING_ISSUE**: Problems that indicate bugs in md2pdf:
- Missing or truncated text
- Incorrect text sizes or weights
- Malformed tables, lists, or block quotes
- Wrong indentation or alignment
- Broken links or incorrect formatting
- Images missing or incorrectly sized
- Code blocks with wrong formatting

**UNSUPPORTED**: Features that GitHub supports but md2pdf doesn't implement:
- HTML tags embedded in markdown
- GitHub-specific features (task lists, mentions, etc.)
- Mermaid diagrams or other special blocks
- Syntax highlighting in code blocks
- Emojis or special Unicode rendering
- Advanced table features

Provide a similarity score from 0-100 where:
- 100 = identical or only ACCEPTABLE differences
- 90-99 = mostly identical with minor rendering issues
- 70-89 = noticeable differences but generally readable
- 50-69 = significant rendering problems
- 0-49 = major rendering failures

Respond with ONLY valid JSON in this exact format:
{
  "similarity_score": <number 0-100>,
  "summary": "<brief 1-2 sentence summary of overall quality>",
  "differences": [
    {
      "category": "ACCEPTABLE|RENDERING_ISSUE|UNSUPPORTED",
      "severity": "low|medium|high",
      "description": "<what is different>",
      "location": "<where in the document, e.g., 'table at top', 'code block line 5'>"
    }
  ]
}`;

/**
 * Initialize Anthropic client
 * @param {string} apiKey - Anthropic API key
 * @returns {Anthropic}
 */
function createClient(apiKey) {
  if (!apiKey) {
    throw new Error('ANTHROPIC_API_KEY environment variable is required');
  }
  return new Anthropic({ apiKey });
}

/**
 * Convert image file to base64 data URL
 * @param {string} imagePath - Path to image file
 * @returns {Promise<object>} Image content object for Claude API
 */
async function imageToBase64(imagePath) {
  const imageBuffer = await readFile(imagePath);
  const base64 = imageBuffer.toString('base64');

  // Determine media type from extension
  let mediaType = 'image/png';
  if (imagePath.endsWith('.jpg') || imagePath.endsWith('.jpeg')) {
    mediaType = 'image/jpeg';
  } else if (imagePath.endsWith('.webp')) {
    mediaType = 'image/webp';
  }

  return {
    type: 'image',
    source: {
      type: 'base64',
      media_type: mediaType,
      data: base64
    }
  };
}

/**
 * Compare two markdown renderings using Claude vision
 * @param {string} githubImagePath - Path to GitHub rendering PNG
 * @param {string} md2pdfImagePath - Path to md2pdf rendering PNG
 * @param {string} apiKey - Anthropic API key
 * @returns {Promise<object>} Comparison result with similarity score and differences
 */
export async function compareImages(githubImagePath, md2pdfImagePath, apiKey) {
  const client = createClient(apiKey);

  // Load images as base64
  const [githubImage, md2pdfImage] = await Promise.all([
    imageToBase64(githubImagePath),
    imageToBase64(md2pdfImagePath)
  ]);

  // Call Claude API
  const response = await client.messages.create({
    model: MODEL,
    max_tokens: MAX_TOKENS,
    messages: [
      {
        role: 'user',
        content: [
          {
            type: 'text',
            text: 'Image 1: GitHub rendering'
          },
          githubImage,
          {
            type: 'text',
            text: 'Image 2: md2pdf rendering'
          },
          md2pdfImage,
          {
            type: 'text',
            text: COMPARISON_PROMPT
          }
        ]
      }
    ]
  });

  // Extract JSON from response
  const textContent = response.content.find(block => block.type === 'text');
  if (!textContent) {
    throw new Error('No text content in Claude response');
  }

  // Parse JSON (handle potential markdown code blocks)
  let jsonText = textContent.text.trim();
  if (jsonText.startsWith('```json')) {
    jsonText = jsonText.replace(/^```json\s*/, '').replace(/\s*```$/, '');
  } else if (jsonText.startsWith('```')) {
    jsonText = jsonText.replace(/^```\s*/, '').replace(/\s*```$/, '');
  }

  try {
    const result = JSON.parse(jsonText);

    // Validate structure
    if (typeof result.similarity_score !== 'number' ||
        typeof result.summary !== 'string' ||
        !Array.isArray(result.differences)) {
      throw new Error('Invalid response structure');
    }

    return result;
  } catch (err) {
    throw new Error(`Failed to parse Claude response as JSON: ${err.message}\nResponse: ${jsonText}`);
  }
}

/**
 * Batch compare multiple file pairs with concurrency control
 * @param {Array<{github: string, md2pdf: string, filename: string}>} pairs - Image pairs to compare
 * @param {string} apiKey - Anthropic API key
 * @param {number} concurrency - Number of concurrent requests (default 5)
 * @param {function} onProgress - Progress callback (current, total)
 * @returns {Promise<Array<object>>} Array of comparison results
 */
export async function batchCompare(pairs, apiKey, concurrency = 5, onProgress = null) {
  const results = [];
  let completed = 0;

  // Process in batches
  for (let i = 0; i < pairs.length; i += concurrency) {
    const batch = pairs.slice(i, i + concurrency);

    const batchResults = await Promise.all(
      batch.map(async (pair) => {
        try {
          const comparison = await compareImages(pair.github, pair.md2pdf, apiKey);
          completed++;
          if (onProgress) onProgress(completed, pairs.length);

          return {
            filename: pair.filename,
            success: true,
            ...comparison
          };
        } catch (err) {
          completed++;
          if (onProgress) onProgress(completed, pairs.length);

          return {
            filename: pair.filename,
            success: false,
            error: err.message
          };
        }
      })
    );

    results.push(...batchResults);
  }

  return results;
}
