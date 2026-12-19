const { test, expect } = require('@playwright/test');

test('uses Solarized Light for the commit message editor and gutters', async ({
  page,
}) => {
  await page.goto('/');
  await expect(page.locator('.cm-editor')).toHaveCSS(
    'background-color',
    'rgb(253, 246, 227)',
  );
  await expect(page.getByRole('textbox', { name: 'Commit message' })).toHaveCSS(
    'color',
    'rgb(88, 110, 117)',
  );
  await expect(page.locator('.cm-gutters')).toHaveCSS(
    'background-color',
    'rgb(238, 232, 213)',
  );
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
  await expect(page.locator('.cm-lintRange-error')).toHaveText('unknown');
});

test('overlapping errors and warnings remain available through keyboard diagnostics', async ({
  page,
}) => {
  test.fail(
    process.platform === 'linux',
    'Lint panel shortcut does not open on Linux',
  );
  await page.goto('/');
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
    const lines = page.locator('.cm-content .cm-line');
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
  const lines = page.locator('.cm-content .cm-line');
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
          document.querySelectorAll('.cm-content .cm-line')[2]
      );
    }),
  ).toBe(true);
});

test('keyboard navigation selects the invalid configuration value after Unicode', async ({
  page,
}) => {
  await page.goto('/');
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
  expect(
    await config.evaluate((el) =>
      el.value.slice(el.selectionStart, el.selectionEnd),
    ),
  ).toBe('2');
});

for (const position of ['top', 'bottom']) {
  test(`configuration jump scrolls the selected value into view near the ${position}`, async ({
    page,
  }) => {
    await page.goto('/');
    await page.addStyleTag({ content: '#config { line-height: 20px; }' });
    const config = page.getByRole('textbox', {
      name: 'Configuration (JSONC, optional)',
    });
    const comments = '// comment\n'.repeat(100);
    await config.fill(
      position === 'top'
        ? `{"version":2}\n${comments}`
        : `${comments}{"version":2}`,
    );
    const location = page.locator('#config-diagnostic').getByRole('button', {
      name: position === 'top' ? /line 1, column 12/i : /line 101, column 12/i,
    });
    await expect(location).toBeVisible();
    await config.evaluate((el, target) => {
      el.scrollTop = target === 'top' ? el.scrollHeight : 0;
    }, position);
    const before = await config.evaluate((el) => ({
      top: el.scrollTop,
      height: el.scrollHeight,
      visibleHeight: el.clientHeight,
    }));
    expect(before.height).toBeGreaterThan(before.visibleHeight + 20);
    if (position === 'top') expect(before.top).toBeGreaterThan(20);
    else expect(before.top).toBe(0);
    await location.press('Enter');
    await expect(config).toBeFocused();
    const state = await config.evaluate((el, target) => {
      const line = target === 'top' ? 0 : 100;
      const top =
        Number.parseFloat(getComputedStyle(el).paddingTop) + line * 20;
      return {
        selection: el.value.slice(el.selectionStart, el.selectionEnd),
        visible:
          top >= el.scrollTop && top + 20 <= el.scrollTop + el.clientHeight,
      };
    }, position);
    expect(state.selection).toBe('2');
    expect(state.visible).toBe(true);
  });
}

test('configuration jump accounts for wrapped lines before the error', async ({
  page,
}) => {
  await page.goto('/');
  await page.addStyleTag({
    content:
      '#config { width: 124px; font: 10px/20px monospace; padding: 2px; }',
  });
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  const prefix = `/* ${'x'.repeat(2000)} */\n{"version":2}`;
  await config.fill(prefix);
  const targetTop = await config.evaluate(
    (el) =>
      el.scrollHeight -
      Number.parseFloat(getComputedStyle(el).paddingBottom) -
      20,
  );
  await config.fill(`${prefix}\n${'// comment\n'.repeat(100)}`);
  await config.evaluate((el) => {
    el.scrollTop = el.scrollHeight;
  });
  await page
    .locator('#config-diagnostic')
    .getByRole('button', {
      name: /line 2, column 12/i,
    })
    .press('Enter');
  await expect(config).toBeFocused();
  const state = await config.evaluate(
    (el, top) => ({
      selection: el.value.slice(el.selectionStart, el.selectionEnd),
      visible:
        top >= el.scrollTop && top + 20 <= el.scrollTop + el.clientHeight,
    }),
    targetTop,
  );
  expect(state.selection).toBe('2');
  expect(state.visible).toBe(true);
});

