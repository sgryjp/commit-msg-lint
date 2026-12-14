// WASM_PKG_DIR=site/pkg node --test web/tests/site-wasm.test.cjs
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

let wasm;
test.before(async () => {
  assert.ok(
    process.env.WASM_PKG_DIR,
    'set WASM_PKG_DIR to a wasm-pack --target web build',
  );
  const pkg = path.resolve(process.env.WASM_PKG_DIR);
  wasm = await import(pathToFileURL(path.join(pkg, 'commit_msg_lint_web.js')));
  await wasm.default({
    module_or_path: fs.readFileSync(
      path.join(pkg, 'commit_msg_lint_web_bg.wasm'),
    ),
  });
});

test('generated WASM applies ignore configuration and rejects invalid settings', () => {
  assert.deepEqual(JSON.parse(wasm.defaultConfig()).ignore, {
    merge: true,
    revert: true,
    autosquash: true,
    'header-patterns': [],
  });
  const message = `Merge branch feature\n\n${'x'.repeat(100)}`;
  assert.deepEqual(JSON.parse(wasm.lint(message, '')), []);
  const diagnostics = JSON.parse(
    wasm.lint(message, '{"version":1,"ignore":{"merge":false}}'),
  );
  assert.ok(diagnostics.some((d) => d.rule === 'header-format'));
  assert.ok(diagnostics.some((d) => d.rule === 'body-max-width'));
  assert.throws(
    () => wasm.lint(message, '{"version":1,"ignore":{"header-patterns":[""]}}'),
    /invalid configuration/,
  );
});

test('UTF-16 ranges select intended text across Unicode and CRLF in the original input', () => {
  const message = 'feat: 日本😀é👩‍💻\r\n\r\nbody\u0001';
  const diagnostics = JSON.parse(wasm.lint(message, ''));
  const control = diagnostics.find((d) => d.rule === 'control-character');
  assert.ok(control);
  assert.equal(control.from, 25);
  assert.equal(control.to, 26);
  assert.equal(message.slice(control.from, control.to), '\u0001');
});
