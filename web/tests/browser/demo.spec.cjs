const { test, expect } = require('@playwright/test');

async function openConfiguration(page) {
  await page.locator('#configuration summary').click();
}

test('removing the flagged period restores the initial message without diagnostics', async ({
  page,
}) => {
  await page.goto('/');
  const editor = page.getByRole('textbox', { name: 'Commit message' });
  const results = page.locator('#result');
  await expect(results).toHaveText('No problems found.');
  const lines = editor.locator('.cm-line');
  const initialLines = await lines.allTextContents();
  await page.getByRole('button', { name: 'Trailing period' }).click();
  await expect(lines).toHaveText([
    `${initialLines[0]}.`,
    ...initialLines.slice(1),
  ]);
  await expect(editor).toBeFocused();
  await results
    .getByRole('button', { name: /error\[subject-full-stop\]/ })
    .click();
  await expect(editor).toBeFocused();
  expect(await page.evaluate(() => getSelection().toString())).toBe('.');
  await editor.press('Backspace');
  await expect(lines).toHaveText(initialLines);
  await expect(results).toHaveText('No problems found.');
});

for (const [name, width] of [
  ['desktop', 1280],
  ['mobile', 375],
]) {
  test(`keyboard users can try an example and navigate to its diagnostic on ${name}`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 800 });
    await page.goto('/');
    const editor = page.getByRole('textbox', { name: 'Commit message' });
    const example = page.getByRole('button', { name: 'Trailing period' });
    const diagnostic = page.getByRole('button', {
      name: /error\[subject-full-stop\]/,
    });
    await editor.focus();
    await editor.press('Tab');
    await expect(example).toBeFocused();
    await example.press('Enter');
    await expect(editor).toBeFocused();
    await expect(diagnostic).toBeVisible();
    await expect(diagnostic).toHaveAccessibleName(
      /Line 1 error\[subject-full-stop\] .+/,
    );
    await editor.press('Tab');
    await example.press('Tab');
    await page.getByRole('button', { name: 'Wide characters' }).press('Tab');
    await expect(diagnostic).toBeFocused();
    await diagnostic.press('Enter');
    await expect(editor).toBeFocused();
    expect(await page.evaluate(() => getSelection().toString())).toBe('.');
  });
}

test('the wide characters example warns about the header display width', async ({
  page,
}) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Wide characters' }).click();
  await expect(page.locator('#result')).toContainText(
    'warning[header-max-width]',
  );
});

test('configuration starts closed, stays open during lint and reset, and closes on reload', async ({
  page,
}) => {
  await page.goto('/');
  const section = page.locator('#configuration');
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await expect(section).not.toHaveAttribute('open');
  await expect(config).toBeHidden();
  await openConfiguration(page);
  await config.fill('{');
  await expect(page.locator('#lint-unavailable')).toContainText(
    'Fix the error under Configuration',
  );
  await page
    .getByRole('textbox', { name: 'Commit message' })
    .fill('feat: add parser.');
  await expect(config).toBeVisible();
  await page
    .getByRole('button', { name: 'Reset configuration to defaults' })
    .click();
  await expect(config).toBeVisible();
  await expect(page.locator('#lint-unavailable')).toBeEmpty();
  await expect(page.locator('#result')).toContainText(
    'error[subject-full-stop]',
  );
  await page.reload();
  await expect(section).not.toHaveAttribute('open');
});

