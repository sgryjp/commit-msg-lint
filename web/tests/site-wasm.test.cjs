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

test('valid configuration returns commit-message diagnostics and no configuration diagnostic', () => {
  const result = JSON.parse(wasm.lint('unknown: x', ''));
  assert.equal(result.configDiagnostic, null);
  assert.ok(result.diagnostics.some((d) => d.rule === 'type-enum'));
});

test('blank configuration uses defaults, while comments alone are passed to the parser', () => {
  const defaults = JSON.parse(wasm.lint('unknown: x', ''));
  assert.deepEqual(JSON.parse(wasm.lint('unknown: x', ' \t\n')), defaults);

  const commentsOnly = JSON.parse(wasm.lint('unknown: x', '// 😀 comment'));
  assert.deepEqual(commentsOnly.diagnostics, []);
  assert.ok(commentsOnly.configDiagnostic.message);
  assert.ok(!Object.hasOwn(commentsOnly.configDiagnostic, 'from'));
  assert.ok(!Object.hasOwn(commentsOnly.configDiagnostic, 'to'));
});

test('an unterminated configuration can report a UTF-16 caret location', () => {
  const config = '{ /* 😀 */ "version":1';
  const result = JSON.parse(wasm.lint('unknown: x', config));
  assert.deepEqual(result.diagnostics, []);
  assert.ok(result.configDiagnostic.message);
  assert.equal(result.configDiagnostic.from, 22);
  assert.equal(result.configDiagnostic.to, 22);
});

test('syntax error after Unicode returns a configuration diagnostic with UTF-16 coordinates', () => {
  const config = '{ /* 😀 日本 */ "version":1,,}';
  const result = JSON.parse(wasm.lint('unknown: x', config));
  assert.deepEqual(result.diagnostics, []);
  assert.equal(typeof result.configDiagnostic.message, 'string');
  assert.notEqual(result.configDiagnostic.message, '');
  assert.equal(result.configDiagnostic.from, 26);
  assert.equal(result.configDiagnostic.to, 27);
  assert.equal(
    config.slice(result.configDiagnostic.from, result.configDiagnostic.to),
    ',',
  );
});

test('semantic error after Unicode selects the offending value using UTF-16 coordinates', () => {
  const config = '{ /* 😀 日本 */ "version": 2, }';
  const result = JSON.parse(wasm.lint('unknown: x', config));
  assert.deepEqual(result.diagnostics, []);
  assert.deepEqual(result.configDiagnostic, {
    message: 'version must be 1',
    from: 25,
    to: 26,
  });
  assert.equal(
    config.slice(result.configDiagnostic.from, result.configDiagnostic.to),
    '2',
  );
});

test('generated WASM applies ignore configuration and rejects invalid settings', () => {
  const defaults = JSON.parse(wasm.defaultConfig());
  assert.deepEqual(defaults.ignore, {
    merge: true,
    revert: true,
    autosquash: true,
    'header-patterns': [],
  });
  assert.equal(defaults['display-width']['url-exemption'], 'uri');
  const message = `Merge branch feature\n\n${'x'.repeat(100)}`;
  assert.deepEqual(JSON.parse(wasm.lint(message, '')), {
    diagnostics: [],
    configDiagnostic: null,
  });
  const result = JSON.parse(
    wasm.lint(message, '{"version":1,"ignore":{"merge":false}}'),
  );
  assert.equal(result.configDiagnostic, null);
  assert.ok(result.diagnostics.some((d) => d.rule === 'header-format'));
  assert.ok(result.diagnostics.some((d) => d.rule === 'body-max-width'));
  const invalid = JSON.parse(
    wasm.lint(message, '{"version":1,"ignore":{"header-patterns":[""]}}'),
  );
  assert.deepEqual(invalid.diagnostics, []);
  assert.ok(invalid.configDiagnostic.message);
});

test('WASM uses the shared URI, IRI, and disabled width-exemption modes', () => {
  const uri = `feat: change\n\nhttps://example.com/a/very/long/path/that/exceeds/the/default/body/width/threshold`;
  const iri = `feat: change\n\nhttps://example.com/${'日本語'.repeat(15)}`;
  const uriDefault = JSON.parse(wasm.lint(uri, ''));
  assert.equal(uriDefault.configDiagnostic, null);
  assert.ok(!uriDefault.diagnostics.some((d) => d.rule === 'body-max-width'));

  const iriDefault = JSON.parse(wasm.lint(iri, ''));
  assert.ok(iriDefault.diagnostics.some((d) => d.rule === 'body-max-width'));

  const iriMode = JSON.parse(
    wasm.lint(iri, '{"version":1,"display-width":{"url-exemption":"iri"}}'),
  );
  assert.equal(iriMode.configDiagnostic, null);
  assert.ok(!iriMode.diagnostics.some((d) => d.rule === 'body-max-width'));

  const disabled = JSON.parse(
    wasm.lint(uri, '{"version":1,"display-width":{"url-exemption":"none"}}'),
  );
  assert.equal(disabled.configDiagnostic, null);
  assert.ok(disabled.diagnostics.some((d) => d.rule === 'body-max-width'));
});

test('UTF-16 ranges select intended text across Unicode and CRLF in the original input', () => {
  const message = 'feat: 日本😀é👩‍💻\r\n\r\nbody\u0001';
  const result = JSON.parse(wasm.lint(message, ''));
  assert.equal(result.configDiagnostic, null);
  const control = result.diagnostics.find(
    (d) => d.rule === 'control-character',
  );
  assert.ok(control);
  assert.equal(control.from, 25);
  assert.equal(control.to, 26);
  assert.equal(message.slice(control.from, control.to), '\u0001');
});
