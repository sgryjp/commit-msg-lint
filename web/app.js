import { EditorState } from '@codemirror/state';
import { EditorView, keymap, lineNumbers } from '@codemirror/view';
import { defaultKeymap, history, historyKeymap } from '@codemirror/commands';
import { lintKeymap, setDiagnostics } from '@codemirror/lint';
import init, { defaultConfig, lint } from './pkg/commit_msg_lint_web.js';

const config = document.getElementById('config');
const resetConfig = document.getElementById('reset-config');
const result = document.getElementById('result');

await init();
const defaults = defaultConfig();
config.value = defaults;
config.disabled = false;
resetConfig.disabled = false;

let scheduled = false;
const editor = new EditorView({
  parent: document.getElementById('message'),
  state: EditorState.create({
    doc: 'feat: add parser',
    extensions: [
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

function render() {
  result.replaceChildren();
  let diagnostics = [];
  try {
    diagnostics = JSON.parse(lint(editor.state.doc.toString(), config.value));
    if (!diagnostics.length) {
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
