import { EditorState, Compartment, StateEffect, StateField } from "@codemirror/state";
import { EditorView, keymap, lineNumbers, highlightActiveLineGutter, drawSelection, highlightActiveLine, Decoration } from "@codemirror/view";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { foldGutter, foldKeymap, syntaxHighlighting, defaultHighlightStyle, bracketMatching } from "@codemirror/language";
import { searchKeymap, highlightSelectionMatches, openSearchPanel } from "@codemirror/search";
import { json } from "@codemirror/lang-json";
import { javascript } from "@codemirror/lang-javascript";
const replaceMarks = StateEffect.define();
const marks = StateField.define({
  create: () => Decoration.none,
  update(value, tr) {
    value = value.map(tr.changes);
    for (const effect of tr.effects) if (effect.is(replaceMarks)) value = Decoration.set(effect.value, true);
    return value;
  },
  provide: (field) => EditorView.decorations.from(field)
});
function mountEditor(textarea, { language = "", readOnly = false, label = "", onChange = () => {
} } = {}) {
  const nativeValue = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value");
  const parent = document.createElement("div");
  parent.className = "code-editor";
  parent.dataset.for = textarea.id;
  textarea.after(parent);
  textarea.style.display = "none";
  const stats = document.createElement("div");
  stats.className = "panel-stats";
  parent.after(stats);
  const lang = new Compartment();
  const extension = (name) => name === "json" ? json() : name === "javascript" || name === "typescript" ? javascript({ typescript: name === "typescript" }) : [];
  const view = new EditorView({ parent, state: EditorState.create({ doc: textarea.value, extensions: [
    EditorView.cspNonce.of(document.querySelector('meta[name="tool-style-nonce"]').content),
    EditorView.contentAttributes.of({ "aria-label": label, spellcheck: "false" }),
    lineNumbers(),
    highlightActiveLineGutter(),
    history(),
    drawSelection(),
    highlightActiveLine(),
    foldGutter(),
    bracketMatching(),
    syntaxHighlighting(defaultHighlightStyle),
    highlightSelectionMatches(),
    lang.of(extension(language)),
    marks,
    keymap.of([...defaultKeymap, ...historyKeymap, ...foldKeymap, ...searchKeymap, indentWithTab]),
    EditorView.lineWrapping,
    EditorState.readOnly.of(readOnly),
    EditorView.editable.of(!readOnly),
    EditorView.updateListener.of((update) => {
      if (update.docChanged) {
        updateStats();
        onChange();
      }
    })
  ] }) });
  function updateStats() {
    nativeValue.set.call(textarea, view.state.doc.toString());
    const zh = document.documentElement.lang === "zh-CN";
    stats.textContent = `${view.state.doc.lines} ${zh ? "行" : "lines"} · ${new TextEncoder().encode(view.state.doc.toString()).length.toLocaleString()} bytes`;
  }
  Object.defineProperty(textarea, "value", { configurable: true, get: () => view.state.doc.toString(), set: (value) => {
    value = String(value);
    if (value !== view.state.doc.toString()) view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: value }, selection: { anchor: 0 } });
  } });
  Object.defineProperty(textarea, "hidden", { configurable: true, get: () => parent.hidden, set: (value) => {
    parent.hidden = Boolean(value);
    stats.hidden = Boolean(value);
  } });
  const api = {
    view,
    parent,
    stats,
    setLanguage(name) {
      view.dispatch({ effects: lang.reconfigure(extension(name)) });
    },
    highlight(ranges, className = "regex-hit") {
      view.dispatch({ effects: replaceMarks.of(ranges.filter(([from, to]) => from >= 0 && to > from && to <= view.state.doc.length).map(([from, to]) => Decoration.mark({ class: className }).range(from, to))) });
    },
    locate(offset) {
      offset = Math.max(0, Math.min(offset, view.state.doc.length));
      view.dispatch({ selection: { anchor: offset }, effects: EditorView.scrollIntoView(offset, { y: "center" }) });
      view.focus();
    },
    search() {
      openSearchPanel(view);
    },
    clearMarks() {
      view.dispatch({ effects: replaceMarks.of([]) });
    }
  };
  updateStats();
  textarea.editor = api;
  return api;
}
export {
  mountEditor
};
