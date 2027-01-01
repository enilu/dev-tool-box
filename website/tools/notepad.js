import { EditorState, Compartment } from "@codemirror/state";
import { EditorView, keymap, lineNumbers, highlightActiveLineGutter, drawSelection, highlightActiveLine, placeholder as cmPlaceholder } from "@codemirror/view";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { search, searchKeymap, highlightSelectionMatches, openSearchPanel } from "@codemirror/search";

const KEY = "dev-toolbox.notepad.v1";
const PREFS_KEY = "dev-toolbox.notepad.prefs.v1";
const LIMIT = 1024 * 1024;
const MAX_TABS = 20;

function setupNotepad(host) {
  const zh = document.documentElement.lang === "zh-CN", t = (en, cn) => zh ? cn : en;
  const el = (tag, text, attrs = {}) => {
    const n = document.createElement(tag);
    if (text !== void 0) n.textContent = text;
    for (const [key, value] of Object.entries(attrs)) n.setAttribute(key, value);
    return n;
  };
  const byteLength = (text) => new TextEncoder().encode(text).length;
  const formatBytes = (n) => n < 1024 ? `${n} B` : n < 1024 * 1024 ? `${(n / 1024).toFixed(1)} KiB` : `${(n / 1048576).toFixed(2)} MiB`;

  // Load saved UI preferences gracefully
  let prefs = { lineNumbers: true, wrap: true, mono: false };
  try {
    const rawPrefs = localStorage.getItem(PREFS_KEY);
    if (rawPrefs) {
      const parsed = JSON.parse(rawPrefs);
      if (typeof parsed.lineNumbers === "boolean") prefs.lineNumbers = parsed.lineNumbers;
      if (typeof parsed.wrap === "boolean") prefs.wrap = parsed.wrap;
      if (typeof parsed.mono === "boolean") prefs.mono = parsed.mono;
    }
  } catch {
  }
  function savePrefs() {
    try {
      localStorage.setItem(PREFS_KEY, JSON.stringify(prefs));
    } catch {
    }
  }

  host.classList.add("notepad");
  host.classList.toggle("notepad-mono", prefs.mono);

  // Heading toolbar
  const bar = el("nav", void 0, { class: "notepad-toolbar", "aria-label": t("Note actions", "记事本操作") });
  (document.querySelector(".tool-heading") || host).append(bar);

  // Conflict banner
  const conflict = el("div", void 0, { class: "notepad-conflict", hidden: "" });
  conflict.append(el("span", t("Another tab changed the draft. Auto-save is paused.", "另一标签页已修改草稿，自动保存已暂停。")));

  // Multi-tab bar
  const tabBar = el("div", void 0, { class: "notepad-tabs", role: "tablist", "aria-label": t("Notes", "记事标签") });
  const tabList = el("div", void 0, { class: "notepad-tab-list" });
  const addTabBtn = el("button", "+", { id: "note-add-tab", type: "button", class: "notepad-tab-add", "aria-label": t("New note", "新建记事"), title: t("New note", "新建记事") });
  tabBar.append(tabList, addTabBtn);

  // Backing textarea (synced with CodeMirror for compatibility & accessibility)
  const backing = el("textarea", void 0, {
    id: "note-text",
    "aria-label": t("Note text", "记事内容"),
    wrap: prefs.wrap ? "soft" : "off",
    spellcheck: "false",
    autocomplete: "off",
    hidden: ""
  });
  const editorHost = el("div", void 0, { class: "code-editor notepad-editor", "data-for": "note-text" });

  // Footer with counts, cursor position, selection count & save state
  const footer = el("div", void 0, { class: "notepad-footer" });
  const stats = el("span", "", { id: "note-stats" });
  const cursorEl = el("span", "", { id: "note-cursor", class: "notepad-cursor" });
  const footerLeft = el("div", void 0, { class: "notepad-footer-left" });
  footerLeft.append(stats, cursorEl);
  const state = el("span", "", { id: "note-state", role: "status", "aria-live": "polite" });
  footer.append(footerLeft, state);

  const file = el("input", void 0, { id: "note-file", type: "file", accept: ".txt,.md,.log,.json,.csv,text/plain", hidden: "" });
  host.append(conflict, tabBar, backing, editorHost, footer, file);

  // Multi-tab model + per-tab CodeMirror EditorState cache (preserves undo history per tab)
  let tabs = [{ id: "default", title: "", text: "" }];
  let activeId = "default";
  const tabStates = new Map();
  let timer, dirty = false, lastRaw = null, paused = false, applying = false, importId = 0;

  const activeTab = () => tabs.find((item) => item.id === activeId) || tabs[0];
  const defaultTitle = (index) => t(`Note ${index + 1}`, `记事 ${index + 1}`);

  // CodeMirror compartments
  const lineNumComp = new Compartment();
  const wrapComp = new Compartment();
  const themeComp = new Compartment();
  const lineNumExt = () => prefs.lineNumbers ? [lineNumbers(), highlightActiveLineGutter()] : [];
  const wrapExt = () => prefs.wrap ? EditorView.lineWrapping : [];
  const themeExt = () => document.documentElement.dataset.toolsTheme === "dark" ? EditorView.theme({}, { dark: true }) : [];

  const nativeValue = Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value");
  const baseExtensions = () => [
    EditorView.cspNonce.of(document.querySelector('meta[name="tool-style-nonce"]').content),
    EditorView.contentAttributes.of({ "aria-label": t("Note text", "记事内容"), spellcheck: "false" }),
    cmPlaceholder(t("Write here. Your draft is saved only in this browser.", "在这里开始记录，草稿仅保存在当前浏览器。")),
    lineNumComp.of(lineNumExt()),
    wrapComp.of(wrapExt()),
    themeComp.of(themeExt()),
    history(),
    drawSelection(),
    highlightActiveLine(),
    highlightSelectionMatches(),
    search({ top: true }),
    ...(zh ? [EditorState.phrases.of({ Find: "查找", Replace: "替换", next: "下一个", previous: "上一个", all: "全选", "match case": "区分大小写", regexp: "正则", "by word": "全词", replace: "替换", "replace all": "全部替换", close: "关闭" })] : []),
    keymap.of([...defaultKeymap, ...historyKeymap, ...searchKeymap, indentWithTab]),
    EditorView.updateListener.of((update) => {
      if (update.docChanged) {
        const text = update.state.doc.toString();
        nativeValue.set.call(backing, text);
        activeTab().text = text;
        if (!applying) changed();
        else measure();
      }
      if (update.docChanged || update.selectionSet) updateCursor(update.state);
    })
  ];

  const createState = (doc) => EditorState.create({ doc, extensions: baseExtensions() });
  const cm = new EditorView({ parent: editorHost, state: createState("") });

  document.addEventListener("tools-theme-change", () => {
    cm.dispatch({ effects: themeComp.reconfigure(themeExt()) });
    tabStates.clear();
  });

  Object.defineProperty(backing, "value", {
    configurable: true,
    get: () => cm.state.doc.toString(),
    set: (value) => {
      value = String(value);
      if (value !== cm.state.doc.toString()) {
        cm.dispatch({ changes: { from: 0, to: cm.state.doc.length, insert: value } });
      }
    }
  });

  function status(message, error = false) {
    state.textContent = message;
    state.classList.toggle("error", error);
  }

  function updateCursor(edState) {
    const sel = edState.selection.main;
    const line = edState.doc.lineAt(sel.head);
    const col = sel.head - line.from + 1;
    const selectedChars = sel.empty ? 0 : Array.from(edState.sliceDoc(sel.from, sel.to)).length;
    const pos = zh ? `行 ${line.number}, 列 ${col}` : `Ln ${line.number}, Col ${col}`;
    cursorEl.textContent = selectedChars
      ? `${pos} · ${zh ? `已选 ${selectedChars.toLocaleString()} 字符` : `${selectedChars.toLocaleString()} selected`}`
      : pos;
  }

  let copyBtn, downloadBtn, clearBtn, organizeMenu;
  function updateActionButtons() {
    const hasText = cm.state.doc.length > 0;
    if (copyBtn) copyBtn.disabled = !hasText;
    if (downloadBtn) downloadBtn.disabled = !hasText;
    if (clearBtn) clearBtn.disabled = !hasText;
  }

  function measure() {
    const value = cm.state.doc.toString();
    const bytes = byteLength(value);
    const lines = value ? cm.state.doc.lines : 0;
    stats.textContent = `${Array.from(value).length.toLocaleString()} ${t("characters", "字符")} · ${lines} ${t("lines", "行")} · ${formatBytes(bytes)}`;
    updateCursor(cm.state);
    updateActionButtons();
    return totalDraftBytes();
  }

  function serializeModel() {
    if (tabs.length === 1 && !tabs[0].title) {
      return JSON.stringify({ title: "", text: tabs[0].text });
    }
    return JSON.stringify({ version: 2, activeId, tabs: tabs.map(({ id, title, text }) => ({ id, title, text })) });
  }

  function totalDraftBytes() {
    return byteLength(serializeModel());
  }

  function parseDraft(raw) {
    if (raw === null) return { activeId: "default", tabs: [{ id: "default", title: "", text: "" }] };
    const data = JSON.parse(raw);
    if (data && data.version === 2 && Array.isArray(data.tabs) && data.tabs.length >= 1 && data.tabs.length <= MAX_TABS) {
      const seen = new Set();
      const parsedTabs = data.tabs.map((item) => {
        if (!item || typeof item.id !== "string" || !item.id || item.id.length > 100 || seen.has(item.id) || typeof item.title !== "string" || item.title.length > 100 || typeof item.text !== "string") {
          throw Error("Invalid draft");
        }
        seen.add(item.id);
        return { id: item.id, title: item.title, text: item.text };
      });
      if (byteLength(raw) > LIMIT + 4096) throw Error("Draft too large");
      const nextActive = seen.has(data.activeId) ? data.activeId : parsedTabs[0].id;
      return { activeId: nextActive, tabs: parsedTabs };
    }
    if (data && typeof data.title === "string" && typeof data.text === "string" && data.title.length <= 100 && byteLength(data.text) <= LIMIT) {
      return { activeId: "default", tabs: [{ id: "default", title: data.title, text: data.text }] };
    }
    throw Error("Invalid draft");
  }

  function loadEditorDoc(text) {
    applying = true;
    try {
      const cached = tabStates.get(activeId);
      if (cached && cached.doc.toString() === text) {
        cm.setState(cached);
        cm.dispatch({ effects: [lineNumComp.reconfigure(lineNumExt()), wrapComp.reconfigure(wrapExt()), themeComp.reconfigure(themeExt())] });
      } else {
        cm.setState(createState(text));
      }
      nativeValue.set.call(backing, text);
    } finally {
      applying = false;
    }
    measure();
  }

  function renderTabs() {
    tabList.replaceChildren();
    tabs.forEach((item, index) => {
      const isActive = item.id === activeId;
      const tabEl = el("div", void 0, { class: "notepad-tab" + (isActive ? " active" : ""), "data-tab-id": item.id });
      const labelBtn = el("button", item.title || defaultTitle(index), {
        type: "button",
        role: "tab",
        class: "notepad-tab-btn",
        "aria-selected": String(isActive),
        title: t("Double-click to rename", "双击重命名")
      });
      labelBtn.addEventListener("click", () => {
        if (item.id !== activeId) switchTab(item.id);
      });
      labelBtn.addEventListener("dblclick", (event) => {
        event.stopPropagation();
        startRename(tabEl, item, index);
      });
      tabEl.append(labelBtn);
      if (tabs.length > 1) {
        const closeBtn = el("button", "×", {
          type: "button",
          class: "notepad-tab-close",
          "aria-label": t("Close note: ", "关闭记事：") + (item.title || defaultTitle(index)),
          title: t("Close note", "关闭记事")
        });
        closeBtn.addEventListener("click", (event) => {
          event.stopPropagation();
          closeTab(item.id);
        });
        tabEl.append(closeBtn);
      }
      tabList.append(tabEl);
    });
    addTabBtn.disabled = tabs.length >= MAX_TABS;
  }

  function startRename(tabEl, item, index) {
    const input = el("input", void 0, { type: "text", class: "notepad-tab-rename", maxlength: "40", "aria-label": t("Rename note", "重命名记事") });
    input.value = item.title || defaultTitle(index);
    tabEl.replaceChildren(input);
    input.focus();
    input.select();
    let done = false;
    const finish = (commit) => {
      if (done) return;
      done = true;
      if (commit) {
        const trimmed = input.value.trim();
        const nextTitle = trimmed === defaultTitle(index) ? "" : trimmed;
        if (nextTitle !== item.title) {
          item.title = nextTitle;
          dirty = true;
          save();
        }
      }
      renderTabs();
      cm.focus();
    };
    input.addEventListener("keydown", (event) => {
      if (event.key === "Enter") { event.preventDefault(); finish(true); }
      else if (event.key === "Escape") { event.preventDefault(); finish(false); }
    });
    input.addEventListener("blur", () => finish(true));
  }

  function switchTab(nextId) {
    tabStates.set(activeId, cm.state);
    activeId = nextId;
    loadEditorDoc(activeTab().text);
    renderTabs();
    if (tabs.length > 1) {
      dirty = true;
      save();
    }
    cm.focus();
  }

  function addTab() {
    if (tabs.length >= MAX_TABS) {
      status(t(`Up to ${MAX_TABS} notes supported.`, `最多支持 ${MAX_TABS} 个记事标签。`), true);
      return;
    }
    tabStates.set(activeId, cm.state);
    const id = "note-" + crypto.randomUUID().slice(0, 8);
    tabs.push({ id, title: "", text: "" });
    activeId = id;
    loadEditorDoc("");
    renderTabs();
    dirty = true;
    save();
    cm.focus();
  }

  function closeTab(id) {
    if (tabs.length <= 1) return;
    const idx = tabs.findIndex((item) => item.id === id);
    if (idx < 0) return;
    const target = tabs[idx];
    if (target.text && !confirm(t("Close this note and delete its content?", "关闭此标签并删除其中内容？"))) return;
    tabStates.delete(id);
    tabs.splice(idx, 1);
    if (activeId === id) {
      activeId = tabs[Math.max(0, idx - 1)].id;
      loadEditorDoc(activeTab().text);
    }
    renderTabs();
    dirty = true;
    save();
    cm.focus();
  }

  addTabBtn.addEventListener("click", addTab);

  function apply(raw) {
    const parsed = parseDraft(raw);
    tabStates.clear();
    tabs = parsed.tabs;
    activeId = parsed.activeId;
    lastRaw = raw;
    dirty = false;
    paused = false;
    conflict.hidden = true;
    loadEditorDoc(activeTab().text);
    renderTabs();
  }

  function save() {
    clearTimeout(timer);
    const bytes = measure();
    if (!dirty || paused) return;
    if (bytes > LIMIT) {
      status(t("Over 1 MiB: auto-save paused. Download your note.", "超过 1 MiB，无法自动保存，请下载备份。"), true);
      return;
    }
    try {
      const current = localStorage.getItem(KEY);
      if (current !== lastRaw) {
        paused = true;
        conflict.hidden = false;
        status(t("Auto-save paused: another tab changed this draft.", "草稿已在其他标签页修改，自动保存已暂停。"), true);
        return;
      }
      const raw = serializeModel();
      localStorage.setItem(KEY, raw);
      lastRaw = raw;
      dirty = false;
      status(t("Saved locally · ", "已本地保存 · ") + new Date().toLocaleTimeString(zh ? "zh-CN" : "en-US", { hour: "2-digit", minute: "2-digit", second: "2-digit" }));
    } catch {
      status(t("Local save failed. Copy or download your note.", "本地保存失败，请复制或下载备份。"), true);
    }
  }

  function changed() {
    dirty = true;
    measure();
    status(paused ? t("Auto-save paused", "自动保存已暂停") : t("Saving…", "正在保存…"), paused);
    clearTimeout(timer);
    timer = setTimeout(save, 400);
  }

  function action(parent, id, text, fn, attrs = {}) {
    const b = el("button", text, { id, type: "button", class: "panel-action", ...attrs });
    b.addEventListener("click", fn);
    parent.append(b);
    return b;
  }

  function download() {
    const text = cm.state.doc.toString();
    if (!text) return;
    const tab = activeTab();
    const cleanName = tab.title ? tab.title.replace(/[\\/:*?"<>|\x00-\x1f]/g, "_").slice(0, 60) : "note";
    const url = URL.createObjectURL(new Blob([text], { type: "text/plain;charset=utf-8" }));
    const a = el("a", void 0, { href: url, download: `${cleanName || "note"}.txt` });
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 1e3);
  }

  function replaceEditorText(nextText) {
    cm.dispatch({ changes: { from: 0, to: cm.state.doc.length, insert: nextText } });
    cm.focus();
  }

  // Toolbar controls
  action(bar, "note-import", t("Import", "导入"), () => file.click(), { title: t("Import UTF-8 text file", "导入 UTF-8 文本文件") });
  downloadBtn = action(bar, "note-download", t("Export", "导出"), download, { title: t("Export as TXT (Ctrl/Cmd+S)", "导出为 TXT（Ctrl/Cmd+S）") });
  copyBtn = action(bar, "note-copy", t("Copy", "复制"), async () => {
    const text = cm.state.doc.toString();
    if (!text) return;
    try {
      await navigator.clipboard.writeText(text);
      status(t("Copied", "已复制"));
    } catch {
      status(t("Select the text and copy manually.", "请选中文本手动复制。"), true);
    }
  });
  action(bar, "note-find", t("Find", "查找"), () => {
    openSearchPanel(cm);
  }, { title: t("Find & replace (Ctrl/Cmd+F)", "查找与替换（Ctrl/Cmd+F）") });

  // Lightweight Organize dropdown menu
  organizeMenu = el("details", void 0, { class: "note-menu", id: "note-organize" });
  organizeMenu.append(el("summary", t("Organize ▾", "整理 ▾"), { class: "panel-action" }));
  const organizeList = el("div", void 0, { class: "note-menu-panel" });
  const runOrganize = (fn, doneMsg) => {
    organizeMenu.open = false;
    fn();
    if (doneMsg) status(doneMsg);
  };
  action(organizeList, "note-insert-time", t("Insert time", "插入时间"), () => runOrganize(() => {
    const now = new Date();
    const pad = (n) => String(n).padStart(2, "0");
    const stamp = `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())} ${pad(now.getHours())}:${pad(now.getMinutes())}`;
    const sel = cm.state.selection.main;
    cm.dispatch({ changes: { from: sel.from, to: sel.to, insert: stamp }, selection: { anchor: sel.from + stamp.length } });
    cm.focus();
  }, t("Timestamp inserted", "已插入当前时间")));
  action(organizeList, "note-remove-blank", t("Remove blank lines", "去除空行"), () => runOrganize(() => {
    const next = cm.state.doc.toString().split(/\r?\n/).filter((line) => line.trim() !== "").join("\n");
    replaceEditorText(next);
  }, t("Blank lines removed", "已去除空行")));
  action(organizeList, "note-trim-lines", t("Trim spaces", "去除首尾空格"), () => runOrganize(() => {
    const next = cm.state.doc.toString().split(/\r?\n/).map((line) => line.trim()).join("\n");
    replaceEditorText(next);
  }, t("Line spaces trimmed", "已去除首尾空格")));
  action(organizeList, "note-dedupe-lines", t("Deduplicate lines", "行去重"), () => runOrganize(() => {
    const seen = new Set();
    const next = cm.state.doc.toString().split(/\r?\n/).filter((line) => {
      if (seen.has(line)) return false;
      seen.add(line);
      return true;
    }).join("\n");
    replaceEditorText(next);
  }, t("Duplicate lines removed", "已去除重复行")));
  action(organizeList, "note-sort-lines", t("Sort lines", "按行排序"), () => runOrganize(() => {
    const next = cm.state.doc.toString().split(/\r?\n/).sort((a, b) => a.localeCompare(b, zh ? "zh-CN" : "en", { numeric: true })).join("\n");
    replaceEditorText(next);
  }, t("Lines sorted", "已按行排序")));
  organizeMenu.append(organizeList);
  bar.append(organizeMenu);

  document.addEventListener("click", (event) => {
    if (!organizeMenu.contains(event.target)) organizeMenu.open = false;
  });
  organizeMenu.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      organizeMenu.open = false;
      organizeMenu.querySelector("summary").focus();
    }
  });

  clearBtn = action(bar, "note-clear", t("Clear", "清空"), () => {
    const current = cm.state.doc.toString();
    if (!current) return;
    if (!confirm(t("Clear this note and delete its local draft?", "清空当前记事并删除本地草稿？"))) return;
    try {
      clearTimeout(timer);
      importId++;
      if (tabs.length === 1 && !tabs[0].title) {
        localStorage.removeItem(KEY);
        lastRaw = null;
        apply(null);
      } else {
        activeTab().text = "";
        tabStates.delete(activeId);
        loadEditorDoc("");
        dirty = true;
        save();
      }
      status(t("Cleared; local draft deleted.", "已清空并删除本地草稿。"));
      cm.focus();
    } catch {
      status(t("Could not delete the local draft.", "无法删除本地草稿。"), true);
    }
  });
  clearBtn.classList.add("panel-action-danger");

  bar.append(el("span", void 0, { class: "toolbar-sep", "aria-hidden": "true" }));

  // Checkboxes: Line numbers, Wrap, Monospace
  const makeToggle = (id, label, checked, onChange) => {
    const wrap = el("label", void 0, { class: "notepad-wrap" });
    const check = el("input", void 0, { id, type: "checkbox" });
    check.checked = checked;
    check.addEventListener("change", () => onChange(check.checked));
    wrap.append(check, el("span", label));
    bar.append(wrap);
    return check;
  };

  makeToggle("note-line-numbers", t("Line #", "行号"), prefs.lineNumbers, (on) => {
    prefs.lineNumbers = on;
    cm.dispatch({ effects: lineNumComp.reconfigure(lineNumExt()) });
    savePrefs();
  });
  makeToggle("note-wrap", t("Wrap", "换行"), prefs.wrap, (on) => {
    prefs.wrap = on;
    backing.wrap = on ? "soft" : "off";
    cm.dispatch({ effects: wrapComp.reconfigure(wrapExt()) });
    savePrefs();
  });
  makeToggle("note-mono", t("Mono", "等宽"), prefs.mono, (on) => {
    prefs.mono = on;
    host.classList.toggle("notepad-mono", on);
    cm.requestMeasure();
    savePrefs();
  });

  action(bar, "note-fullscreen", "⛶", async () => {
    try {
      if (document.fullscreenElement) await document.exitFullscreen();
      else await host.requestFullscreen();
    } catch {
      status(t("Fullscreen unavailable", "全屏不可用"), true);
    }
  }, { "aria-label": t("Fullscreen notepad", "全屏记事本"), title: t("Fullscreen notepad", "全屏记事本") });

  action(conflict, "note-use-current", t("Save this version", "保存此页内容"), () => {
    try {
      lastRaw = localStorage.getItem(KEY);
      paused = false;
      conflict.hidden = true;
      dirty = true;
      save();
    } catch {
      status(t("Local storage unavailable. Download a copy.", "本地存储不可用，请下载备份。"), true);
    }
  });

  async function importFile(selected) {
    if (!selected) return;
    const job = ++importId;
    try {
      if (selected.size > LIMIT) throw Error(t("Import limit: 1 MiB", "导入文件不能超过 1 MiB"));
      const text = new TextDecoder("utf-8", { fatal: true }).decode(await selected.arrayBuffer());
      if (job !== importId) return;
      if (cm.state.doc.length && !confirm(t("Replace the current note with this file?", "用导入文件替换当前记事？"))) return;
      replaceEditorText(text);
      save();
    } catch (e) {
      status(e instanceof TypeError ? t("Please import a UTF-8 text file.", "请导入 UTF-8 编码的文本文件。") : e.message, true);
    } finally {
      file.value = "";
    }
  }

  file.addEventListener("change", () => importFile(file.files[0]));

  // Drag-and-drop file import onto notepad
  let dragDepth = 0;
  host.addEventListener("dragenter", (event) => {
    if ([...event.dataTransfer.types].includes("Files")) {
      event.preventDefault();
      dragDepth++;
      host.classList.add("notepad-drag-over");
    }
  });
  host.addEventListener("dragover", (event) => {
    if ([...event.dataTransfer.types].includes("Files")) event.preventDefault();
  });
  host.addEventListener("dragleave", (event) => {
    if ([...event.dataTransfer.types].includes("Files")) {
      dragDepth = Math.max(0, dragDepth - 1);
      if (dragDepth === 0) host.classList.remove("notepad-drag-over");
    }
  });
  host.addEventListener("drop", (event) => {
    if (event.dataTransfer.files.length) {
      event.preventDefault();
      dragDepth = 0;
      host.classList.remove("notepad-drag-over");
      importFile(event.dataTransfer.files[0]);
    }
  });

  // Keyboard shortcuts
  const saveShortcut = (event) => {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "s") {
      event.preventDefault();
      save();
      download();
    }
  };
  host.addEventListener("keydown", saveShortcut);
  document.querySelector(".tool-heading")?.addEventListener("keydown", saveShortcut);

  host.addEventListener("focusout", () => {
    if (dirty) save();
  });
  document.addEventListener("visibilitychange", () => {
    if (document.hidden && dirty) save();
  });
  window.addEventListener("pagehide", () => {
    importId++;
    if (dirty) save();
  });
  window.addEventListener("beforeunload", (event) => {
    if (dirty && tabs.some((item) => item.text)) {
      save();
      if (dirty) {
        event.preventDefault();
        event.returnValue = "";
      }
    }
  });
  window.addEventListener("storage", (event) => {
    if (event.storageArea !== localStorage || event.key !== KEY && event.key !== null) return;
    const raw = event.key === null ? null : event.newValue;
    if (raw === lastRaw) return;
    if (dirty) {
      paused = true;
      clearTimeout(timer);
      conflict.hidden = false;
      status(t("Another tab changed the draft; auto-save paused.", "其他标签页已修改草稿，自动保存已暂停。"), true);
    } else {
      try {
        apply(raw);
        status(t("Updated from another tab", "已同步其他标签页的本地草稿"));
      } catch {
        status(t("Could not read the draft from another tab.", "无法读取另一标签页的草稿。"), true);
      }
    }
  });

  // Initial load from localStorage
  try {
    lastRaw = localStorage.getItem(KEY);
    apply(lastRaw);
    status(lastRaw ? t("Local draft restored", "已恢复本地草稿") : t("Auto-save on this device", "自动保存在本机浏览器"));
  } catch {
    loadEditorDoc("");
    renderTabs();
    status(t("Local draft unavailable. Download important notes as a backup.", "无法读取本地草稿，请下载重要内容作为备份。"), true);
  }

  host.dataset.ready = "true";
  if (matchMedia("(pointer: fine)").matches) cm.focus();
}
export {
  setupNotepad
};