test('collapsed invalid configuration can be reopened with the keyboard and reset', async ({
  page,
}) => {
  await page.goto('/');
  const section = page.locator('#configuration');
  const summary = section.locator('summary');
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  const status = page.locator('#lint-unavailable');
  const recovery = page.getByRole('button', { name: 'Go to configuration' });
  await expect(recovery).toBeHidden();
  await summary.focus();
  await summary.press('Enter');
  await config.fill('{');
  await expect(status).toHaveAttribute('role', 'status');
  await expect(status).toContainText('Fix the error under Configuration');
  await expect(config).toHaveAttribute('aria-describedby', 'config-diagnostic');
  await expect(page.locator('#config-diagnostic')).toContainText(
    'Unterminated object',
  );
  await summary.focus();
  await summary.press('Enter');
  await expect(section).not.toHaveAttribute('open');
  await page
    .getByRole('textbox', { name: 'Commit message' })
    .fill('feat: changed');
  await expect(section).not.toHaveAttribute('open');
  await expect(status).toBeVisible();
  await summary.focus();
  await summary.press('Shift+Tab');
  await expect(recovery).toBeFocused();
  await recovery.press('Enter');
  await expect(section).toHaveAttribute('open');
  await expect(summary).toBeFocused();
  await expect(page.locator('#config-diagnostic')).toBeVisible();
  await summary.press('Tab');
  await expect(config).toBeFocused();
  await page
    .getByRole('button', { name: 'Reset configuration to defaults' })
    .click();
  await expect(recovery).toBeHidden();
  await expect(status).toBeEmpty();
  await expect(section).toHaveAttribute('open');
});

test('uses Solarized Light for the commit message editor and gutters', async ({
  page,
}) => {
  await page.goto('/');
  await expect(page.locator('#message .cm-editor')).toHaveCSS(
    'background-color',
    'rgb(253, 246, 227)',
  );
  await expect(page.getByRole('textbox', { name: 'Commit message' })).toHaveCSS(
    'color',
    'rgb(88, 110, 117)',
  );
  await expect(page.locator('#message .cm-gutters')).toHaveCSS(
    'background-color',
    'rgb(238, 232, 213)',
  );
});

test('configuration uses default appearance, JSONC highlighting, line numbers and wrapping', async ({
  page,
}) => {
  await page.goto('/');
  await openConfiguration(page);
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await config.fill('{ // comment\n "version": 1,\n}');
  await expect(config).toHaveAttribute('aria-describedby', 'config-diagnostic');
  await expect(page.locator('#config .cm-lineNumbers')).toBeVisible();
  await expect(config).toHaveClass(/cm-lineWrapping/);
  await expect(page.locator('#config .cm-editor')).not.toHaveCSS(
    'background-color',
    'rgb(253, 246, 227)',
  );
  const comment = config.locator('span', { hasText: '// comment' });
  const number = config.locator('span', { hasText: '1' });
  await expect(comment).toHaveCount(1);
  await expect(number).toHaveCount(1);
  expect(await comment.evaluate((el) => getComputedStyle(el).color)).not.toBe(
    await config.evaluate((el) => getComputedStyle(el).color),
  );
  expect(await number.evaluate((el) => getComputedStyle(el).color)).not.toBe(
    await config.evaluate((el) => getComputedStyle(el).color),
  );
  await expect(page.locator('#config-diagnostic')).toBeEmpty();
});

test('configuration remains unavailable until initialization completes', async ({
  page,
}) => {
  let release;
  let requested;
  const wait = new Promise((resolve) => {
    release = resolve;
  });
  const requestStarted = new Promise((resolve) => {
    requested = resolve;
  });
  await page.route('**/pkg/commit_msg_lint_web_bg.wasm', async (route) => {
    requested();
    await wait;
    await route.continue();
  });
  const loading = page.goto('/', { waitUntil: 'commit' });
  await requestStarted;
  await openConfiguration(page);
  await expect(
    page.getByRole('button', { name: 'Reset configuration to defaults' }),
  ).toBeDisabled();
  await expect(
    page.getByRole('textbox', { name: 'Configuration (JSONC, optional)' }),
  ).toHaveCount(0);
  release();
  await loading;
  await expect(
    page.getByRole('textbox', { name: 'Configuration (JSONC, optional)' }),
  ).toBeEditable();
});

