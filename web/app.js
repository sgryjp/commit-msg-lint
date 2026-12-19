import { EditorState } from '@codemirror/state';
import { EditorView, keymap, lineNumbers } from '@codemirror/view';
import { defaultKeymap, history, historyKeymap } from '@codemirror/commands';
import { lintKeymap, setDiagnostics } from '@codemirror/lint';
import init, { defaultConfig, lint } from './pkg/commit_msg_lint_web.js';
import { createConfigEditor } from './config-editor.js';

const resetConfig = document.getElementById('reset-config');
const result = document.getElementById('result');
const configDiagnostic = document.getElementById('config-diagnostic');

await init();
const defaults = defaultConfig();
resetConfig.disabled = false;

const solarizedPalette = {
  base03: '#002b36',
  base01: '#586e75',
  base1: '#93a1a1',
  base2: '#eee8d5',
  base3: '#fdf6e3',
  blue: '#268bd2',
};

const solarizedLight = EditorView.theme({
  '&': {
    backgroundColor: solarizedPalette.base3,
    color: solarizedPalette.base01,
  },
  '&.cm-focused': { outlineColor: solarizedPalette.blue },
  '.cm-content': { caretColor: solarizedPalette.base01 },
  '.cm-content::selection, .cm-content ::selection': {
    backgroundColor: solarizedPalette.base1,
    color: solarizedPalette.base03,
  },
  '.cm-gutters, .cm-panels, .cm-tooltip': {
    backgroundColor: solarizedPalette.base2,
    borderColor: solarizedPalette.base1,
    color: solarizedPalette.base01,
  },
  '.cm-panel.cm-panel-lint ul [aria-selected], .cm-panel.cm-panel-lint ul:focus [aria-selected]':
    {
      backgroundColor: solarizedPalette.base1,
      color: solarizedPalette.base03,
    },
});

let scheduled = false;
function scheduleRender() {
  if (!scheduled) {
    scheduled = true;
    queueMicrotask(() => {
      scheduled = false;
      render();
    });
  }
}

const config = createConfigEditor(
  document.getElementById('config'),
  defaults,
  scheduleRender,
);
const editor = new EditorView({
  parent: document.getElementById('message'),
  state: EditorState.create({
    doc: 'feat: add parser',
    extensions: [
      solarizedLight,
      lineNumbers(),
      history(),
      keymap.of([...defaultKeymap, ...historyKeymap, ...lintKeymap]),
      EditorView.contentAttributes.of({ 'aria-labelledby': 'message-label' }),
      EditorView.lineWrapping,
      EditorView.updateListener.of((update) => {
        if (update.docChanged) scheduleRender();
      }),
    ],
  }),
});

function render() {
  result.replaceChildren();
  configDiagnostic.replaceChildren();
  let diagnostics = [];
  try {
    const configText = config.getText();
    const response = JSON.parse(lint(editor.state.doc.toString(), configText));
    diagnostics = response.diagnostics;
    if (response.configDiagnostic) {
      const { message, from, to } = response.configDiagnostic;
      configDiagnostic.textContent = message;
      if (
        Number.isInteger(from) &&
        Number.isInteger(to) &&
        from >= 0 &&
        from <= to &&
        to <= configText.length
      ) {
        const lines = configText.slice(0, from).split(/\r\n|\r|\n/);
        const line = lines.length;
        const column = Array.from(lines[lines.length - 1]).length + 1;
        const button = document.createElement('button');
        button.type = 'button';
        button.textContent = `Line ${line}, column ${column}`;
        button.addEventListener('click', () => {
          config.selectRange(from, to);
        });
        configDiagnostic.append(' ', button);
      }
    } else if (!diagnostics.length) {
      const li = document.createElement('li');
      li.textContent = 'No problems found.';
      result.append(li);
    }
    for (const d of diagnostics) {
      const li = document.createElement('li');
      const button = document.createElement('button');
      button.type = 'button';
      button.className = d.severity;
      button.textContent = `${d.line}: ${d.severity}[${d.rule}] ${d.message}`;
      button.addEventListener('click', () => {
        editor.dispatch({
          selection: { anchor: d.from, head: d.to },
          scrollIntoView: true,
        });
        editor.focus();
      });
      li.append(button);
      result.append(li);
    }
  } catch (e) {
    const li = document.createElement('li');
    li.className = 'error';
    li.textContent = String(e);
    result.append(li);
  }
  editor.dispatch(
    setDiagnostics(
      editor.state,
      diagnostics.map((d) => ({
        from: d.from,
        to: d.to,
        severity: d.severity,
        message: `${d.severity}[${d.rule}] ${d.message}`,
      })),
    ),
  );
}

resetConfig.addEventListener('click', () => {
  config.replaceText(defaults);
});
render();