test('configuration jump reveals a value horizontally in an unwrapped textarea', async ({
  page,
}) => {
  await page.goto('/');
  await page.addStyleTag({
    content:
      '#config { width: 124px; font: 10px/20px monospace; padding: 2px; }',
  });
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await config.evaluate((el) => {
    el.wrap = 'off';
  });
  await config.fill(`/* ${'x'.repeat(300)} */ {"version":2}`);
  await config.evaluate((el) => {
    el.scrollLeft = 0;
  });
  await page
    .locator('#config-diagnostic')
    .getByRole('button', { name: /line 1/i })
    .press('Enter');
  await expect(config).toBeFocused();
  const state = await config.evaluate((el) => {
    const context = document.createElement('canvas').getContext('2d');
    context.font = getComputedStyle(el).font;
    const left =
      Number.parseFloat(getComputedStyle(el).paddingLeft) +
      context.measureText(el.value.slice(0, el.selectionStart)).width;
    return {
      selection: el.value.slice(el.selectionStart, el.selectionEnd),
      visible:
        left >= el.scrollLeft &&
        left + context.measureText('2').width <= el.scrollLeft + el.clientWidth,
    };
  });
  expect(state.selection).toBe('2');
  expect(state.visible).toBe(true);
});

test('location columns count Unicode characters before the selected value', async ({
  page,
}) => {
  await page.goto('/');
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
  expect(
    await config.evaluate((el) =>
      el.value.slice(el.selectionStart, el.selectionEnd),
    ),
  ).toBe('2');
});

test('syntax error navigation follows normalized CRLF and selects the offending token', async ({
  page,
}) => {
  await page.goto('/');
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await config.fill('// 日本😀\r\n{"version":1,,}');
  const location = page.locator('#config-diagnostic').getByRole('button', {
    name: /line 2, column 14/i,
  });
  await location.press('Space');
  await expect(config).toBeFocused();
  expect(
    await config.evaluate((el) =>
      el.value.slice(el.selectionStart, el.selectionEnd),
    ),
  ).toBe(',');
});

test('an end-of-input diagnostic moves the caret without selecting text', async ({
  page,
}) => {
  await page.goto('/');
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
    await config.evaluate((el) => [el.selectionStart, el.selectionEnd]),
  ).toEqual([1, 1]);
});

test('an end-of-input jump reveals the caret after many lines', async ({
  page,
}) => {
  await page.goto('/');
  await page.addStyleTag({ content: '#config { line-height: 20px; }' });
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await config.fill(`{\n${'// comment\n'.repeat(100)}`);
  await config.evaluate((el) => {
    el.scrollTop = 0;
  });
  await page
    .locator('#config-diagnostic')
    .getByRole('button', {
      name: /line 102, column 1/i,
    })
    .press('Enter');
  await expect(config).toBeFocused();
  const state = await config.evaluate((el) => ({
    selection: [el.selectionStart, el.selectionEnd],
    length: el.value.length,
    remaining: el.scrollHeight - el.scrollTop - el.clientHeight,
  }));
  expect(state.selection).toEqual([state.length, state.length]);
  expect(state.remaining).toBeLessThanOrEqual(2);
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
  const editor = page.getByRole('textbox', { name: 'Commit message' });
  const config = page.getByRole('textbox', {
    name: 'Configuration (JSONC, optional)',
  });
  await expect(config).toBeEnabled();
  const defaults = await config.inputValue();
  await editor.fill('unknown: x');
  await config.fill('{');
  await expect(page.locator('#config-diagnostic')).toContainText(
    'Unterminated object',
  );
  await page
    .getByRole('button', { name: 'Reset configuration to defaults' })
    .click();
  await expect(config).toHaveValue(defaults);
  await expect(editor).toHaveText('unknown: x');
  await expect(page.locator('#config-diagnostic')).toBeEmpty();
  await expect(page.locator('#result')).toContainText('error[type-enum]');
  await expect(page.locator('.cm-lintRange-error')).toHaveText('unknown');
});

test('blank and whitespace use defaults, while JSONC comments and trailing commas are accepted', async ({
  page,
}) => {
  await page.goto('/');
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
  await expect(page.locator('#result')).toContainText('No problems found.');
  await page
    .getByRole('button', { name: 'Reset configuration to defaults' })
    .click();
  await expect(editor).toHaveText('unknown: x');
  await expect(page.locator('.cm-lintRange-error')).toHaveText('unknown');
});