test('uses Solarized Light for the keyboard-selected diagnostic, focused or not', async ({
  page,
}) => {
  await page.goto('/');
  const editor = page.getByRole('textbox', { name: 'Commit message' });
  await editor.fill('unknown: x.');
  await expect(page.locator('#result')).toContainText(
    'error[subject-full-stop]',
  );
  await editor.press('ControlOrMeta+Shift+M');
  const diagnostics = page.getByRole('listbox', { name: 'Diagnostics' });
  await expect(diagnostics).toBeFocused();
  const selected = diagnostics.locator('[aria-selected="true"]');
  await expect(selected).toContainText('error[type-enum]');
  await diagnostics.press('ArrowDown');
  await expect(selected).toContainText('error[subject-full-stop]');
  await expect(selected).toHaveCSS('background-color', 'rgb(147, 161, 161)');
  await expect(selected).toHaveCSS('color', 'rgb(0, 43, 54)');
  await editor.focus();
  await expect(diagnostics).not.toBeFocused();
  await expect(selected).toHaveCSS('background-color', 'rgb(147, 161, 161)');
  await expect(selected).toHaveCSS('color', 'rgb(0, 43, 54)');
});

test('marks an invalid type and retains its diagnostic in the list', async ({
  page,
}) => {
  await page.goto('/');
  const editor = page.getByRole('textbox', { name: 'Commit message' });
  await editor.fill('unknown: x');
  await expect(
    page.getByRole('button', { name: /error\[type-enum\]/ }),
  ).toBeVisible();
  const wave = page.locator('.cm-lintRange-error');
  await expect(wave).toHaveText('unknown');
  await expect(wave).not.toHaveCSS('background-image', 'none');
});

test('overlapping errors and warnings remain available through keyboard diagnostics', async ({
  page,
}) => {
  test.fail(
    process.platform === 'linux',
    'Lint panel shortcut does not open on Linux',
  );
  await page.goto('/');
  await openConfiguration(page);
  const editor = page.getByRole('textbox', { name: 'Commit message' });
  await page
    .getByRole('textbox', { name: 'Configuration (JSONC, optional)' })
    .fill('{"version":1,"rules":{"type-case":{"severity":"warning"}}}');
  await editor.fill('Unknown: x');
  await expect(page.locator('.cm-lintRange-error')).toHaveText('Unknown');
  await expect(page.locator('#result')).toContainText('error[type-enum]');
  await expect(page.locator('#result')).toContainText('warning[type-case]');
  await editor.press('ControlOrMeta+Shift+m');
  await expect(page.locator('.cm-panel-lint')).toContainText(
    'error[type-enum]',
  );
  await expect(page.locator('.cm-panel-lint')).toContainText(
    'warning[type-case]',
  );
});

test('an empty document has a point diagnostic', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('textbox', { name: 'Commit message' }).fill('');
  const point = page.locator('.cm-lintPoint-error');
  await expect(point).toHaveCount(1);
  expect(
    await point.evaluate(
      (el) => getComputedStyle(el, '::after').borderBottomWidth,
    ),
  ).toBe('4px');
});

test('a point at the end remains visible beside a range ending there', async ({
  page,
}) => {
  test.fail(
    true,
    'CodeMirror currently drops the end-of-document point when another diagnostic ends there',
  );
  await page.goto('/');
  await page.getByRole('textbox', { name: 'Commit message' }).fill('feat: ');
  await expect(
    page.getByRole('button', { name: /subject-empty/ }),
  ).toBeVisible();
  await expect(page.locator('.cm-lintPoint-error')).toHaveCount(1, {
    timeout: 1000,
  });
});

test('point diagnostics and list navigation identify insertion positions', async ({
  page,
}) => {
  await page.goto('/');
  await openConfiguration(page);
  const editor = page.getByRole('textbox', { name: 'Commit message' });
  await page
    .getByRole('textbox', { name: 'Configuration (JSONC, optional)' })
    .fill('{"version":1,"rules":{"header-trim":{"enabled":false}}}');
  await editor.fill('feat: ');
  const point = page.locator('.cm-lintPoint-error');
  await expect(point).toHaveCount(1);
  expect(
    await point.evaluate(
      (el) => getComputedStyle(el, '::after').borderBottomWidth,
    ),
  ).toBe('4px');
  await page.getByRole('button', { name: /error\[subject-empty\]/ }).click();
  await expect(editor).toBeFocused();
  expect(await page.evaluate(() => getSelection().isCollapsed)).toBe(true);
});

