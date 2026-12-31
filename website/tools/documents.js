import { LIMITS, checkFiles, parsePages } from "./document-core.js";
import { getDocument, GlobalWorkerOptions } from "pdfjs-dist/legacy/build/pdf.mjs";
function setupDocuments(host) {
  const zh = document.documentElement.lang === "zh-CN", t = (en, cn) => zh ? cn : en, tool = host.dataset.tool;
  const version = "?v=" + host.dataset.assetVersion;
  GlobalWorkerOptions.workerSrc = "/assets/tools/pdf-preview-worker.js" + version;
  const el = (tag, text, attrs = {}) => {
    const n = document.createElement(tag);
    if (text !== void 0) n.textContent = text;
    for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, v);
    return n;
  };
  const button = (parent, id, text, fn) => {
    const b = el("button", text, { type: "button", id, class: "doc-button" });
    b.addEventListener("click", fn);
    parent.append(b);
    return b;
  };
  let files = [], pages = [], activeId = null, busy = false, epoch = 0, view = 0, worker = null, serial = 0, downloadUrl = null, result = null;
  const pending = /* @__PURE__ */ new Map(), previews = /* @__PURE__ */ new Map(), renderTasks = /* @__PURE__ */ new Set(), imageUrls = /* @__PURE__ */ new Set();
  let observer, queue = [], pumping = false;
  host.classList.add("document-workspace");
  const steps = el("div", void 0, { class: "document-steps" });
  const stepNodes = [t("01  Choose files", "01  选择文件"), t("02  Arrange & preview", "02  整理与预览"), t("03  Export locally", "03  本地导出")].map((s) => {
    const node = el("span", s);
    steps.append(node);
    return node;
  });
  host.append(steps);
  const layout = el("div", void 0, { class: "document-layout" }), settings = el("aside", void 0, { class: "document-settings", "aria-label": t("Files and settings", "文件与设置") }), work = el("section", void 0, { class: "document-preview" });
  layout.append(settings, work);
  host.append(layout);
  const drop = el("label", void 0, { class: "document-drop", tabindex: "0" }), picker = el("input", void 0, { id: "doc-files", type: "file", class: "visually-hidden", "aria-label": t("Choose local files", "选择本地文件"), accept: tool === "images-to-pdf" ? "image/png,image/jpeg,image/webp" : ".pdf,application/pdf" });
  if (tool !== "pdf-pages") picker.multiple = true;
  drop.append(el("strong", tool === "images-to-pdf" ? t("Drop images here", "拖入图片") : tool === "pdf-pages" ? t("Drop a PDF here", "拖入 PDF 文件") : t("Drop PDFs here", "拖入 PDF 文件")), el("span", t("or click to choose local files", "或点击选择本地文件")), el("span", tool === "images-to-pdf" ? t("Choose images", "选择图片") : t("Choose PDF", "选择 PDF"), { class: "doc-button doc-drop-btn", "aria-hidden": "true" }), picker);
  settings.append(drop);
  const limitText = tool === "pdf-pages"
    ? t("1 PDF · up to 32 MiB · up to 300 pages", "单个 PDF · 最大 32 MiB · 最多 300 页")
    : tool === "images-to-pdf"
      ? t("Up to 50 JPEG/PNG/WebP images · 32 MiB each · 64 MiB total", "最多 50 张 JPEG/PNG/WebP 图片 · 单张 32 MiB · 总计 64 MiB")
      : t("2–50 PDFs · 32 MiB each · 64 MiB total · up to 300 pages", "2–50 个 PDF · 单个 32 MiB · 总计 64 MiB · 共最多 300 页");
  const limit = el("p", limitText, { class: "document-limit" });
  settings.append(limit);
  const list = el("div", void 0, { id: "doc-file-list", class: "document-file-list" });
  settings.append(list);
  list.hidden = tool === "pdf-merge";
  const controls = el("div", void 0, { class: "document-options" });
  settings.append(controls);
  function select(id, label, options) {
    const wrap = el("label", void 0, { class: "document-field" }), s = el("select", void 0, { id });
    wrap.append(el("span", label), s);
    for (const [v, text] of options) s.append(el("option", text, { value: v }));
    controls.append(wrap);
    s.addEventListener("change", invalidate);
    return s;
  }
  function field(id, label, placeholder = "") {
    const wrap = el("label", void 0, { class: "document-field" }), input = el("input", void 0, { id, type: "text", placeholder, autocomplete: "off" });
    wrap.append(el("span", label), input);
    controls.append(wrap);
    return input;
  }
  let range, mode, groups, paper, orientation, margin;
  if (tool === "pdf-pages") {
    range = field("doc-range", t("Original page numbers, in export order", "原始页码，按填写顺序排列"), "1-3,5");
    button(controls, "doc-apply-range", t("Select & arrange pages", "选择并排列页码"), () => {
      try {
        if (busy || !files[0]) return;
        const indices = parsePages(range.value, files[0].count), byIndex = new Map(pages.map((p) => [p.index, p]));
        if (indices.some((i) => !byIndex.has(i))) throw Error(t("A requested page was deleted. Restore original pages first.", "包含已删除的页，请先恢复原始页。"));
        const selected = new Set(indices);
        pages = [...indices.map((i) => ({ ...byIndex.get(i), selected: true })), ...pages.filter((p) => !selected.has(p.index)).map((p) => ({ ...p, selected: false }))];
        invalidate();
        render();
      } catch (e) {
        status(e.message, true);
      }
    });
    mode = select("doc-mode", t("Export mode", "导出方式"), [["single", t("Selected pages → one PDF", "所选页面 → 一个 PDF")], ["each", t("One PDF per selected page (ZIP)", "逐页拆分（ZIP）")], ["groups", t("Split by page groups (ZIP)", "按页码分组拆分（ZIP）")]]);
    groups = field("doc-groups", t("Groups use original page numbers", "分组使用原始页码"), "1-3;4-6");
    groups.parentElement.hidden = true;
    mode.addEventListener("change", () => {
      groups.parentElement.hidden = mode.value !== "groups";
    });
    groups.addEventListener("input", invalidate);
  }
  if (tool === "images-to-pdf") {
    paper = select("doc-paper", t("Page size", "纸张尺寸"), [["a4", "A4"], ["letter", "Letter"], ["fit", t("Fit image (96 dpi)", "适应图片（96 dpi）")]]);
    orientation = select("doc-orientation", t("Orientation", "页面方向"), [["portrait", t("Portrait", "纵向")], ["landscape", t("Landscape", "横向")]]);
    margin = select("doc-margin", t("Margin", "页面边距"), [["24", t("Normal (24 pt)", "常规（24 pt）")], ["12", t("Small (12 pt)", "窄（12 pt）")], ["36", t("Large (36 pt)", "宽（36 pt）")], ["0", t("None", "无边距")]]);
    controls.append(el("p", t("JPEG / PNG / WebP. Photos are orientation-corrected and normalized to at most 4096 px on the long edge; images over 24 MP are rejected.", "支持 JPEG / PNG / WebP。导出时校正照片方向，长边最多 4096 像素；超过 2400 万像素的图片会报错。"), { class: "document-limit" }));
    paper.addEventListener("change", () => {
      orientation.disabled = busy || paper.value === "fit";
    });
  }
  const filename = field("doc-name", t("Output filename", "输出文件名"));
  filename.value = tool === "pdf-merge" ? "merged" : tool === "pdf-pages" ? "pdf-pages" : "images";
  filename.maxLength = 100;
  const actions = el("div", void 0, { class: "document-actions" });
  settings.append(actions);
  const exportButton = button(actions, "doc-export", t("Generate file", "生成文件"), exportDocument);
  exportButton.classList.add("primary");
  const downloadButton = button(actions, "doc-download", t("Download", "下载文件"), () => {
    if (!downloadUrl || !result) return;
    const name = filename.value.trim().replace(/\.(pdf|zip)$/i, "").replace(/[\\/:*?"<>|\x00-\x1f]/g, "_").slice(0, 100) || "document";
    const a = el("a", void 0, { href: downloadUrl, download: name + (result.type === "application/zip" ? ".zip" : ".pdf") });
    a.click();
  });
  downloadButton.disabled = true;
  button(actions, "doc-clear", t("Clear / cancel", "清空 / 取消"), () => reset(t("Cleared. Files were not uploaded.", "已清空，文件未上传。")));
  const statusEl = el("p", t("Choose files to begin. All processing stays in this browser.", "请选择文件开始，所有处理均在当前浏览器内完成。"), { id: "doc-status", role: "status", "aria-live": "polite" });
  settings.append(statusEl);
  const progressBox = el("div", void 0, { id: "doc-progress-box", class: "document-progress", hidden: "" });
  const progressLabel = el("p", "", { id: "doc-progress-label", "aria-live": "polite" }), progressBar = el("progress", void 0, { id: "doc-progress", max: "100", value: "0", "aria-labelledby": "doc-progress-label" });
  progressBox.append(progressLabel, progressBar);
  settings.append(progressBox);
  function mergeProgress(progress) {
    progressBox.hidden = false;
    if (progress.percent === null) progressBar.removeAttribute("value");
    else progressBar.value = progress.percent;
    const message = progress.stage === "loading" ? t(`Reading PDFs ${progress.currentFile} / ${progress.totalFiles}`, `读取 PDF：${progress.currentFile} / ${progress.totalFiles}`) : progress.stage === "saving" ? t(`All ${progress.totalPages} pages processed. Writing PDF…`, `已处理全部 ${progress.totalPages} 页，正在写入 PDF…`) : progress.stage === "done" ? t("Complete · 100%", "完成 · 100%") : t(`File ${progress.currentFile} / ${progress.totalFiles} · pages ${progress.completedPages} / ${progress.totalPages} · ${progress.percent}%`, `文件 ${progress.currentFile} / ${progress.totalFiles} · 页面 ${progress.completedPages} / ${progress.totalPages} · ${progress.percent}%`);
    progressLabel.textContent = message;
    progressBar.setAttribute("aria-valuetext", message);
    status(message);
  }
  const heading = el("div", void 0, { class: "document-preview-bar" }), summary = el("h2", t("Page preview", "页面预览"), { id: "doc-summary" }), pageActions = el("div", void 0, { class: "document-page-actions" });
  heading.append(summary, pageActions);
  work.append(heading);
  if (tool === "pdf-merge") work.append(el("p", t("Drag PDF cards to reorder. Files merge left to right, top to bottom. On touchscreens, drag the grip or use the move buttons.", "拖动 PDF 卡片调整顺序，按从左到右、从上到下合并。触屏可拖动手柄，或使用移动按钮。"), { id: "doc-sort-hint", class: "document-sort-hint" }));
  const cards = el("div", void 0, { id: "doc-cards", class: "document-cards" });
  work.append(cards);
  cards.addEventListener("dragover", (event) => {
    if ([...event.dataTransfer.types].includes("Files")) event.preventDefault();
  });
  cards.addEventListener("drop", (event) => {
    if (event.dataTransfer.files.length) {
      event.preventDefault();
      addFiles([...event.dataTransfer.files]);
    }
  });
  let draggingId = null, touchTarget = null;
  function clearDrag() {
    draggingId = null;
    touchTarget = null;
    for (const card of cards.querySelectorAll(".dragging,.drop-target")) card.classList.remove("dragging", "drop-target");
  }
  function reorderFile(id, target) {
    if (busy) return;
    const from = files.findIndex((f) => f.id === id), to = files.findIndex((f) => f.id === target);
    clearDrag();
    if (from < 0 || to < 0 || from === to) return;
    const [item] = files.splice(from, 1);
    files.splice(to, 0, item);
    invalidate();
    render();
  }
  function targetCard(card) {
    for (const other of cards.querySelectorAll(".drop-target")) other.classList.remove("drop-target");
    if (card && card.dataset.mergeFile !== draggingId) {
      card.classList.add("drop-target");
      touchTarget = card.dataset.mergeFile;
    } else touchTarget = null;
  }
  function wireDrag(card, grip, id) {
    card.addEventListener("dragstart", (event) => {
      if (busy) {
        event.preventDefault();
        return;
      }
      draggingId = id;
      event.dataTransfer.effectAllowed = "move";
      event.dataTransfer.setData("text/plain", id);
      card.classList.add("dragging");
    });
    card.addEventListener("dragover", (event) => {
      if (!busy && draggingId) {
        event.preventDefault();
        event.dataTransfer.dropEffect = "move";
        targetCard(card);
      }
    });
    card.addEventListener("drop", (event) => {
      if (draggingId) {
        event.preventDefault();
        event.stopPropagation();
        reorderFile(draggingId, id);
      }
    });
    card.addEventListener("dragend", clearDrag);
    grip.addEventListener("keydown", (event) => {
      if (!busy && ["ArrowLeft", "ArrowUp", "ArrowRight", "ArrowDown"].includes(event.key)) {
        event.preventDefault();
        const index = files.findIndex((f) => f.id === id), delta = ["ArrowLeft", "ArrowUp"].includes(event.key) ? -1 : 1;
        if (files[index + delta]) {
          reorderFile(id, files[index + delta].id);
          cards.querySelector(`[data-merge-file="${id}"] .merge-drag-grip`)?.focus();
        }
      }
    });
    grip.addEventListener("pointerdown", (event) => {
      if (busy || event.pointerType === "mouse") return;
      event.preventDefault();
      draggingId = id;
      grip.setPointerCapture(event.pointerId);
      card.classList.add("dragging");
    });
    grip.addEventListener("pointermove", (event) => {
      if (!draggingId || !grip.hasPointerCapture(event.pointerId)) return;
      event.preventDefault();
      const rect = cards.getBoundingClientRect();
      if (event.clientY < rect.top + 35) cards.scrollTop -= 12;
      else if (event.clientY > rect.bottom - 35) cards.scrollTop += 12;
      targetCard(document.elementFromPoint(event.clientX, event.clientY)?.closest("[data-merge-file]"));
    });
    grip.addEventListener("pointerup", (event) => {
      if (!grip.hasPointerCapture(event.pointerId)) return;
      const target = touchTarget;
      grip.releasePointerCapture(event.pointerId);
      clearDrag();
      if (target) reorderFile(id, target);
    });
    grip.addEventListener("pointercancel", clearDrag);
  }
  if (tool === "pdf-pages") {
    for (const [id, text, fn] of [
      ["doc-select-all", t("All", "全选"), () => pages.forEach((p) => p.selected = true)],
      ["doc-select-none", t("None", "取消选择"), () => pages.forEach((p) => p.selected = false)],
      ["doc-invert", t("Invert", "反选"), () => pages.forEach((p) => p.selected = !p.selected)],
      ["doc-rotate-selected", t("Rotate selected", "旋转所选页"), () => pages.forEach((p) => {
        if (p.selected) p.rotation = (p.rotation + 90) % 360;
      })],
      ["doc-delete-selected", t("Delete selected", "删除所选页"), () => {
        pages = pages.filter((p) => !p.selected);
      }],
      ["doc-restore", t("Restore originals", "恢复原始页"), () => {
        if (files[0]) pages = Array.from({ length: files[0].count }, (_, index) => ({ index, rotation: 0, selected: true }));
      }]
    ]) button(pageActions, id, text, () => {
      if (busy) return;
      fn();
      invalidate();
      render();
    });
  }
  if (tool !== "images-to-pdf") work.append(el("p", t("This tool copies PDF pages without rasterizing text. Bookmarks, interactive forms and digital signatures are not guaranteed to survive edits. Encrypted PDFs are not supported.", "以 PDF 页面方式处理，文字不会转成图片。书签、交互表单和数字签名不保证保留，暂不支持加密 PDF。"), { class: "document-note" }));
  function status(message, error = false) {
    statusEl.textContent = message;
    statusEl.classList.toggle("error", error);
  }
  function invalidate() {
    const hadOutput = Boolean(result || downloadUrl);
    if (downloadUrl) URL.revokeObjectURL(downloadUrl);
    downloadUrl = null;
    result = null;
    downloadButton.disabled = true;
    progressBox.hidden = true;
    if (hadOutput) status(t("Files or settings changed. Generate the file again.", "文件或设置已修改，请重新生成文件。"));
  }
  function updateSteps() {
    const active = !files.length ? 0 : downloadUrl ? 2 : 1;
    stepNodes.forEach((node, i) => {
      node.classList.toggle("active", i === active);
      node.classList.toggle("done", i < active);
    });
  }
  function updateControls() {
    if (busy) for (const node of host.querySelectorAll(".document-cards button,.document-cards input,.document-file-list button")) node.disabled = true;
    exportButton.disabled = busy || (tool === "pdf-merge" ? files.length < 2 : tool === "pdf-pages" ? !pages.some((p) => p.selected) : !files.length);
    downloadButton.disabled = busy || !downloadUrl;
    picker.disabled = busy;
    for (const n of controls.querySelectorAll("input,select,button")) n.disabled = busy;
    if (orientation) orientation.disabled = busy || paper.value === "fit";
    for (const n of pageActions.querySelectorAll("button")) n.disabled = busy || !files.length;
    updateSteps();
  }
  function setBusy(value) {
    busy = value;
    host.setAttribute("aria-busy", String(value));
    updateControls();
  }
  function startWorker() {
    if (worker) return;
    worker = new Worker("/assets/tools/document-worker.js" + version, { type: "module" });
    worker.onmessage = ({ data }) => {
      const job = pending.get(data.requestId);
      if (!job) return;
      if (data.progress) {
        if (typeof data.progress === "object") mergeProgress(data.progress);
        else status(t("Processing images: ", "正在处理图片：") + data.progress);
        return;
      }
      clearTimeout(job.timer);
      pending.delete(data.requestId);
      data.error ? job.reject(Error(data.error)) : job.resolve(data.result);
    };
    worker.onerror = () => reset(t("Document engine failed. Please select files again.", "文档引擎出错，请重新选择文件。"), true);
  }
  function request(data, transfer = []) {
    startWorker();
    const requestId = ++serial;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => reset(t("Processing exceeded 90 seconds. Try fewer files.", "处理超过 90 秒，已终止，请减少文件数量。"), true), 9e4);
      pending.set(requestId, { resolve, reject, timer });
      worker.postMessage({ ...data, requestId }, transfer);
    });
  }
  function reset(message, error = false) {
    clearDrag();
    epoch++;
    view++;
    worker?.terminate();
    worker = null;
    for (const job of pending.values()) {
      clearTimeout(job.timer);
      job.reject(Error("Cancelled"));
    }
    pending.clear();
    for (const task of renderTasks) task.cancel();
    renderTasks.clear();
    for (const item of previews.values()) item.task?.destroy().catch(() => {
    });
    previews.clear();
    for (const url of imageUrls) URL.revokeObjectURL(url);
    imageUrls.clear();
    files = [];
    pages = [];
    activeId = null;
    picker.value = "";
    if (range) range.value = "";
    invalidate();
    setBusy(false);
    render();
    status(message, error);
  }
  async function addFiles(incoming) {
    if (busy || !incoming.length) return;
    const current = epoch;
    try {
      if (tool === "pdf-pages" && incoming.length !== 1) throw Error(t("Choose one PDF for page management.", "页面管理请选择一个 PDF。"));
      checkFiles(tool === "pdf-pages" ? incoming : [...files.map((f) => f.file), ...incoming]);
      for (const f of incoming) {
        const valid = tool === "images-to-pdf" ? /^image\/(png|jpeg|webp)$/.test(f.type) : /\.pdf$/i.test(f.name) || f.type === "application/pdf";
        if (!valid) throw Error(t("Unsupported file: ", "不支持的文件：") + f.name);
      }
      setBusy(true);
      invalidate();
      for (const file of incoming) {
        status(t("Reading: ", "正在读取：") + file.name);
        const item = { id: crypto.randomUUID(), file, name: file.name, rotation: 0 };
        if (tool !== "images-to-pdf") {
          const data = await file.arrayBuffer();
          if (current !== epoch) return;
          const info = await request({ type: "add", id: item.id, bytes: data }, [data]);
          if (current !== epoch) return;
          item.count = info.count;
          const total = tool === "pdf-pages" ? info.count : files.reduce((n, f) => n + f.count, 0) + info.count;
          if (total > LIMITS.pages) {
            await request({ type: "remove", id: item.id });
            throw Error(t("Total pages exceed 300.", "PDF 总页数超过 300。"));
          }
          if (tool === "pdf-pages") {
            for (const old of files) await request({ type: "remove", id: old.id });
            for (const old of previews.values()) old.task?.destroy().catch(() => {
            });
            previews.clear();
            files = [];
            pages = Array.from({ length: item.count }, (_, index) => ({ index, rotation: 0, selected: true }));
          }
        } else {
          item.url = URL.createObjectURL(file);
          imageUrls.add(item.url);
        }
        files.push(item);
        activeId = item.id;
        render();
      }
      status(t(`${files.length} files ready. Arrange them, then generate.`, `${files.length} 个文件已就绪，整理后点击生成文件。`));
    } catch (e) {
      if (current === epoch) status(e.message, true);
    } finally {
      if (current === epoch) {
        picker.value = "";
        setBusy(false);
        render();
      }
    }
  }
  picker.addEventListener("change", () => addFiles([...picker.files]));
  drop.addEventListener("keydown", (e) => {
    if (["Enter", " "].includes(e.key)) {
      e.preventDefault();
      if (!busy) picker.click();
    }
  });
  for (const type of ["dragenter", "dragover"]) drop.addEventListener(type, (e) => {
    e.preventDefault();
    drop.classList.add("drag-over");
  });
  for (const type of ["dragleave", "drop"]) drop.addEventListener(type, (e) => {
    e.preventDefault();
    drop.classList.remove("drag-over");
    if (type === "drop") addFiles([...e.dataTransfer.files]);
  });
  function move(items, index, delta) {
    if (busy) return;
    const next = index + delta;
    if (next < 0 || next >= items.length) return;
    [items[index], items[next]] = [items[next], items[index]];
    invalidate();
    render();
  }
  async function removeFile(id) {
    if (busy) return;
    const item = files.find((f) => f.id === id);
    files = files.filter((f) => f.id !== id);
    if (item?.url) {
      URL.revokeObjectURL(item.url);
      imageUrls.delete(item.url);
    }
    previews.get(id)?.task?.destroy().catch(() => {
    });
    previews.delete(id);
    if (tool !== "images-to-pdf") request({ type: "remove", id }).catch(() => {
    });
    if (activeId === id) activeId = files[0]?.id;
    if (tool === "pdf-pages") pages = [];
    invalidate();
    render();
  }
  function wireCardDrag(card, itemList, getId, id) {
    card.draggable = !busy;
    card.dataset.sortKey = String(id);
    card.addEventListener("dragstart", (event) => {
      if (busy) {
        event.preventDefault();
        return;
      }
      draggingId = String(id);
      event.dataTransfer.effectAllowed = "move";
      event.dataTransfer.setData("text/plain", String(id));
      card.classList.add("dragging");
    });
    card.addEventListener("dragover", (event) => {
      if (!busy && draggingId) {
        event.preventDefault();
        event.dataTransfer.dropEffect = "move";
        for (const other of cards.querySelectorAll(".drop-target")) other.classList.remove("drop-target");
        if (card.dataset.sortKey !== draggingId) card.classList.add("drop-target");
      }
    });
    card.addEventListener("drop", (event) => {
      if (draggingId) {
        event.preventDefault();
        event.stopPropagation();
        const from = itemList.findIndex((item) => String(getId(item)) === draggingId);
        const to = itemList.findIndex((item) => String(getId(item)) === String(id));
        clearDrag();
        if (from >= 0 && to >= 0 && from !== to) {
          const [moved] = itemList.splice(from, 1);
          itemList.splice(to, 0, moved);
          invalidate();
          render();
        }
      }
    });
    card.addEventListener("dragend", clearDrag);
  }
  function render() {
    const version2 = ++view;
    observer?.disconnect();
    queue = [];
    for (const task of renderTasks) task.cancel();
    renderTasks.clear();
    list.replaceChildren();
    cards.replaceChildren();
    files.forEach((item, index) => {
      const row = el("div", void 0, { class: "document-file" + (item.id === activeId ? " active" : ""), "data-file": item.id });
      const name = button(row, "", `${index + 1}. ${item.name}`, () => {
        if (busy) return;
        activeId = item.id;
        render();
      });
      name.classList.add("file-name");
      name.title = item.name;
      row.append(el("small", `${(item.file.size / 1048576).toFixed(2)} MiB` + (item.count ? ` · ${item.count} ${t("pages", "页")}` : "")));
      const actions2 = el("div", void 0, { class: "file-actions" });
      row.append(actions2);
      for (const [text, title, fn, disabled] of [["↑", t("Move file up", "文件上移"), () => move(files, index, -1), index === 0], ["↓", t("Move file down", "文件下移"), () => move(files, index, 1), index === files.length - 1], ["×", t("Remove file", "移除文件"), () => removeFile(item.id), false]]) {
        const b = button(actions2, "", text, fn);
        b.setAttribute("aria-label", title);
        b.disabled = busy || disabled;
      }
      list.append(row);
    });
    if (!files.length) {
      summary.textContent = t("Page preview", "页面预览");
      cards.append(el("div", t("Choose local files. Preview and arrange pages here before exporting.", "选择本地文件后，可在这里预览、整理页面并导出。"), { class: "document-empty" }));
      updateControls();
      return;
    }
    if (tool === "pdf-merge") {
      summary.textContent = t(`${files.length} PDFs · ${files.reduce((n, f) => n + f.count, 0)} pages`, `${files.length} 个 PDF · 共 ${files.reduce((n, f) => n + f.count, 0)} 页`);
      const jobs = /* @__PURE__ */ new WeakMap();
      observer = new IntersectionObserver((entries) => {
        for (const entry of entries) if (entry.isIntersecting) {
          observer.unobserve(entry.target);
          queue.push(jobs.get(entry.target));
        }
        pump();
      }, { rootMargin: "250px" });
      files.forEach((item, index) => {
        const card = el("article", void 0, { class: "document-page merge-file-card", "data-merge-file": item.id, draggable: String(!busy), "aria-label": `${index + 1}. ${item.name}` });
        const head = el("div", void 0, { class: "merge-file-heading" }), grip = el("span", "⠿", { class: "merge-drag-grip", role: "button", tabindex: "0", "aria-label": t("Drag to reorder PDF", "拖动调整 PDF 顺序"), "aria-describedby": "doc-sort-hint" });
        head.append(el("span", String(index + 1).padStart(2, "0"), { class: "merge-file-number" }), grip);
        const remove = button(head, "", "×", () => removeFile(item.id));
        remove.setAttribute("aria-label", t("Remove PDF", "移除 PDF"));
        remove.disabled = busy;
        const frame = el("div", void 0, { class: "document-thumb" });
        frame.append(el("span", t("Loading first page…", "加载首页预览…")));
        const name = el("h3", item.name, { class: "merge-file-name", title: item.name }), info = el("p", `${item.count} ${t("pages", "页")} · ${(item.file.size / 1048576).toFixed(2)} MiB`, { class: "merge-file-info" }), ops = el("div", void 0, { class: "document-page-tools" });
        for (const [delta, label] of [[-1, t("Move PDF earlier", "PDF 前移")], [1, t("Move PDF later", "PDF 后移")]]) {
          const b = button(ops, "", delta < 0 ? "←" : "→", () => move(files, index, delta));
          b.setAttribute("aria-label", label);
          b.disabled = busy || index + delta < 0 || index + delta >= files.length;
        }
        card.append(head, frame, name, info, ops);
        cards.append(card);
        wireDrag(card, grip, item.id);
        jobs.set(frame, { item, index: 0, rotation: 0, frame, version: version2 });
        observer.observe(frame);
      });
    } else if (tool === "images-to-pdf") {
      summary.textContent = t(`${files.length} images → ${files.length} PDF pages`, `${files.length} 张图片 → ${files.length} 页 PDF`);
      files.forEach((item, index) => {
        const card = pageCard(index, item.name);
        card.classList.add("sortable-card");
        wireCardDrag(card, files, (x) => x.id, item.id);
        const frame = card.querySelector(".document-thumb"), img = el("img", void 0, { src: item.url, alt: item.name, loading: "lazy", decoding: "async" });
        img.style.transform = `rotate(${item.rotation}deg)`;
        frame.append(img);
        const ops = card.lastChild;
        const leftBtn = button(ops, "", "←", () => move(files, index, -1));
        leftBtn.setAttribute("aria-label", t("Move image earlier", "图片前移"));
        leftBtn.disabled = busy || index === 0;
        const rightBtn = button(ops, "", "→", () => move(files, index, 1));
        rightBtn.setAttribute("aria-label", t("Move image later", "图片后移"));
        rightBtn.disabled = busy || index === files.length - 1;
        button(ops, "", t("Rotate", "旋转"), () => {
          if (busy) return;
          item.rotation = (item.rotation + 90) % 360;
          invalidate();
          render();
        }).disabled = busy;
        button(ops, "", t("Delete", "删除"), () => removeFile(item.id)).disabled = busy;
      });
    } else {
      const item = files.find((f) => f.id === activeId) || files[0], model = tool === "pdf-pages" ? pages : Array.from({ length: item.count }, (_, index) => ({ index, rotation: 0, selected: true }));
      summary.textContent = tool === "pdf-pages" ? t(`${pages.filter((p) => p.selected).length} / ${pages.length} selected`, `${pages.filter((p) => p.selected).length} / ${pages.length} 页已选`) : `${item.name} · ${item.count} ${t("pages", "页")}`;
      const jobs = /* @__PURE__ */ new WeakMap();
      observer = new IntersectionObserver((entries) => {
        for (const entry of entries) if (entry.isIntersecting) {
          observer.unobserve(entry.target);
          queue.push(jobs.get(entry.target));
        }
        pump();
      }, { rootMargin: "250px" });
      model.forEach((p, index) => {
        const card = pageCard(index, t(`Original page ${p.index + 1}`, `原始第 ${p.index + 1} 页`));
        card.dataset.page = String(p.index + 1);
        card.classList.toggle("selected", p.selected);
        if (tool === "pdf-pages") {
          card.classList.add("sortable-card");
          wireCardDrag(card, pages, (x) => x.index, p.index);
          const cb = el("input", void 0, { type: "checkbox", "aria-label": t(`Select page ${p.index + 1}`, `选择第 ${p.index + 1} 页`) });
          cb.checked = p.selected;
          cb.disabled = busy;
          cb.addEventListener("change", () => {
            p.selected = cb.checked;
            invalidate();
            render();
          });
          card.firstChild.prepend(cb);
          const ops = card.lastChild;
          for (const [label, title, fn, disabled] of [["←", t("Move page earlier", "页面前移"), () => move(pages, index, -1), index === 0], ["→", t("Move page later", "页面后移"), () => move(pages, index, 1), index === model.length - 1], ["↻", t("Rotate page 90°", "页面旋转 90°"), () => {
            p.rotation = (p.rotation + 90) % 360;
            invalidate();
            render();
          }, false], ["×", t("Delete page", "删除页面"), () => {
            pages = pages.filter((x) => x !== p);
            invalidate();
            render();
          }, false]]) {
            const b = button(ops, "", label, () => {
              if (!busy) fn();
            });
            b.setAttribute("aria-label", title);
            b.disabled = busy || disabled;
          }
        }
        const frame = card.querySelector(".document-thumb");
        frame.append(el("span", t("Loading preview…", "加载预览中…")));
        jobs.set(frame, { item, index: p.index, rotation: p.rotation, frame, version: version2 });
        observer.observe(frame);
      });
    }
    updateControls();
  }
  function pageCard(index, label) {
    const card = el("article", void 0, { class: "document-page" }), head = el("div", void 0, { class: "document-page-title" });
    head.append(el("span", `${index + 1}. ${label}`));
    card.append(head, el("div", void 0, { class: "document-thumb" }), el("div", void 0, { class: "document-page-tools" }));
    cards.append(card);
    return card;
  }
  async function previewDoc(item) {
    if (!previews.has(item.id)) {
      const owner = epoch, record = {};
      record.promise = item.file.arrayBuffer().then((data) => {
        if (owner !== epoch) throw Error("Cancelled");
        record.task = getDocument({ data: new Uint8Array(data), isEvalSupported: false, useWasm: false, useSystemFonts: true, disableFontFace: true, cMapUrl: "/assets/tools/pdf-assets/cmaps/", cMapPacked: true, standardFontDataUrl: "/assets/tools/pdf-assets/standard_fonts/", maxImageSize: 24e6, canvasMaxAreaInBytes: 16e6, verbosity: 0 });
        return record.task.promise;
      });
      previews.set(item.id, record);
    }
    return previews.get(item.id).promise;
  }
  async function pump() {
    if (pumping) return;
    pumping = true;
    try {
      while (queue.length) {
        const job = queue.shift();
        if (!job || job.version !== view) continue;
        try {
          const doc = await previewDoc(job.item);
          if (job.version !== view) continue;
          const page = await doc.getPage(job.index + 1), initial = page.getViewport({ scale: 1, rotation: (page.rotate + job.rotation) % 360 });
          const viewport = page.getViewport({ scale: Math.min(170 / initial.width, 220 / initial.height), rotation: (page.rotate + job.rotation) % 360 });
          const canvas = el("canvas", void 0, { "aria-label": t(`Page ${job.index + 1} preview`, `第 ${job.index + 1} 页预览`) });
          canvas.width = Math.ceil(viewport.width);
          canvas.height = Math.ceil(viewport.height);
          const task = page.render({ canvasContext: canvas.getContext("2d"), viewport, annotationMode: 0 });
          renderTasks.add(task);
          try {
            await task.promise;
          } finally {
            renderTasks.delete(task);
          }
          if (job.version === view) job.frame.replaceChildren(canvas);
          page.cleanup();
        } catch (error) {
          if (job.version === view) job.frame.replaceChildren(el("span", t("Preview unavailable; export is still available.", "预览不可用，仍可尝试导出。"), { class: "preview-failed", title: error.message }));
        }
      }
    } finally {
      pumping = false;
    }
  }
  async function exportDocument() {
    if (busy) return;
    const current = epoch;
    setBusy(true);
    invalidate();
    status(t("Generating locally…", "正在本地生成文件…"));
    if (tool === "pdf-merge") mergeProgress({ stage: "loading", percent: 0, currentFile: 0, totalFiles: files.length });
    try {
      let data = { type: "export", tool };
      const transfer = [];
      if (tool === "pdf-merge") data.order = files.map((f) => f.id);
      if (tool === "pdf-pages") Object.assign(data, { id: files[0].id, pages: pages.filter((p) => p.selected).map(({ index, rotation }) => ({ index, rotation })), mode: mode.value, groups: groups.value });
      if (tool === "images-to-pdf") {
        data.options = { paper: paper.value, orientation: orientation.value, margin: Number(margin.value) };
        data.images = [];
        for (const f of files) {
          const bytes = await f.file.arrayBuffer();
          if (current !== epoch) return;
          data.images.push({ bytes, type: f.file.type, rotation: f.rotation });
          transfer.push(bytes);
        }
      }
      const output = await request(data, transfer);
      if (current !== epoch) return;
      result = output;
      downloadUrl = URL.createObjectURL(new Blob([output.bytes], { type: output.type }));
      status(t(`Ready · ${(output.bytes.length / 1048576).toFixed(2)} MiB · click Download`, `已生成 · ${(output.bytes.length / 1048576).toFixed(2)} MiB · 点击下载文件`));
    } catch (e) {
      if (current === epoch) {
        progressBox.hidden = true;
        status(e.message, true);
      }
    } finally {
      if (current === epoch) {
        setBusy(false);
        render();
      }
    }
  }
  window.addEventListener("pagehide", () => reset("", false), { once: true });
  render();
  host.dataset.ready = "true";
}
export {
  setupDocuments
};
