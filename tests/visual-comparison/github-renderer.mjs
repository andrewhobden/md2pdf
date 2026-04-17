import { chromium } from 'playwright';
import { createHash } from 'crypto';
import { readFile, writeFile, access } from 'fs/promises';
import { join } from 'path';

const GITHUB_API = 'https://api.github.com/markdown';
const VIEWPORT_WIDTH = 800;

// GitHub markdown CSS for styling
const GITHUB_MARKDOWN_CSS_URL = 'https://cdnjs.cloudflare.com/ajax/libs/github-markdown-css/5.5.1/github-markdown.min.css';

/**
 * Render markdown to HTML using GitHub API
 * @param {string} markdown - Markdown content
 * @param {string} githubToken - Optional GitHub token for higher rate limits
 * @returns {Promise<string>} Rendered HTML
 */
async function renderMarkdownToHtml(markdown, githubToken = null) {
  const headers = {
    'Accept': 'application/vnd.github+json',
    'Content-Type': 'application/json',
    'X-GitHub-Api-Version': '2022-11-28'
  };

  if (githubToken) {
    headers['Authorization'] = `Bearer ${githubToken}`;
  }

  const response = await fetch(GITHUB_API, {
    method: 'POST',
    headers,
    body: JSON.stringify({
      text: markdown,
      mode: 'markdown'
    })
  });

  if (!response.ok) {
    const errorText = await response.text();
    throw new Error(`GitHub API error (${response.status}): ${errorText}`);
  }

  return await response.text();
}

/**
 * Create full HTML page with GitHub styling
 * @param {string} htmlContent - GitHub-rendered HTML
 * @returns {string} Complete HTML page
 */
function wrapHtmlWithStyling(htmlContent) {
  return `<!DOCTYPE html>
<html>
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <link rel="stylesheet" href="${GITHUB_MARKDOWN_CSS_URL}">
  <style>
    body {
      box-sizing: border-box;
      min-width: 200px;
      max-width: 980px;
      margin: 0 auto;
      padding: 45px;
      background-color: white;
    }
    .markdown-body {
      box-sizing: border-box;
      min-width: 200px;
    }
  </style>
</head>
<body>
  <article class="markdown-body">
    ${htmlContent}
  </article>
</body>
</html>`;
}

/**
 * Screenshot HTML content using Playwright
 * @param {string} html - Complete HTML page
 * @param {string} outputPath - Path for screenshot PNG
 */
async function screenshotHtml(html, outputPath) {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({
      viewport: { width: VIEWPORT_WIDTH, height: 600 }
    });

    await page.setContent(html, { waitUntil: 'networkidle' });

    // Take full page screenshot
    await page.screenshot({
      path: outputPath,
      fullPage: true
    });
  } finally {
    await browser.close();
  }
}

/**
 * Generate cache key from markdown content
 * @param {string} markdown - Markdown content
 * @returns {string} SHA256 hash
 */
function getCacheKey(markdown) {
  return createHash('sha256').update(markdown).digest('hex');
}

/**
 * Render markdown as GitHub-styled PNG
 * @param {string} mdPath - Path to markdown file
 * @param {string} outputPath - Path for output PNG
 * @param {object} options - Options
 * @param {string} options.githubToken - Optional GitHub token
 * @param {boolean} options.useCache - Whether to use cached renders (default true)
 * @returns {Promise<string>} Path to generated PNG
 */
export async function renderGithubMarkdown(mdPath, outputPath, options = {}) {
  const { githubToken = null, useCache = true } = options;

  // Read markdown content
  const markdown = await readFile(mdPath, 'utf-8');

  // Check cache
  if (useCache) {
    try {
      await access(outputPath);
      // TODO: Could add cache validation with hash file
      return outputPath;
    } catch {
      // Cache miss, continue with render
    }
  }

  // Render via GitHub API
  const htmlContent = await renderMarkdownToHtml(markdown, githubToken);

  // Wrap with styling
  const fullHtml = wrapHtmlWithStyling(htmlContent);

  // Screenshot
  await screenshotHtml(fullHtml, outputPath);

  return outputPath;
}

/**
 * Check rate limit status
 * @param {string} githubToken - Optional GitHub token
 * @returns {Promise<object>} Rate limit info
 */
export async function checkRateLimit(githubToken = null) {
  const headers = {
    'Accept': 'application/vnd.github+json',
    'X-GitHub-Api-Version': '2022-11-28'
  };

  if (githubToken) {
    headers['Authorization'] = `Bearer ${githubToken}`;
  }

  const response = await fetch('https://api.github.com/rate_limit', { headers });
  const data = await response.json();

  return {
    limit: data.rate.limit,
    remaining: data.rate.remaining,
    reset: new Date(data.rate.reset * 1000)
  };
}