test('marks Unicode text at its intended position and list navigation selects it', async ({
  page,
}) => {
  await page.goto('/');
  const editor = page.getByRole('textbox', { name: 'Commit message' });
  await editor.fill('feat: 日本😀é👩‍💻.');
  await expect(page.locator('.cm-lintRange-error')).toHaveText('.');
  await page
    .getByRole('button', { name: /error\[subject-full-stop\]/ })
    .click();
  expect(await page.evaluate(() => getSelection().toString())).toBe('.');
});

for (const [name, newline] of [
  ['LF', '\n'],
  ['CRLF', '\r\n'],
]) {
  test(`marks and navigates to text after Unicode and ${name} line breaks`, async ({
    page,
  }) => {
    await page.goto('/');
    const editor = page.getByRole('textbox', { name: 'Commit message' });
    await editor.fill(
      ['feat: 日本😀é👩‍💻', '', 'body ', '', 'Refs: done'].join(newline),
    );

    // The editor normalizes line endings; the original CRLF is not preserved for linting.
    const lines = page.locator('#message .cm-content .cm-line');
    await expect
      .poll(() => lines.allTextContents())
      .toEqual(['feat: 日本😀é👩‍💻', '', 'body ', '', 'Refs: done']);
    const mark = lines.nth(2).locator('.cm-lintRange-error');
    await expect(mark).toHaveCount(1);
    await expect.poll(() => mark.textContent()).toBe(' ');
    await expect(page.locator('.cm-lintRange-error')).toHaveCount(1);
    await page
      .getByRole('button', { name: /error\[line-trailing-whitespace\]/ })
      .click();
    expect(await page.evaluate(() => getSelection().toString())).toBe(' ');
    await expect(editor).toBeFocused();
  });
}

test('marks an excess empty separator line and navigates to its point', async ({
  page,
}) => {
  await page.goto('/');
  const editor = page.getByRole('textbox', { name: 'Commit message' });
  await editor.fill('feat: 日本😀\n\n\nbody');
  const lines = page.locator('#message .cm-content .cm-line');
  const point = lines.nth(2).locator('.cm-lintPoint-error');
  await expect(point).toHaveCount(1);
  expect(
    await point.evaluate(
      (el) => getComputedStyle(el, '::after').borderBottomWidth,
    ),
  ).toBe('4px');
  await page
    .getByRole('button', { name: /error\[section-separator\]/ })
    .click();
  await expect(editor).toBeFocused();
  expect(
    await page.evaluate(() => {
      const selection = getSelection();
      const node = selection.anchorNode;
      const element =
        node.nodeType === Node.ELEMENT_NODE ? node : node.parentElement;
      return (
        selection.isCollapsed &&
        element.closest('.cm-line') ===
          document.querySelectorAll('#message .cm-content .cm-line')[2]
      );
    }),
  ).toBe(true);
});

test('keyboard navigation selects the invalid configuration value after Unicode', async ({
  page,
}) => {
  await page.goto('/');
  await openConfiguration(page);
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await config.fill('// 日本😀\n{\n  "version": 2,\n}');
  const diagnostic = page.locator('#config-diagnostic');
  await expect(diagnostic).toContainText('version must be 1');
  const location = diagnostic.getByRole('button', {
    name: /line 3, column 14/i,
  });
  await config.press('Tab');
  await expect(location).toBeFocused();
  await location.press('Enter');
  await expect(config).toBeFocused();
  expect(await page.evaluate(() => getSelection().toString())).toBe('2');
});

