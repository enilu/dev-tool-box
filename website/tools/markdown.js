import { markdown } from "@codemirror/lang-markdown";
import { mountEditor } from "./editor.js";
const LIMIT = 1024 * 1024;
function setupMarkdown(host) {
  const zh = document.documentElement.lang === "zh-CN", t = (en, cn) => zh ? cn : en;
  const el = (tag, text, attrs = {}) => {
    const node = document.createElement(tag);
    if (text !== void 0) node.textContent = text;
    for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, value);
    return node;
  };
  host.classList.add("markdown-workspace");
  host.dataset.view = "edit";
  const toolbar = el("div", void 0, { class: "md-toolbar" });
  const filename = el("input", void 0, { id: "md-filename", type: "text", value: "document.md", maxlength: "100", "aria-label": t("File name", "文件名"), autocomplete: "off" });
  toolbar.append(filename);
  const tabs = el("div", void 0, { class: "md-tabs", role: "tablist", "aria-label": t("Workspace view", "工作区视图") });
  const grid = el("div", void 0, { class: "md-grid" });
  const left = el("section", void 0, { class: "md-panel md-source", id: "md-source-panel", "aria-labelledby": "md-source-label" });
  const right = el("section", void 0, { class: "md-panel md-result", id: "md-preview-panel", "aria-labelledby": "md-preview-label" });
  const leftBar = el("div", void 0, { class: "md-panel-bar" });
  leftBar.append(el("h2", t("Markdown source", "Markdown 编辑"), { id: "md-source-label" }));
  const rightBar = el("div", void 0, { class: "md-panel-bar" });
  rightBar.append(el("h2", t("Live preview", "实时预览"), { id: "md-preview-label" }), el("span", t("Rendered locally", "本地渲染")));
  const input = el("textarea", void 0, { id: "md-input", "aria-label": t("Markdown source", "Markdown 源文"), spellcheck: "false" });
  const preview = el("article", void 0, { id: "md-preview", class: "md-content", "aria-label": t("Markdown preview", "Markdown 预览"), tabindex: "0" });
  const state = el("p", "", { id: "md-status", role: "status", "aria-live": "polite" });
  const file = el("input", void 0, { id: "md-file", type: "file", accept: ".md,.markdown,.txt,text/markdown,text/plain", hidden: "" });
  left.append(leftBar, input);
  right.append(rightBar, preview);
  grid.append(left, right);
  host.append(toolbar, tabs, grid, state, file);
  let worker, busy = false, job = 0, debounce, deadline, importJob = 0, dirty = false, editor;
  const sample = t("# Markdown editor\n\nWrite on the left, preview on the right.\n\n## Quick start\n\n- **Bold** and *italic*\n- [Markdown guide](https://www.markdownguide.org/)\n- Import a local `.md` file, or download your work.\n\n> Everything is processed in your browser.\n\n| Feature | Available |\n| --- | --- |\n| Live preview | Yes |\n| Import and download | Yes |\n\n```javascript\nconsole.log('Hello, Markdown!');\n```\n", "# Markdown 编辑器\n\n在左侧编写，在右侧实时预览。\n\n## 快速开始\n\n- **加粗**与*斜体*\n- [Markdown 指南](https://www.markdownguide.org/)\n- 导入本地 `.md` 文件，或下载编辑结果。\n\n> 所有内容均在浏览器本地处理。\n\n| 功能 | 支持 |\n| --- | --- |\n| 实时预览 | 是 |\n| 导入与下载 | 是 |\n\n```javascript\nconsole.log('你好，Markdown！');\n```\n");
  function status(message, error = false) {
    state.textContent = message;
    state.classList.toggle("error", error);
  }
  function stop() {
    clearTimeout(deadline);
    worker?.terminate();
    worker = void 0;
    busy = false;
  }
  function render() {
    if (new TextEncoder().encode(input.value).length > LIMIT) {
      preview.removeAttribute("aria-busy");
      preview.replaceChildren();
      status(t("Preview limit: 1 MiB. You can still copy or download the source.", "预览上限 1 MiB，仍可复制或下载完整源文。"), true);
      return;
    }
    if (!worker) {
      worker = new Worker(`/assets/tools/markdown-worker.js?v=${host.dataset.assetVersion}`, { type: "module" });
      worker.onmessage = ({ data }) => {
        if (data.job !== job) return;
        clearTimeout(deadline);
        busy = false;
        preview.removeAttribute("aria-busy");
        if (data.error) {
          preview.replaceChildren();
          status(data.error, true);
          return;
        }
        preview.innerHTML = data.html;
        status(t("Preview updated · content stays in this tab; download to save.", "预览已更新 · 内容仅保留在当前标签页，请下载保存。"));
      };
      worker.onerror = () => {
        stop();
        preview.removeAttribute("aria-busy");
        preview.replaceChildren();
        status(t("Preview failed. Edit again to retry, or download your source.", "预览失败，可继续编辑重试或下载源文。"), true);
      };
    }
    busy = true;
    preview.setAttribute("aria-busy", "true");
    worker.postMessage({ job, source: input.value });
    deadline = setTimeout(() => {
      stop();
      job++;
      preview.removeAttribute("aria-busy");
      preview.replaceChildren();
      status(t("Preview timed out. Reduce the document size and try again.", "预览超时，请减少内容后重试。"), true);
    }, 5e3);
  }
  function changed() {
    dirty = true;
    job++;
    importJob++;
    clearTimeout(debounce);
    if (busy) stop();
    preview.setAttribute("aria-busy", "true");
    status(t("Updating preview…", "正在更新预览…"));
    debounce = setTimeout(render, 180);
  }
  function action(parent, id, label, callback) {
    const button = el("button", label, { id, type: "button", class: "panel-action" });
    button.addEventListener("click", callback);
    parent.append(button);
    return button;
  }
  function download() {
    const name = filename.value.trim().replace(/\.(md|markdown|txt)$/i, "").replace(/[\\/:*?"<>|\x00-\x1f]/g, "_").slice(0, 100) || "document";
    const url = URL.createObjectURL(new Blob([input.value], { type: "text/markdown;charset=utf-8" }));
    el("a", void 0, { href: url, download: name + ".md" }).click();
    setTimeout(() => URL.revokeObjectURL(url), 1e3);
    dirty = false;
  }
  action(toolbar, "md-import", t("Import file", "导入文件"), () => file.click());
  action(toolbar, "md-download", t("Download .md", "下载 .md"), download);
  action(toolbar, "md-copy", t("Copy source", "复制全文"), async () => {
    try {
      await navigator.clipboard.writeText(input.value);
      status(t("Markdown source copied", "已复制 Markdown 全文"));
    } catch {
      status(t("Copy failed. Select the source and copy manually.", "复制失败，请选中源文手动复制。"), true);
    }
  });
  function replace(value) {
    input.value = value;
    changed();
    editor.view.focus();
  }
  action(toolbar, "md-sample", t("Example", "填入示例"), () => {
    if (input.value && !confirm(t("Replace the current document with the example?", "用示例替换当前内容？"))) return;
    importJob++;
    replace(sample);
  });
  action(toolbar, "md-clear", t("Clear", "清空"), () => {
    if (input.value && !confirm(t("Clear the current Markdown document?", "清空当前 Markdown 内容？"))) return;
    importJob++;
    replace("");
  });
  action(leftBar, "md-search", t("Search", "搜索"), () => editor.search());
  for (const [view, label, panel] of [["edit", t("Edit", "编辑"), "md-source-panel"], ["preview", t("Preview", "预览"), "md-preview-panel"]]) {
    const button = action(tabs, "md-tab-" + view, label, () => {
      host.dataset.view = view;
      for (const tab of tabs.children) tab.setAttribute("aria-selected", String(tab === button));
    });
    button.setAttribute("role", "tab");
    button.setAttribute("aria-controls", panel);
    button.setAttribute("aria-selected", String(view === "edit"));
  }
  file.addEventListener("change", async () => {
    const selected = file.files[0];
    if (!selected) return;
    const current = ++importJob;
    try {
      if (selected.size > LIMIT) throw Error(t("Import limit: 1 MiB", "导入文件不能超过 1 MiB"));
      const text = new TextDecoder("utf-8", { fatal: true }).decode(await selected.arrayBuffer());
      if (current !== importJob) return;
      if (input.value && !confirm(t("Replace the current document with this file?", "用导入文件替换当前内容？"))) return;
      filename.value = selected.name.slice(0, 100);
      replace(text);
      dirty = false;
    } catch (error) {
      status(error instanceof TypeError ? t("Please import a UTF-8 text file.", "请导入 UTF-8 编码的文本文件。") : error.message, true);
    } finally {
      file.value = "";
    }
  });
  host.addEventListener("keydown", (event) => {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "s") {
      event.preventDefault();
      download();
    }
  });
  window.addEventListener("beforeunload", (event) => {
    if (dirty && input.value) {
      event.preventDefault();
      event.returnValue = "";
    }
  });
  window.addEventListener("pagehide", () => {
    importJob++;
    clearTimeout(debounce);
    stop();
  });
  window.addEventListener("pageshow", (event) => {
    if (event.persisted) render();
  });
  input.value = sample;
  editor = mountEditor(input, { extensions: [markdown()], label: t("Markdown source editor", "Markdown 源文编辑器"), onChange: changed });
  host.dataset.ready = "true";
  render();
}
export {
  setupMarkdown
};
