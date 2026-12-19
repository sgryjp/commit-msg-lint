const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const html = fs.readFileSync(path.join(__dirname, '../site/index.html'), 'utf8');
const source = fs.readFileSync(path.join(__dirname, '../web/app.js'), 'utf8')
  .replace(/^import .*;\n/gm, '');

function element() {
  return {
    value: '', disabled: false, children: [], listeners: {},
    addEventListener(type, cb) { this.listeners[type] = cb; },
    dispatch(type) { this.listeners[type](); },
    replaceChildren() { this.children = []; },
    append(child) { this.children.push(child); },
  };
}

async function setup() {
  const elements = Object.fromEntries(['message', 'config', 'reset-config', 'result', 'config-diagnostic'].map(k => [k, element()]));
  let editor;
  class EditorView {
    constructor({ state }) { this.state = state; editor = this; }
    dispatch(effect) { this.effect = effect; }
    focus() {}
  }
  EditorView.contentAttributes = { of: x => x };
  EditorView.lineWrapping = {};
  EditorView.theme = () => ({});
  EditorView.updateListener = { of: x => x };
  const EditorState = { create: ({ doc, extensions }) => ({ doc: { toString: () => doc }, extensions }) };
  const setDiagnostics = (_, diagnostics) => diagnostics;
  const lineNumberExtension = {};
  const calls = [];
  const lint = (message, config) => {
    calls.push([message, config]);
    if (config === 'invalid') return JSON.stringify({ diagnostics: [], configDiagnostic: { message: 'invalid configuration' } });
    return JSON.stringify({ diagnostics: config === 'custom' ? [{line: 1, severity: 'warning', rule: 'example', message: 'problem', from: 0, to: 1}] : [], configDiagnostic: null });
  };
  await vm.runInNewContext(`(async () => { ${source} })()`, {
    document: { getElementById: id => elements[id], createElement: element },
    EditorView, EditorState, setDiagnostics, lint, init: async () => {}, defaultConfig: () => 'defaults',
    keymap: { of: x => x }, defaultKeymap: [], historyKeymap: [], lintKeymap: [], history: () => ({}),
    lineNumbers: () => lineNumberExtension, queueMicrotask,
  });
  return { elements, editor, calls, lineNumberExtension };
}

test('page labels the editor and retains the configuration textarea', () => {
  assert.match(html, /id="message-label">Commit message/);
  assert.match(html, /<label for="config">Configuration \(JSONC, optional\)<\/label>/);
  assert.match(html, /<textarea id="config"[^>]* disabled>/);
});

test('message editor displays line numbers', async () => {
  const { editor, lineNumberExtension } = await setup();
  assert.ok(editor.state.extensions.includes(lineNumberExtension));
});

test('configuration edits update diagnostics, errors clear marks, and reset preserves the message', async () => {
  const { elements, editor, calls } = await setup();
  const config = elements.config;
  assert.equal(config.value, 'defaults');
  assert.equal(elements.result.children[0].textContent, 'No problems found.');
  config.value = 'custom'; config.dispatch('input');
  assert.match(elements.result.children[0].children[0].textContent, /warning\[example\]/);
  assert.equal(editor.effect.length, 1);
  config.value = 'invalid'; config.dispatch('input');
  assert.match(elements['config-diagnostic'].textContent, /invalid configuration/);
  assert.equal(elements.result.children.length, 0);
  assert.equal(editor.effect.length, 0);
  elements['reset-config'].dispatch('click');
  assert.equal(config.value, 'defaults');
  assert.deepEqual(calls.at(-1), ['feat: add parser', 'defaults']);
});