for (const position of ['top', 'bottom', 'wrapped']) {
  test(`configuration jump reveals the selected value near the ${position}`, async ({
    page,
  }) => {
    await page.goto('/');
    await openConfiguration(page);
    if (position === 'wrapped') {
      await page.addStyleTag({ content: '#config { width: 124px; }' });
    }
    const config = page.getByRole('textbox', {
      name: 'Configuration (JSONC, optional)',
    });
    const comments = '// comment\n'.repeat(100);
    const text =
      position === 'top'
        ? `{"version":2}\n${comments}`
        : position === 'bottom'
          ? `${comments}{"version":2}`
          : `/* ${'x'.repeat(2000)} */\n{"version":2}\n${comments}`;
    await config.fill(text);
    const scroller = page.locator('#config .cm-scroller');
    await scroller.evaluate((el, target) => {
      el.scrollTop = target === 'bottom' ? 0 : el.scrollHeight;
    }, position);
    const before = await scroller.evaluate((el) => ({
      top: el.scrollTop,
      max: el.scrollHeight - el.clientHeight,
    }));
    expect(before.max).toBeGreaterThan(20);
    if (position === 'bottom') expect(before.top).toBe(0);
    else expect(before.top).toBeGreaterThan(20);
    await page
      .locator('#config-diagnostic')
      .getByRole('button', { name: /line \d+, column 12/i })
      .press('Enter');
    await expect(config).toBeFocused();
    expect(await page.evaluate(() => getSelection().toString())).toBe('2');
    await expect
      .poll(() =>
        page.evaluate(() => {
          const rect = getSelection().getRangeAt(0).getBoundingClientRect();
          const bounds = document
            .querySelector('#config .cm-scroller')
            .getBoundingClientRect();
          return rect.top >= bounds.top && rect.bottom <= bounds.bottom;
        }),
      )
      .toBe(true);
  });
}

test('configuration jump selects a long wrapped diagnostic and reveals its start', async ({
  page,
}) => {
  await page.goto('/');
  await openConfiguration(page);
  await page.addStyleTag({ content: '#config { width: 200px; }' });
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  const key = `unknown-${'x'.repeat(3000)}`;
  await config.fill(`{"version":1,"rules":{"${key}":{}}}`);
  await page
    .locator('#config-diagnostic')
    .getByRole('button', { name: /line 1, column 23/i })
    .press('Enter');
  await expect(config).toBeFocused();
  expect(await page.evaluate(() => getSelection().toString())).toBe(`"${key}"`);
  await expect
    .poll(() =>
      page.evaluate(() => {
        const range = getSelection().getRangeAt(0).cloneRange();
        range.collapse(true);
        const rect = range.getBoundingClientRect();
        const bounds = document
          .querySelector('#config .cm-scroller')
          .getBoundingClientRect();
        return rect.top >= bounds.top && rect.bottom <= bounds.bottom;
      }),
    )
    .toBe(true);
});

test('location columns count Unicode characters before the selected value', async ({
  page,
}) => {
  await page.goto('/');
  await openConfiguration(page);
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await config.fill('/*😀*/ {"version":2}');
  await page
    .locator('#config-diagnostic')
    .getByRole('button', {
      name: /line 1, column 18/i,
    })
    .press('Enter');
  await expect(config).toBeFocused();
  expect(await page.evaluate(() => getSelection().toString())).toBe('2');
});

test('syntax error navigation follows normalized CRLF and selects the offending token', async ({
  page,
}) => {
  await page.goto('/');
  await openConfiguration(page);
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await config.fill('// 日本😀\r\n{"version":1,,}');
  const location = page.locator('#config-diagnostic').getByRole('button', {
    name: /line 2, column 14/i,
  });
  await location.press('Space');
  await expect(config).toBeFocused();
  expect(await page.evaluate(() => getSelection().toString())).toBe(',');
});

test('an end-of-input diagnostic moves the caret without selecting text', async ({
  page,
}) => {
  await page.goto('/');
  await openConfiguration(page);
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await config.fill('{');
  await page
    .locator('#config-diagnostic')
    .getByRole('button', {
      name: /line 1, column 2/i,
    })
    .press('Enter');
  await expect(config).toBeFocused();
  expect(
    await page.evaluate(() => {
      const selection = getSelection();
      return [selection.isCollapsed, selection.anchorOffset];
    }),
  ).toEqual([true, 1]);
});

