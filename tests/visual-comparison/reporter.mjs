import { writeFile } from 'fs/promises';
import { basename } from 'path';

/**
 * Calculate statistics from comparison results
 * @param {Array<object>} results - Comparison results
 * @returns {object} Statistics summary
 */
function calculateStats(results) {
  const successful = results.filter(r => r.success);
  const failed = results.filter(r => !r.success);

  if (successful.length === 0) {
    return {
      total: results.length,
      successful: 0,
      failed: failed.length,
      avgSimilarity: 0,
      categories: {},
      severities: {}
    };
  }

  const similarities = successful.map(r => r.similarity_score);
  const avgSimilarity = similarities.reduce((a, b) => a + b, 0) / similarities.length;

  // Count by category
  const categories = { ACCEPTABLE: 0, RENDERING_ISSUE: 0, UNSUPPORTED: 0 };
  const severities = { low: 0, medium: 0, high: 0 };

  successful.forEach(result => {
    result.differences?.forEach(diff => {
      categories[diff.category] = (categories[diff.category] || 0) + 1;
      severities[diff.severity] = (severities[diff.severity] || 0) + 1;
    });
  });

  return {
    total: results.length,
    successful: successful.length,
    failed: failed.length,
    avgSimilarity: Math.round(avgSimilarity * 10) / 10,
    categories,
    severities,
    similarityBuckets: {
      excellent: successful.filter(r => r.similarity_score >= 90).length,
      good: successful.filter(r => r.similarity_score >= 70 && r.similarity_score < 90).length,
      fair: successful.filter(r => r.similarity_score >= 50 && r.similarity_score < 70).length,
      poor: successful.filter(r => r.similarity_score < 50).length
    }
  };
}

/**
 * Generate JSON report
 * @param {Array<object>} results - Comparison results
 * @param {string} outputPath - Output file path
 */
export async function generateJsonReport(results, outputPath) {
  const stats = calculateStats(results);

  const report = {
    timestamp: new Date().toISOString(),
    statistics: stats,
    results: results
  };

  await writeFile(outputPath, JSON.stringify(report, null, 2));
}

/**
 * Generate Markdown report
 * @param {Array<object>} results - Comparison results
 * @param {string} outputPath - Output file path
 */
export async function generateMarkdownReport(results, outputPath) {
  const stats = calculateStats(results);
  const successful = results.filter(r => r.success);

  let md = `# md2pdf Visual Comparison Report

Generated: ${new Date().toLocaleString()}

## Summary Statistics

- **Total Files**: ${stats.total}
- **Successful Comparisons**: ${stats.successful}
- **Failed Comparisons**: ${stats.failed}
- **Average Similarity**: ${stats.avgSimilarity}%

### Similarity Distribution

- Excellent (≥90%): ${stats.similarityBuckets.excellent} files
- Good (70-89%): ${stats.similarityBuckets.good} files
- Fair (50-69%): ${stats.similarityBuckets.fair} files
- Poor (<50%): ${stats.similarityBuckets.poor} files

### Issue Categories

- **Acceptable Differences**: ${stats.categories.ACCEPTABLE}
- **Rendering Issues**: ${stats.categories.RENDERING_ISSUE}
- **Unsupported Features**: ${stats.categories.UNSUPPORTED}

### Issue Severity

- High: ${stats.severities.high}
- Medium: ${stats.severities.medium}
- Low: ${stats.severities.low}

## Top Issues to Fix

`;

  // Collect all rendering issues, sorted by severity
  const allIssues = [];
  successful.forEach(result => {
    result.differences?.forEach(diff => {
      if (diff.category === 'RENDERING_ISSUE') {
        allIssues.push({
          file: result.filename,
          severity: diff.severity,
          description: diff.description,
          location: diff.location
        });
      }
    });
  });

  const severityOrder = { high: 0, medium: 1, low: 2 };
  allIssues.sort((a, b) => severityOrder[a.severity] - severityOrder[b.severity]);

  allIssues.slice(0, 10).forEach((issue, i) => {
    md += `${i + 1}. **[${issue.severity.toUpperCase()}]** ${issue.description}\n`;
    md += `   - File: \`${issue.file}\`\n`;
    md += `   - Location: ${issue.location}\n\n`;
  });

  md += `\n## Files by Similarity\n\n`;

  // Group files by similarity buckets
  const buckets = [
    { name: 'Excellent (≥90%)', min: 90, max: 100 },
    { name: 'Good (70-89%)', min: 70, max: 89 },
    { name: 'Fair (50-69%)', min: 50, max: 69 },
    { name: 'Poor (<50%)', min: 0, max: 49 }
  ];

  buckets.forEach(bucket => {
    const files = successful.filter(r =>
      r.similarity_score >= bucket.min && r.similarity_score <= bucket.max
    );

    if (files.length > 0) {
      md += `### ${bucket.name}\n\n`;
      files.forEach(file => {
        md += `- \`${file.filename}\` (${file.similarity_score}%): ${file.summary}\n`;
      });
      md += '\n';
    }
  });

  // Add failures section
  if (stats.failed > 0) {
    md += `\n## Failed Comparisons\n\n`;
    results.filter(r => !r.success).forEach(result => {
      md += `- \`${result.filename}\`: ${result.error}\n`;
    });
  }

  await writeFile(outputPath, md);
}

