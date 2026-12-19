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
  await expect(page.locator('#result')).toContainText('invalid configuration:');
  await expect(page.locator('.cm-lintRange')).toHaveCount(0);
  await config.fill('{"version":1,"conventional":{"types":["unknown"]}}');
  await expect(page.locator('#result')).toContainText('No problems found.');
  await page
    .getByRole('button', { name: 'Reset configuration to defaults' })
    .click();
  await expect(editor).toHaveText('unknown: x');
  await expect(page.locator('.cm-lintRange-error')).toHaveText('unknown');
});