test('an end-of-input jump reveals the caret after many lines', async ({
  page,
}) => {
  await page.goto('/');
  await openConfiguration(page);
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await config.fill(`{\n${'// comment\n'.repeat(100)}`);
  const scroller = page.locator('#config .cm-scroller');
  await scroller.evaluate((el) => {
    el.scrollTop = 0;
  });
  await page
    .locator('#config-diagnostic')
    .getByRole('button', { name: /line 102, column 1/i })
    .press('Enter');
  await expect(config).toBeFocused();
  expect(
    await page.evaluate(() => {
      const selection = getSelection();
      const lastLine = document.querySelector(
        '#config .cm-content .cm-line:last-child',
      );
      return (
        selection.isCollapsed &&
        lastLine.textContent === '' &&
        lastLine.contains(selection.anchorNode) &&
        selection.anchorOffset === 0
      );
    }),
  ).toBe(true);
  await expect
    .poll(() =>
      scroller.evaluate(
        (el) => el.scrollHeight - el.scrollTop - el.clientHeight,
      ),
    )
    .toBeLessThanOrEqual(2);
});

test('a configuration diagnostic without a location remains readable', async ({
  page,
}) => {
  // This contract case cannot be reliably produced by a particular parser error.
  await page.route('**/pkg/commit_msg_lint_web.js', (route) =>
    route.fulfill({
      contentType: 'text/javascript',
      body: `export default async function init() {}
      export function defaultConfig() { return '{}'; }
      export function lint() { return JSON.stringify({ diagnostics: [], configDiagnostic: { message: 'Configuration problem' } }); }`,
    }),
  );
  await page.goto('/');
  const summary = page.locator('#configuration summary');
  await page.getByRole('button', { name: 'Go to configuration' }).click();
  await expect(summary).toBeFocused();
  await expect(page.locator('#config-diagnostic')).toHaveText(
    'Configuration problem',
  );
  await expect(
    page.locator('#config-diagnostic').getByRole('button'),
  ).toHaveCount(0);
  await expect(page.locator('#result')).toBeEmpty();
});

test('rejecting configuration removes point diagnostics from the message editor', async ({
  page,
}) => {
  await page.goto('/');
  await openConfiguration(page);
  await page.getByRole('textbox', { name: 'Commit message' }).fill('');
  await expect(page.locator('.cm-lintPoint-error')).toHaveCount(1);
  await page
    .getByRole('textbox', { name: 'Configuration (JSONC, optional)' })
    .fill('{');
  await expect(page.locator('#config-diagnostic')).toContainText(
    'Unterminated object',
  );
  await expect(page.locator('.cm-lintPoint-error')).toHaveCount(0);
  await expect(page.locator('#result')).toBeEmpty();
});

test('reset recovers from invalid configuration without changing the commit message', async ({
  page,
}) => {
  await page.goto('/');
  await openConfiguration(page);
  const editor = page.getByRole('textbox', { name: 'Commit message' });
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await expect(config).toBeEnabled();
  const copyAll = async () => {
    await config.press('ControlOrMeta+a');
    return config.evaluate((el) => {
      const clipboard = new DataTransfer();
      el.dispatchEvent(
        new ClipboardEvent('copy', { bubbles: true, clipboardData: clipboard }),
      );
      return clipboard.getData('text/plain');
    });
  };
  const defaults = await copyAll();
  expect(defaults.length).toBeGreaterThan(0);
  const wasmDefaults = await page.evaluate(async () => {
    const wasm = await import('./pkg/commit_msg_lint_web.js');
    return wasm.defaultConfig();
  });
  expect(defaults).toBe(wasmDefaults);
  await editor.fill('unknown: x');
  await config.fill('{');
  await expect(page.locator('#config-diagnostic')).toContainText(
    'Unterminated object',
  );
  await page
    .getByRole('button', { name: 'Reset configuration to defaults' })
    .click();
  await config.focus();
  expect(await copyAll()).toBe(defaults);
  await expect(editor).toHaveText('unknown: x');
  await expect(page.locator('#config-diagnostic')).toBeEmpty();
  await expect(page.locator('#result')).toContainText('error[type-enum]');
  await expect(page.locator('.cm-lintRange-error')).toHaveText('unknown');
});

