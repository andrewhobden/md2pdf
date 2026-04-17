/**
 * Direct Claude Code vision comparator
 * Uses Claude Code's built-in vision capabilities instead of API calls
 */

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
 * This will be populated by the runner with Claude Code's comparison function
 */
export let compareImagesDirect = null;

export function setCompareFunction(fn) {
  compareImagesDirect = fn;
}

/**
 * Batch compare multiple file pairs with concurrency control
 * @param {Array<{github: string, md2pdf: string, filename: string}>} pairs - Image pairs to compare
 * @param {function} compareFunc - Comparison function from Claude Code
 * @param {number} concurrency - Number of concurrent requests
 * @param {function} onProgress - Progress callback
 * @returns {Promise<Array<object>>} Array of comparison results
 */
export async function batchCompareDirect(pairs, compareFunc, concurrency = 5, onProgress = null) {
  const results = [];
  let completed = 0;

  // Process in batches
  for (let i = 0; i < pairs.length; i += concurrency) {
    const batch = pairs.slice(i, i + concurrency);

    const batchResults = await Promise.all(
      batch.map(async (pair) => {
        try {
          const comparison = await compareFunc(pair.github, pair.md2pdf);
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

export { COMPARISON_PROMPT };
