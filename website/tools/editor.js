import { EditorState, Compartment, StateEffect, StateField } from "@codemirror/state";
import { EditorView, keymap, lineNumbers, highlightActiveLineGutter, drawSelection, highlightActiveLine, Decoration } from "@codemirror/view";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { foldGutter, foldKeymap, syntaxHighlighting, defaultHighlightStyle, HighlightStyle, bracketMatching } from "@codemirror/language";
import { searchKeymap, highlightSelectionMatches, openSearchPanel } from "@codemirror/search";
import { json } from "@codemirror/lang-json";
import { javascript } from "@codemirror/lang-javascript";
const replaceMarks = StateEffect.define();
const darkColors = { "#404740": "#a6b8ac", "#708": "#d6a4ef", "#219": "#baa8f5", "#164": "#99d6b0", "#a11": "#f0b391", "#e40": "#f4b684", "#00f": "#95bef2", "#30a": "#c0b0f5", "#085": "#8bd4b3", "#167": "#89ccd8", "#256": "#93c5d0", "#00c": "#9cbbf5", "#940": "#e3c18d", "#f00": "#ff9d97" };
const darkHighlight = HighlightStyle.define(defaultHighlightStyle.specs.map((spec) => ({ ...spec, ...spec.color ? { color: darkColors[spec.color] || spec.color } : {} })));
const marks = StateField.define({
  create: () => Decoration.none,
  update(value, tr) {
    value = value.map(tr.changes);
    for (const effect of tr.effects) if (effect.is(replaceMarks)) value = Decoration.set(effect.value, true);
    return value;
  },
  provide: (field) => EditorView.decorations.from(field)
});
function mountEditor(textarea, { language = "", extensions = [], readOnly = false, label = "", onChange = () => {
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
  const theme = new Compartment();
  const themeExtension = () => document.documentElement.dataset.toolsTheme === "dark" ? [EditorView.theme({}, { dark: true }), syntaxHighlighting(darkHighlight)] : syntaxHighlighting(defaultHighlightStyle);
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
    theme.of(themeExtension()),
    highlightSelectionMatches(),
    lang.of(extension(language)),
    extensions,
    marks,
    ...(document.documentElement.lang === "zh-CN" ? [EditorState.phrases.of({ Find: "查找", Replace: "替换", next: "下一个", previous: "上一个", all: "全选", "match case": "区分大小写", regexp: "正则", "by word": "全词", replace: "替换", "replace all": "全部替换", close: "关闭" })] : []),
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
  document.addEventListener("tools-theme-change", () => view.dispatch({ effects: theme.reconfigure(themeExtension()) }));
  function updateStats() {
    const text = view.state.doc.toString();
    nativeValue.set.call(textarea, text);
    const zh = document.documentElement.lang === "zh-CN";
    const bytes = new TextEncoder().encode(text).length;
    const size = bytes < 1024 ? bytes + " B" : (bytes / 1024).toFixed(1) + " KiB";
    stats.textContent = `${view.state.doc.lines} ${zh ? "行" : "lines"} · ${Array.from(text).length.toLocaleString()} ${zh ? "字符" : "chars"} · ${size}`;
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