test('undoing and redoing reset restores configuration and reruns validation', async ({
  page,
}) => {
  await page.goto('/');
  await openConfiguration(page);
  const message = page.getByRole('textbox', { name: 'Commit message' });
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await message.fill('unknown: x');
  await config.fill('{');
  await expect(page.locator('#config-diagnostic')).toContainText(
    'Unterminated object',
  );
  await page
    .getByRole('button', { name: 'Reset configuration to defaults' })
    .click();
  await expect(page.locator('#config-diagnostic')).toBeEmpty();
  await expect(page.locator('#result')).toContainText('error[type-enum]');
  await config.focus();
  await config.press('ControlOrMeta+z');
  await expect(config).toHaveText('{');
  await expect(page.locator('#config-diagnostic')).toContainText(
    'Unterminated object',
  );
  await expect(page.locator('#result')).toBeEmpty();
  await config.press('ControlOrMeta+Shift+z');
  await expect(page.locator('#config-diagnostic')).toBeEmpty();
  await expect(page.locator('#result')).toContainText('error[type-enum]');
  await expect(message).toHaveText('unknown: x');
});

test('undo reset restores a valid customization and its lint results', async ({
  page,
}) => {
  await page.goto('/');
  await openConfiguration(page);
  const message = page.getByRole('textbox', { name: 'Commit message' });
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  const custom = '{"version":1,"conventional":{"types":["unknown"]}}';
  await message.fill('unknown: x');
  await config.fill(custom);
  await expect(page.locator('#result')).toContainText('No problems found.');
  await page
    .getByRole('button', { name: 'Reset configuration to defaults' })
    .click();
  await expect(page.locator('#result')).toContainText('error[type-enum]');
  await config.focus();
  await config.press('ControlOrMeta+z');
  await expect(config).toHaveText(custom);
  await expect(page.locator('#result')).toContainText('No problems found.');
  await expect(message).toHaveText('unknown: x');
});

test('blank and whitespace use defaults, while JSONC comments and trailing commas are accepted', async ({
  page,
}) => {
  await page.goto('/');
  await openConfiguration(page);
  const editor = page.getByRole('textbox', { name: 'Commit message' });
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await editor.fill('unknown: x');
  for (const text of ['', '  \n\t']) {
    await config.fill(text);
    await expect(page.locator('#config-diagnostic')).toBeEmpty();
    await expect(page.locator('#result')).toContainText('error[type-enum]');
  }
  await config.fill(
    '{ // custom types\n "version": 1, "conventional": { "types": ["unknown",], },\n}',
  );
  await expect(page.locator('#config-diagnostic')).toBeEmpty();
  await expect(page.locator('#result')).toContainText('No problems found.');
  await config.fill('// comments are not an empty configuration');
  await expect(page.locator('#config-diagnostic')).not.toBeEmpty();
  await expect(page.locator('#result')).toBeEmpty();
});

test('configuration errors clear marks and reset preserves the message', async ({
  page,
}) => {
  await page.goto('/');
  await openConfiguration(page);
  const editor = page.getByRole('textbox', { name: 'Commit message' });
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await editor.fill('unknown: x');
  await expect(page.locator('.cm-lintRange-error')).toHaveText('unknown');
  await config.fill('{');
  await expect(page.locator('#config-diagnostic')).toContainText(
    'Unterminated object',
  );
  await expect(page.locator('#result')).toBeEmpty();
  await expect(page.locator('.cm-lintRange')).toHaveCount(0);
  await config.fill('{"version":1,"conventional":{"types":["unknown"]}}');
  await expect(page.locator('#config-diagnostic')).toBeEmpty();
  await expect(
    page.getByRole('button', { name: 'Go to configuration' }),
  ).toBeHidden();
  await expect(page.locator('#result')).toContainText('No problems found.');
  await page
    .getByRole('button', { name: 'Reset configuration to defaults' })
    .click();
  await expect(editor).toHaveText('unknown: x');
  await expect(page.locator('.cm-lintRange-error')).toHaveText('unknown');
});