/**
 * Generate HTML report
 * @param {Array<object>} results - Comparison results
 * @param {string} outputPath - Output file path
 */
export async function generateHtmlReport(results, outputPath) {
  const stats = calculateStats(results);
  const successful = results.filter(r => r.success);

  const html = `<!DOCTYPE html>
<html>
<head>
  <meta charset="utf-8">
  <title>md2pdf Visual Comparison Report</title>
  <style>
    body {
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif;
      max-width: 1200px;
      margin: 0 auto;
      padding: 20px;
      background-color: #f6f8fa;
    }
    h1, h2, h3 { color: #24292e; }
    .stats {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
      gap: 20px;
      margin: 20px 0;
    }
    .stat-card {
      background: white;
      padding: 20px;
      border-radius: 6px;
      box-shadow: 0 1px 3px rgba(0,0,0,0.12);
    }
    .stat-value {
      font-size: 2em;
      font-weight: bold;
      color: #0969da;
    }
    .stat-label {
      color: #57606a;
      margin-top: 5px;
    }
    .file-result {
      background: white;
      padding: 15px;
      margin: 10px 0;
      border-radius: 6px;
      border-left: 4px solid #d0d7de;
    }
    .file-result.excellent { border-left-color: #1a7f37; }
    .file-result.good { border-left-color: #1f883d; }
    .file-result.fair { border-left-color: #bf8700; }
    .file-result.poor { border-left-color: #cf222e; }
    .filename {
      font-weight: bold;
      font-family: monospace;
      font-size: 1.1em;
    }
    .similarity {
      float: right;
      padding: 4px 8px;
      border-radius: 4px;
      background: #ddf4ff;
      color: #0969da;
      font-weight: bold;
    }
    .summary {
      margin: 10px 0;
      color: #57606a;
    }
    .differences {
      margin-top: 10px;
    }
    .diff-item {
      margin: 5px 0;
      padding: 8px;
      background: #f6f8fa;
      border-radius: 4px;
      font-size: 0.9em;
    }
    .badge {
      display: inline-block;
      padding: 2px 6px;
      border-radius: 3px;
      font-size: 0.85em;
      font-weight: bold;
      margin-right: 5px;
    }
    .badge.ACCEPTABLE { background: #ddf4ff; color: #0969da; }
    .badge.RENDERING_ISSUE { background: #ffebe9; color: #cf222e; }
    .badge.UNSUPPORTED { background: #fff8c5; color: #7d4e00; }
    .badge.high { background: #ffebe9; color: #cf222e; }
    .badge.medium { background: #fff8c5; color: #7d4e00; }
    .badge.low { background: #ddf4ff; color: #0969da; }
    .filters {
      margin: 20px 0;
      padding: 15px;
      background: white;
      border-radius: 6px;
    }
    .filter-btn {
      padding: 6px 12px;
      margin: 5px;
      border: 1px solid #d0d7de;
      background: white;
      border-radius: 6px;
      cursor: pointer;
    }
    .filter-btn.active {
      background: #0969da;
      color: white;
      border-color: #0969da;
    }
  </style>
</head>
<body>
  <h1>md2pdf Visual Comparison Report</h1>
  <p>Generated: ${new Date().toLocaleString()}</p>

  <div class="stats">
    <div class="stat-card">
      <div class="stat-value">${stats.total}</div>
      <div class="stat-label">Total Files</div>
    </div>
    <div class="stat-card">
      <div class="stat-value">${stats.avgSimilarity}%</div>
      <div class="stat-label">Avg Similarity</div>
    </div>
    <div class="stat-card">
      <div class="stat-value">${stats.categories.RENDERING_ISSUE || 0}</div>
      <div class="stat-label">Rendering Issues</div>
    </div>
    <div class="stat-card">
      <div class="stat-value">${stats.categories.UNSUPPORTED || 0}</div>
      <div class="stat-label">Unsupported Features</div>
    </div>
  </div>

  <div class="filters">
    <strong>Filter by similarity:</strong>
    <button class="filter-btn active" data-filter="all">All Files</button>
    <button class="filter-btn" data-filter="excellent">Excellent (≥90%)</button>
    <button class="filter-btn" data-filter="good">Good (70-89%)</button>
    <button class="filter-btn" data-filter="fair">Fair (50-69%)</button>
    <button class="filter-btn" data-filter="poor">Poor (<50%)</button>
  </div>

  <h2>File Results</h2>
  <div id="results">
    ${successful.map(result => {
      const bucket = result.similarity_score >= 90 ? 'excellent' :
                     result.similarity_score >= 70 ? 'good' :
                     result.similarity_score >= 50 ? 'fair' : 'poor';

      return `
        <div class="file-result ${bucket}" data-bucket="${bucket}">
          <div class="filename">
            ${result.filename}
            <span class="similarity">${result.similarity_score}%</span>
          </div>
          <div class="summary">${result.summary}</div>
          ${result.differences && result.differences.length > 0 ? `
            <div class="differences">
              ${result.differences.map(diff => `
                <div class="diff-item">
                  <span class="badge ${diff.category}">${diff.category}</span>
                  <span class="badge ${diff.severity}">${diff.severity}</span>
                  <strong>${diff.location}:</strong> ${diff.description}
                </div>
              `).join('')}
            </div>
          ` : ''}
        </div>
      `;
    }).join('')}
  </div>

  <script>
    document.querySelectorAll('.filter-btn').forEach(btn => {
      btn.addEventListener('click', () => {
        document.querySelectorAll('.filter-btn').forEach(b => b.classList.remove('active'));
        btn.classList.add('active');

        const filter = btn.dataset.filter;
        document.querySelectorAll('.file-result').forEach(result => {
          if (filter === 'all' || result.dataset.bucket === filter) {
            result.style.display = 'block';
          } else {
            result.style.display = 'none';
          }
        });
      });
    });
  </script>
</body>
</html>`;

  await writeFile(outputPath, html);
}

/**
 * Generate all report formats
 * @param {Array<object>} results - Comparison results
 * @param {string} outputDir - Output directory for reports
 */
export async function generateAllReports(results, outputDir) {
  await Promise.all([
    generateJsonReport(results, `${outputDir}/comparison-results.json`),
    generateMarkdownReport(results, `${outputDir}/comparison-results.md`),
    generateHtmlReport(results, `${outputDir}/comparison-results.html`)
  ]);
}
