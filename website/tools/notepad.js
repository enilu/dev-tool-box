const KEY = "dev-toolbox.notepad.v1";
const LIMIT = 1024 * 1024;
function setupNotepad(host) {
  const zh = document.documentElement.lang === "zh-CN", t = (en, cn) => zh ? cn : en;
  const el = (tag, text, attrs = {}) => {
    const n = document.createElement(tag);
    if (text !== void 0) n.textContent = text;
    for (const [key, value] of Object.entries(attrs)) n.setAttribute(key, value);
    return n;
  };
  host.classList.add("notepad");
  const bar = el("div", void 0, { class: "notepad-toolbar" }), title = el("input", void 0, { id: "note-title", type: "text", maxlength: "100", placeholder: t("Untitled note", "未命名记事"), "aria-label": t("Note title", "记事标题"), autocomplete: "off" });
  bar.append(title);
  host.append(bar);
  const editor = el("textarea", void 0, { id: "note-text", "aria-label": t("Note text", "记事内容"), placeholder: t("Write here. Your draft is saved only in this browser.", "在这里开始记录，草稿仅保存在当前浏览器。"), spellcheck: "false", autocomplete: "off" });
  const footer = el("div", void 0, { class: "notepad-footer" }), stats = el("span", "", { id: "note-stats" }), state = el("span", "", { id: "note-state", role: "status", "aria-live": "polite" });
  footer.append(stats, state);
  const conflict = el("div", void 0, { class: "notepad-conflict", hidden: "" });
  conflict.append(el("span", t("Another tab changed the draft. Auto-save is paused.", "另一标签页已修改草稿，自动保存已暂停。")));
  host.append(conflict, editor, footer);
  const file = el("input", void 0, { id: "note-file", type: "file", accept: ".txt,.md,.log,.json,.csv,text/plain", hidden: "" });
  host.append(file);
  let timer, dirty = false, lastRaw = null, paused = false, importId = 0;
  function status(message, error = false) {
    state.textContent = message;
    state.classList.toggle("error", error);
  }
  function measure() {
    const value = editor.value, n = new TextEncoder().encode(value).length;
    stats.textContent = `${Array.from(value).length.toLocaleString()} ${t("characters", "字符")} · ${value ? value.split("\n").length : 0} ${t("lines", "行")} · ${n < 1024 ? n + " B" : (n / 1024).toFixed(1) + " KiB"}`;
    return n;
  }
  function read(raw) {
    if (raw === null) return { title: "", text: "" };
    const data = JSON.parse(raw);
    if (typeof data.title !== "string" || typeof data.text !== "string" || data.title.length > 100 || new TextEncoder().encode(data.text).length > LIMIT) throw Error("Invalid draft");
    return data;
  }
  function apply(raw) {
    const data = read(raw);
    title.value = data.title;
    editor.value = data.text;
    lastRaw = raw;
    dirty = false;
    paused = false;
    conflict.hidden = true;
    measure();
  }
  try {
    lastRaw = localStorage.getItem(KEY);
    apply(lastRaw);
    status(lastRaw ? t("Local draft restored", "已恢复本地草稿") : t("Auto-save on this device", "自动保存在本机浏览器"));
  } catch {
    status(t("Local draft unavailable. Download important notes as a backup.", "无法读取本地草稿，请下载重要内容作为备份。"), true);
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
      const raw = JSON.stringify({ title: title.value, text: editor.value });
      localStorage.setItem(KEY, raw);
      lastRaw = raw;
      dirty = false;
      status(t("Saved locally · ", "已本地保存 · ") + (/* @__PURE__ */ new Date()).toLocaleTimeString(zh ? "zh-CN" : "en-US", { hour: "2-digit", minute: "2-digit", second: "2-digit" }));
    } catch {
      status(t("Local save failed. Copy or download your note.", "本地保存失败，请复制或下载备份。"), true);
    }
  }
  function changed() {
    dirty = true;
    status(paused ? t("Auto-save paused", "自动保存已暂停") : t("Saving…", "正在保存…"), paused);
    clearTimeout(timer);
    timer = setTimeout(save, 400);
  }
  editor.addEventListener("input", changed);
  title.addEventListener("input", changed);
  function action(parent, id, text, fn) {
    const b = el("button", text, { id, type: "button", class: "panel-action" });
    b.addEventListener("click", fn);
    parent.append(b);
    return b;
  }
  function download() {
    const name = title.value.trim().replace(/\.txt$/i, "").replace(/[\\/:*?"<>|\x00-\x1f]/g, "_").slice(0, 100) || "note";
    const url = URL.createObjectURL(new Blob([editor.value], { type: "text/plain;charset=utf-8" }));
    const a = el("a", void 0, { href: url, download: name + ".txt" });
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 1e3);
  }
  action(bar, "note-copy", t("Copy", "复制全文"), async () => {
    try {
      await navigator.clipboard.writeText(editor.value);
      status(t("Copied", "已复制"));
    } catch {
      status(t("Select the text and copy manually.", "请选中文本手动复制。"), true);
    }
  });
  action(bar, "note-download", t("Download TXT", "下载 TXT"), download);
  action(bar, "note-import", t("Import text", "导入文本"), () => file.click());
  action(bar, "note-clear", t("Clear", "清空"), () => {
    if ((editor.value || title.value) && !confirm(t("Clear this note and delete its local draft?", "清空当前记事并删除本地草稿？"))) return;
    try {
      localStorage.removeItem(KEY);
      lastRaw = null;
      clearTimeout(timer);
      importId++;
      apply(null);
      status(t("Cleared; local draft deleted.", "已清空并删除本地草稿。"));
      editor.focus();
    } catch {
      status(t("Could not delete the local draft.", "无法删除本地草稿。"), true);
    }
  });
  const wrap = el("label", void 0, { class: "notepad-wrap" }), check = el("input", void 0, { id: "note-wrap", type: "checkbox", checked: "" });
  wrap.append(check, el("span", t("Wrap", "自动换行")));
  bar.append(wrap);
  check.addEventListener("change", () => {
    editor.wrap = check.checked ? "soft" : "off";
  });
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
  file.addEventListener("change", async () => {
    const selected = file.files[0];
    if (!selected) return;
    const job = ++importId;
    try {
      if (selected.size > LIMIT) throw Error(t("Import limit: 1 MiB", "导入文件不能超过 1 MiB"));
      const text = new TextDecoder("utf-8", { fatal: true }).decode(await selected.arrayBuffer());
      if (job !== importId) return;
      if ((editor.value || title.value) && !confirm(t("Replace the current note with this file?", "用导入文件替换当前记事？"))) return;
      editor.value = text;
      title.value = selected.name.replace(/\.[^.]+$/, "").slice(0, 100);
      changed();
      save();
      editor.focus();
    } catch (e) {
      status(e instanceof TypeError ? t("Please import a UTF-8 text file.", "请导入 UTF-8 编码的文本文件。") : e.message, true);
    } finally {
      file.value = "";
    }
  });
  host.addEventListener("keydown", (event) => {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "s") {
      event.preventDefault();
      save();
      download();
    }
  });
  editor.addEventListener("blur", () => {
    if (dirty) save();
  });
  title.addEventListener("blur", () => {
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
    if (dirty && (editor.value || title.value)) {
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
  host.dataset.ready = "true";
  if (matchMedia("(pointer: fine)").matches) editor.focus({ preventScroll: true });
}
export {
  setupNotepad
};
