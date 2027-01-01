import { markdown } from "@codemirror/lang-markdown";
import { mountEditor } from "./editor.js";
import { localDraft } from "./local-draft.js";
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
  host.dataset.layout = "split";
  const toolbar = el("div", void 0, { class: "md-toolbar" });
  const tabs = el("div", void 0, { class: "md-tabs", role: "tablist", "aria-label": t("Workspace view", "工作区视图") });
  const grid = el("div", void 0, { class: "md-grid" });
  const divider = el("div", void 0, { id: "md-divider", role: "separator", tabindex: "0", "aria-label": t("Resize editor and preview", "调整编辑与预览宽度"), "aria-orientation": "vertical", "aria-controls": "md-source-panel md-preview-panel", "aria-valuemin": "25", "aria-valuemax": "75", "aria-valuenow": "50", title: t("Drag to resize; double-click to reset", "拖动调整宽度，双击恢复均分") });
  const left = el("section", void 0, { class: "md-panel md-source", id: "md-source-panel", "aria-labelledby": "md-source-label" });
  const right = el("section", void 0, { class: "md-panel md-result", id: "md-preview-panel", "aria-labelledby": "md-preview-label" });
  const leftBar = el("div", void 0, { class: "md-panel-bar" });
  leftBar.append(el("h2", t("Markdown source", "Markdown 编辑"), { id: "md-source-label" }));
  const rightBar = el("div", void 0, { class: "md-panel-bar" });
  rightBar.append(el("h2", t("Live preview", "实时预览"), { id: "md-preview-label" }), el("span", t("Rendered locally", "本地渲染")));
  const input = el("textarea", void 0, { id: "md-input", "aria-label": t("Markdown source", "Markdown 源文"), spellcheck: "false" });
  const preview = el("article", void 0, { id: "md-preview", class: "md-content", "aria-label": t("Markdown preview", "Markdown 预览"), tabindex: "0" });
  const state = el("p", "", { id: "md-status", role: "status", "aria-live": "polite" });
  const saveState = el("p", "", { id: "md-save-state", class: "local-save-state", role: "status", "aria-live": "polite" });
  const footer = el("div", void 0, { class: "md-footer" });
  footer.append(state, saveState);
  const file = el("input", void 0, { id: "md-file", type: "file", accept: ".md,.markdown,.txt,text/markdown,text/plain", hidden: "" });
  left.append(leftBar, input);
  right.append(rightBar, preview);
  grid.append(left, divider, right);
  host.append(toolbar, tabs, grid, footer, file);
  let worker, busy = false, job = 0, debounce, deadline, importJob = 0, editor, draft;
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
        status(t("Preview updated · processed locally", "预览已更新 · 已在浏览器本地处理"));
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
    draft?.changed();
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
    const url = URL.createObjectURL(new Blob([input.value], { type: "text/markdown;charset=utf-8" }));
    el("a", void 0, { href: url, download: "document.md" }).click();
    setTimeout(() => URL.revokeObjectURL(url), 1e3);
    draft.save();
  }
  action(toolbar, "md-import", t("Import", "导入"), () => file.click()).title = t("Import .md or .txt file", "导入 .md 或 .txt 文件");
  action(toolbar, "md-download", t("Export", "导出"), download).title = t("Export as .md (Ctrl/Cmd+S)", "导出为 .md（Ctrl/Cmd+S）");
  action(toolbar, "md-copy", t("Copy", "复制"), async () => {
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
  action(toolbar, "md-sample", t("Example", "示例"), () => {
    if (input.value && !confirm(t("Replace the current document with the example?", "用示例替换当前内容？"))) return;
    importJob++;
    replace(sample);
  });
  action(toolbar, "md-clear", t("Clear", "清空"), () => {
    if (input.value && !confirm(t("Clear the current Markdown document?", "清空当前 Markdown 内容？"))) return;
    importJob++;
    replace("");
  }).classList.add("panel-action-danger");
  const toggleFullscreen = async (panel) => {
    try {
      if (document.fullscreenElement) await document.exitFullscreen();
      else await panel.requestFullscreen();
    } catch {
      status(t("Fullscreen unavailable", "全屏不可用"), true);
    }
  };
  const leftTools = el("div", void 0, { class: "md-panel-tools" });
  action(leftTools, "md-search", t("Find", "查找"), () => editor.search());
  const leftFs = action(leftTools, "md-fullscreen-source", "⛶", () => toggleFullscreen(left));
  leftFs.setAttribute("aria-label", t("Fullscreen editor", "全屏编辑器"));
  leftFs.title = t("Fullscreen editor", "全屏编辑器");
  leftBar.append(leftTools);
  const rightTools = el("div", void 0, { class: "md-panel-tools" });
  rightTools.append(rightBar.lastChild);
  const rightFs = action(rightTools, "md-fullscreen-preview", "⛶", () => toggleFullscreen(right));
  rightFs.setAttribute("aria-label", t("Fullscreen preview", "全屏预览"));
  rightFs.title = t("Fullscreen preview", "全屏预览");
  rightBar.append(rightTools);
  const previewToggle = action(toolbar, "md-preview-toggle", t("Preview only", "仅预览"), () => setLayout(host.dataset.layout === "preview" ? "split" : "preview"));
  previewToggle.setAttribute("aria-pressed", "false");
  previewToggle.setAttribute("aria-controls", "md-source-panel md-preview-panel");
  function setLayout(layout) {
    host.dataset.layout = layout;
    previewToggle.textContent = layout === "preview" ? t("Back to split view", "返回双栏") : t("Preview only", "仅预览");
    previewToggle.setAttribute("aria-pressed", String(layout === "preview"));
    setView(layout === "preview" ? "preview" : "edit");
    if (layout === "split") editor?.view.requestMeasure();
  }
  function setView(view) {
    host.dataset.view = view;
    for (const tab of tabs.children) tab.setAttribute("aria-selected", String(tab.id === "md-tab-" + view));
  }
  let panelRatio = 50;
  function resizePanels(value) {
    panelRatio = Math.min(75, Math.max(25, value));
    grid.style.setProperty("--md-left", panelRatio + "fr");
    grid.style.setProperty("--md-right", 100 - panelRatio + "fr");
    divider.setAttribute("aria-valuenow", String(Math.round(panelRatio)));
  }
  divider.addEventListener("pointerdown", (event) => {
    if (event.button !== 0) return;
    event.preventDefault();
    divider.focus();
    divider.setPointerCapture(event.pointerId);
    divider.classList.add("dragging");
  });
  divider.addEventListener("pointermove", (event) => {
    if (!divider.hasPointerCapture(event.pointerId)) return;
    const box = grid.getBoundingClientRect();
    resizePanels((event.clientX - box.left - 5) / (box.width - 10) * 100);
  });
  const release = (event) => {
    if (divider.hasPointerCapture(event.pointerId)) divider.releasePointerCapture(event.pointerId);
    divider.classList.remove("dragging");
  };
  divider.addEventListener("pointerup", release);
  divider.addEventListener("pointercancel", release);
  divider.addEventListener("lostpointercapture", () => divider.classList.remove("dragging"));
  divider.addEventListener("dblclick", () => resizePanels(50));
  divider.addEventListener("keydown", (event) => {
    const value = { ArrowLeft: panelRatio - 2, ArrowRight: panelRatio + 2, Home: 25, End: 75 }[event.key];
    if (value === void 0) return;
    event.preventDefault();
    resizePanels(value);
  });
  for (const [view, label, panel] of [["edit", t("Edit", "编辑"), "md-source-panel"], ["preview", t("Preview", "预览"), "md-preview-panel"]]) {
    const button = action(tabs, "md-tab-" + view, label, () => {
      if (view === "edit") setLayout("split");
      else setView(view);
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
      replace(text);
      draft.save();
    } catch (error) {
      status(error instanceof TypeError ? t("Please import a UTF-8 text file.", "请导入 UTF-8 编码的文本文件。") : error.message, true);
    } finally {
      file.value = "";
    }
  });
  function downloadShortcut(event) {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "s") {
      event.preventDefault();
      download();
    }
  }
  host.addEventListener("keydown", downloadShortcut);
  document.querySelector(".tool-heading")?.addEventListener("keydown", downloadShortcut);
  window.addEventListener("pagehide", () => {
    importJob++;
    clearTimeout(debounce);
    stop();
  });
  window.addEventListener("pageshow", (event) => {
    if (event.persisted) render();
  });
  draft = localDraft({
    key: "dev-toolbox.markdown.v1",
    host,
    initialValue: { filename: "document.md", text: sample },
    validate(value) {
      if (!value || typeof value.filename !== "string" || value.filename.length > 100 || typeof value.text !== "string" || new TextEncoder().encode(value.text).length > LIMIT) throw new RangeError(t("Draft limit: 1 MiB", "草稿上限 1 MiB"));
    },
    getValue: () => ({ filename: "document.md", text: input.value }),
    applyValue(value) {
      input.value = value.text;
      if (editor) {
        job++;
        clearTimeout(debounce);
        stop();
        render();
      }
    },
    status(message, error) {
      saveState.textContent = message;
      saveState.classList.toggle("error", Boolean(error));
    }
  });
  editor = mountEditor(input, { extensions: [markdown()], label: t("Markdown source editor", "Markdown 源文编辑器"), onChange: changed });
  host.dataset.ready = "true";
  render();
}
export {
  setupMarkdown
};
