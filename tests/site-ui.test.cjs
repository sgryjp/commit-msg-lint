const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const html = fs.readFileSync(
  path.join(__dirname, '../site/index.html'),
  'utf8',
);

test('page provides labelled hosts for both editors and a live configuration diagnostic', () => {
  assert.match(html, /id="message-label">Commit message/);
  assert.match(html, /id="config-label">Configuration \(JSONC, optional\)/);
  assert.match(html, /<div id="config"><\/div>/);
  assert.match(
    html,
    /id="config-diagnostic"[^>]*role="status"[^>]*aria-live="polite"/,
  );
  assert.match(html, /id="reset-config"[^>]* disabled/);
});
