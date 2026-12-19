import { EditorState } from '@codemirror/state';
import { EditorView, keymap, lineNumbers } from '@codemirror/view';
import { defaultKeymap, history, historyKeymap } from '@codemirror/commands';
import { lintKeymap, setDiagnostics } from '@codemirror/lint';
import init, { defaultConfig, lint } from './pkg/commit_msg_lint_web.js';

const config = document.getElementById('config');
const resetConfig = document.getElementById('reset-config');
const result = document.getElementById('result');
const configDiagnostic = document.getElementById('config-diagnostic');

await init();
const defaults = defaultConfig();
config.value = defaults;
config.disabled = false;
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
        if (update.docChanged && !scheduled) {
          scheduled = true;
          queueMicrotask(() => {
            scheduled = false;
            render();
          });
        }
      }),
    ],
  }),
});

function scrollConfigSelectionIntoView(from) {
  // Selecting text in a textarea does not consistently scroll it into view.
  // Mirror its text layout to locate the selection without altering its value or undo history.
  const style = getComputedStyle(config);
  const mirror = document.createElement('div');
  for (const property of [
    'direction',
    'fontFamily',
    'fontSize',
    'fontStyle',
    'fontWeight',
    'fontStretch',
    'fontVariant',
    'fontKerning',
    'fontFeatureSettings',
    'fontVariationSettings',
    'letterSpacing',
    'wordSpacing',
    'lineHeight',
    'textAlign',
    'textIndent',
    'textTransform',
    'tabSize',
    'whiteSpace',
    'overflowWrap',
    'wordBreak',
    'paddingTop',
    'paddingRight',
    'paddingBottom',
    'paddingLeft',
  ]) {
    mirror.style[property] = style[property];
  }
  Object.assign(mirror.style, {
    position: 'fixed',
    visibility: 'hidden',
    top: '0',
    left: '0',
    boxSizing: 'border-box',
    width: `${config.clientWidth}px`,
    overflow: 'hidden',
  });
  mirror.setAttribute('aria-hidden', 'true');
  // The sentinel gives an end-of-input caret a measurable rectangle.
  const text = document.createTextNode(`${config.value}\u200b`);
  mirror.append(text);
  document.body.append(mirror);
  const range = document.createRange();
  range.setStart(text, from);
  range.setEnd(text, from + 1);
  const caret = range.getBoundingClientRect();
  const bounds = mirror.getBoundingClientRect();
  const top = caret.top - bounds.top;
  const left = caret.left - bounds.left;
  if (
    top < config.scrollTop ||
    top + caret.height > config.scrollTop + config.clientHeight
  ) {
    config.scrollTop = top - config.clientHeight / 2;
  }
  if (
    left < config.scrollLeft ||
    left + caret.width > config.scrollLeft + config.clientWidth
  ) {
    config.scrollLeft = left - config.clientWidth / 2;
  }
  mirror.remove();
}

function render() {
  result.replaceChildren();
  configDiagnostic.replaceChildren();
  let diagnostics = [];
  try {
    const response = JSON.parse(
      lint(editor.state.doc.toString(), config.value),
    );
    diagnostics = response.diagnostics;
    if (response.configDiagnostic) {
      const { message, from, to } = response.configDiagnostic;
      configDiagnostic.textContent = message;
      if (
        Number.isInteger(from) &&
        Number.isInteger(to) &&
        from >= 0 &&
        from <= to &&
        to <= config.value.length
      ) {
        const lines = config.value.slice(0, from).split(/\r\n|\r|\n/);
        const line = lines.length;
        const column = Array.from(lines[lines.length - 1]).length + 1;
        const button = document.createElement('button');
        button.type = 'button';
        button.textContent = `Line ${line}, column ${column}`;
        button.addEventListener('click', () => {
          config.focus();
          config.setSelectionRange(from, to);
          scrollConfigSelectionIntoView(from);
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

config.addEventListener('input', render);
resetConfig.addEventListener('click', () => {
  config.value = defaults;
  render();
});
render();
