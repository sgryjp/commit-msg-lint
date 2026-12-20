import { EditorState } from '@codemirror/state';
import { EditorView, keymap, lineNumbers } from '@codemirror/view';
import { defaultKeymap, history, historyKeymap } from '@codemirror/commands';
import { lintKeymap, setDiagnostics } from '@codemirror/lint';
import init, { defaultConfig, lint } from './pkg/commit_msg_lint_web.js';
import { createConfigEditor } from './config-editor.js';

const resetConfig = document.getElementById('reset-config');
const result = document.getElementById('result');
const configDiagnostic = document.getElementById('config-diagnostic');
const lintUnavailable = document.getElementById('lint-unavailable');
const showConfiguration = document.getElementById('show-configuration');
const configuration = document.getElementById('configuration');
const diagnosticsHelp = document.getElementById('diagnostics-help');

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
const initialMessage = `feat(auth)!: require MFA for password sign-ins

Reused passwords put accounts at risk after breaches on other sites.
Verify a one-time code before issuing a session.

BREAKING CHANGE: Users must enroll an authenticator app to sign in.
Signed-off-by: sgryjp@gmail.com
Assisted-by: Pi/gpt-6.2-sol`;

const editor = new EditorView({
  parent: document.getElementById('message'),
  state: EditorState.create({
    doc: initialMessage,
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
  let unavailableMessage = '';
  let diagnostics = [];
  try {
    const configText = config.getText();
    const response = JSON.parse(lint(editor.state.doc.toString(), configText));
    diagnostics = response.diagnostics;
    if (response.configDiagnostic) {
      unavailableMessage =
        'Fix the error under Configuration to resume checking.';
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
      const label = document.createElement('span');
      label.className = `diagnostic-label ${d.severity}`;
      const location = document.createElement('span');
      location.className = 'location';
      location.textContent = `Line ${d.line}`;
      label.append(location, ` ${d.severity}[${d.rule}]`);
      button.append(label, d.message);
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
  if (lintUnavailable.textContent !== unavailableMessage) {
    lintUnavailable.textContent = unavailableMessage;
  }
  showConfiguration.hidden = !unavailableMessage;
  diagnosticsHelp.hidden = diagnostics.length === 0;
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

showConfiguration.addEventListener('click', () => {
  configuration.open = true;
  configuration.querySelector('summary').focus();
});
resetConfig.addEventListener('click', () => {
  config.replaceText(defaults);
});
render();

for (const [id, message] of [
  ['period-example', initialMessage.replace('\n', '.\n')],
  [
    'width-example',
    `feat(auth)!: パスワードでのログインに多要素認証を必須にする

他サイトで流出したパスワードの使い回しは、乗っ取りにつながる。
セッションを発行する前にワンタイムコードを検証する。

BREAKING CHANGE: パスワードでのログインには認証アプリの登録が必要。
Signed-off-by: sgryjp@gmail.com
Assisted-by: Pi/gpt-6.2-sol`,
  ],
]) {
  const button = document.getElementById(id);
  button.disabled = false;
  button.addEventListener('click', () => {
    editor.dispatch({
      changes: { from: 0, to: editor.state.doc.length, insert: message },
      selection: { anchor: message.length },
      scrollIntoView: true,
    });
    editor.focus();
  });
}
