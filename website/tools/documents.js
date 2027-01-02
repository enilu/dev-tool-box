import { t, localizeMessage } from "./i18n.js";
import { LIMITS, checkFiles, parsePages } from "./document-core.js";
import { getDocument, GlobalWorkerOptions } from "pdfjs-dist/legacy/build/pdf.mjs";

function setupDocuments(host) {
  const tool = host.dataset.tool;
  const version = "?v=" + host.dataset.assetVersion;
  GlobalWorkerOptions.workerSrc = "/assets/tools/pdf-preview-worker.js" + version;
  const el = (tag, text, attrs = {}) => {
    const n = document.createElement(tag);
    if (text !== void 0) n.textContent = text;
    for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, v);
    return n;
  };
  const svgIcon = (pathD) => {
    const ns = "http://www.w3.org/2000/svg";
    const s = document.createElementNS(ns, "svg");
    s.setAttribute("viewBox", "0 0 24 24");
    s.setAttribute("fill", "none");
    s.setAttribute("stroke", "currentColor");
    s.setAttribute("stroke-width", "1.7");
    s.setAttribute("stroke-linecap", "round");
    s.setAttribute("stroke-linejoin", "round");
    s.setAttribute("aria-hidden", "true");
    const p = document.createElementNS(ns, "path");
    p.setAttribute("d", pathD);
    s.append(p);
    return s;
  };
  const button = (parent, id, text, fn, attrs = {}) => {
    const b = el("button", text, { type: "button", class: "doc-button", ...(id ? { id } : {}), ...attrs });
    b.addEventListener("click", fn);
    parent.append(b);
    return b;
  };
  const formatSize = (bytes) => {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(bytes < 10 * 1024 ? 1 : 0)} KB`;
    return `${(bytes / 1048576).toFixed(2)} MB`;
  };

  let files = [], pages = [], history = [], lastCheckedPos = null;
  let busy = false, epoch = 0, view = 0, worker = null, serial = 0, downloadUrl = null, result = null;
  let lightboxState = null, lightboxRenderTask = null;
  const pending = new Map(), previews = new Map(), renderTasks = new Set(), imageUrls = new Set();
  let observer, queue = [], pumping = false;

  host.classList.add("document-workspace");
  host.dataset.state = "empty";

  // Top progress steps
  const steps = el("div", void 0, { class: "document-steps" });
  const stepNodes = [
    t("01  Choose files", "01  选择文件"),
    t("02  Arrange & preview", "02  整理与预览"),
    t("03  Export locally", "03  本地导出")
  ].map((s) => {
    const node = el("span", s);
    steps.append(node);
    return node;
  });
  host.append(steps);

  // Single hidden file input used in both empty hero and loaded actions
  const picker = el("input", void 0, {
    id: "doc-files",
    type: "file",
    class: "visually-hidden",
    "aria-label": t("Choose local files", "选择本地文件"),
    accept: tool === "images-to-pdf" ? "image/png,image/jpeg,image/webp" : ".pdf,application/pdf"
  });
  if (tool !== "pdf-pages") picker.multiple = true;
  host.append(picker);

  const limitText = tool === "pdf-pages"
    ? t("1 PDF · up to 32 MiB · up to 300 pages", "单个 PDF · 最大 32 MiB · 最多 300 页")
    : tool === "images-to-pdf"
      ? t("Up to 50 JPEG/PNG/WebP images · 32 MiB each · 64 MiB total", "最多 50 张 JPEG/PNG/WebP 图片 · 单张 32 MiB · 总计 64 MiB")
      : t("2–50 PDFs · 32 MiB each · 64 MiB total · up to 300 pages", "2–50 个 PDF · 单个 32 MiB · 总计 64 MiB · 共最多 300 页");

  // Stage 1: Centered Hero Dropzone (shown when no files loaded)
  const hero = el("section", void 0, { class: "document-hero", "aria-label": t("Choose local files", "选择本地文件") });
  const drop = el("label", void 0, { class: "document-drop-hero", for: "doc-files", tabindex: "0" });
  const heroIcon = el("span", void 0, { class: "document-hero-icon" });
  heroIcon.append(svgIcon(tool === "images-to-pdf"
    ? "M4 6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6Zm0 10 5-5 4 4 3-3 4 4M9 9.5a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3Z"
    : "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8l-6-6Zm0 0v6h6M9 13h6M9 17h4"));
  const heroTitle = tool === "images-to-pdf"
    ? t("Select or drop images", "选择或拖入图片")
    : tool === "pdf-pages"
      ? t("Select or drop a PDF", "选择或拖入 PDF 文件")
      : t("Select or drop PDF files", "选择或拖入多个 PDF 文件");
  const heroSub = tool === "images-to-pdf"
    ? t("Arrange photos, preview page layout, and export one local PDF.", "自由排序与旋转，实时预览纸张排版，一键导出本地 PDF。")
    : tool === "pdf-pages"
      ? t("Preview, select, reorder, rotate, delete or split PDF pages locally.", "缩略图直观选页、拖拽排序、双向旋转、删页或按分组拆分导出。")
      : t("Combine multiple PDFs in any order with instant page previews.", "拖拽调整文件顺序，即时查看首页缩略图，一键合并下载。");
  const heroCta = el("span", tool === "images-to-pdf" ? t("Choose images", "选择图片") : tool === "pdf-pages" ? t("Choose PDF", "选择 PDF 文件") : t("Choose PDFs", "选择 PDF 文件"), { class: "doc-button primary doc-hero-btn", "aria-hidden": "true" });
  drop.append(heroIcon, el("h2", heroTitle), el("p", heroSub, { class: "document-hero-sub" }), heroCta, el("p", limitText, { class: "document-limit" }));
  hero.append(drop);
  const heroStatus = el("p", "", { class: "document-hero-status", role: "status", "aria-live": "polite" });
  hero.append(heroStatus);
  host.append(hero);

  // Stage 2: Loaded Workbench (Canvas left + Sticky Settings Sidebar right)
  const layout = el("div", void 0, { class: "document-layout" });
  const work = el("section", void 0, { class: "document-preview" });
  const settings = el("aside", void 0, { class: "document-settings", "aria-label": t("Export settings", "导出设置") });
  layout.append(work, settings);
  host.append(layout);

  // Canvas Header + Toolbar
  const heading = el("div", void 0, { class: "document-preview-bar" });
  const summary = el("h2", t("Page preview", "页面预览"), { id: "doc-summary" });
  const pageActions = el("div", void 0, { class: "document-page-actions" });
  heading.append(summary, pageActions);
  work.append(heading);

  if (tool === "pdf-merge") {
    work.append(el("p", t("Drag cards to reorder. Click a preview to zoom. Files merge left to right, top to bottom.", "拖动卡片调整合并顺序，双击或点放大查看页面，按从左到右、从上到下合并。"), { id: "doc-sort-hint", class: "document-sort-hint" }));
  } else if (tool === "pdf-pages") {
    work.append(el("p", t("Click a page to select/deselect (Shift+click for range). Drag cards to reorder, double-click to zoom.", "点击页面切换选中（支持 Shift 连选），拖动卡片排序，双击或点放大镜看大图。"), { id: "doc-sort-hint", class: "document-sort-hint" }));
  } else if (tool === "images-to-pdf") {
    work.append(el("p", t("Cards preview your real paper size, orientation and margins. Drag to reorder, double-click to zoom.", "卡片实时模拟纸张比例、方向与边距。拖动调整顺序，双击或点放大镜查看大图。"), { id: "doc-sort-hint", class: "document-sort-hint" }));
  }

  const cards = el("div", void 0, { id: "doc-cards", class: "document-cards" });
  work.append(cards);

  if (tool !== "images-to-pdf") {
    work.append(el("p", t("Pages are copied without rasterizing text. Bookmarks, interactive forms and digital signatures are not guaranteed to survive edits. Encrypted PDFs are not supported.", "以 PDF 页面方式无损处理，文字不转图片。书签、表单和数字签名不保证保留，暂不支持加密 PDF。"), { class: "document-note" }));
  }

  // Mobile collapsible settings header + body + sticky actions
  const settingsToggle = el("button", t("Export settings", "导出设置"), { type: "button", class: "doc-settings-toggle", "aria-expanded": "false" });
  const settingsBody = el("div", void 0, { class: "document-settings-body" });
  settingsToggle.addEventListener("click", () => {
    const open = settings.classList.toggle("settings-open");
    settingsToggle.setAttribute("aria-expanded", String(open));
  });
  settings.append(settingsToggle, settingsBody);

  // Current file banner for pdf-pages (replaces redundant single-file list with up/down arrows)
  const fileBanner = el("div", void 0, { class: "document-file-banner", hidden: "" });
  const fileBannerInfo = el("div", void 0, { class: "document-file-banner-info" });
  const fileBannerName = el("strong", "", { class: "document-file-banner-name" });
  const fileBannerMeta = el("small", "");
  fileBannerInfo.append(fileBannerName, fileBannerMeta);
  fileBanner.append(fileBannerInfo);
  const replacePdfBtn = button(fileBanner, "doc-replace-pdf", t("Replace", "更换"), () => {
    if (!busy) picker.click();
  });
  settingsBody.append(fileBanner);

  const controls = el("div", void 0, { class: "document-options" });
  settingsBody.append(controls);

  function select(id, label, options) {
    const wrap = el("label", void 0, { class: "document-field" }), s = el("select", void 0, { id });
    wrap.append(el("span", label), s);
    for (const [v, text] of options) s.append(el("option", text, { value: v }));
    controls.append(wrap);
    s.addEventListener("change", () => {
      invalidate();
      if (tool === "images-to-pdf") render();
    });
    return s;
  }
  function field(id, label, placeholder = "") {
    const wrap = el("label", void 0, { class: "document-field" }), input = el("input", void 0, { id, type: "text", placeholder, autocomplete: "off" });
    wrap.append(el("span", label), input);
    controls.append(wrap);
    return input;
  }

  let range, mode, groups, groupsHint, paper, orientation, margin, undoBtn;
  if (tool === "pdf-pages") {
    range = field("doc-range", t("Original page numbers (in export order)", "原始页码（按填写顺序排列）"), "1-3,5");
    button(controls, "doc-apply-range", t("Select & arrange pages", "应用页码范围"), () => {
      try {
        if (busy || !files[0]) return;
        const indices = parsePages(range.value, files[0].count), byIndex = new Map(pages.map((p) => [p.index, p]));
        if (indices.some((i) => !byIndex.has(i))) throw Error(t("A requested page was deleted. Restore or undo first.", "包含已删除的页，请先撤销或恢复原始页。"));
        pushHistory();
        const selected = new Set(indices);
        pages = [...indices.map((i) => ({ ...byIndex.get(i), selected: true })), ...pages.filter((p) => !selected.has(p.index)).map((p) => ({ ...p, selected: false }))];
        invalidate();
        render();
        status(t("Selected {0} pages in requested order.", `已按顺序选中 ${indices.length} 页。`, [indices.length]));
      } catch (e) {
        status(e.message, true);
      }
    });
    mode = select("doc-mode", t("Export mode", "导出方式"), [
      ["single", t("Selected pages → one PDF", "所选页面 → 一个 PDF")],
      ["each", t("One PDF per selected page (ZIP)", "逐页拆分（ZIP）")],
      ["groups", t("Split by page groups (ZIP)", "按页码分组拆分（ZIP）")]
    ]);
    groups = field("doc-groups", t("Groups (original page numbers, separated by ;)", "分组（原始页码，用分号 ; 分隔）"), "1-3;4-6");
    groupsHint = el("p", "", { id: "doc-groups-hint", class: "document-field-hint" });
    groups.parentElement.append(groupsHint);
    groups.parentElement.hidden = true;
    const updateGroupsHint = () => {
      if (mode.value !== "groups" || !files[0]) {
        groupsHint.textContent = "";
        groupsHint.classList.remove("error");
        return;
      }
      const raw = groups.value.trim();
      if (!raw) {
        groupsHint.textContent = t("Example: 1-3;4-6 creates 2 PDFs inside a ZIP.", "示例：1-3;4-6 将拆分为 2 个 PDF 打包为 ZIP。");
        groupsHint.classList.remove("error");
        return;
      }
      try {
        const selectedSet = new Set(pages.filter((p) => p.selected).map((p) => p.index));
        const parts = raw.split(/[;；]/);
        let total = 0;
        for (const part of parts) {
          const idxs = parsePages(part, files[0].count);
          if (idxs.some((i) => !selectedSet.has(i))) throw Error(t("Includes an unselected or deleted page.", "包含未选中或已删除的页。"));
          total += idxs.length;
        }
        groupsHint.textContent = t("Will create {0} PDFs ({1} pages total).", `将拆分为 ${parts.length} 个 PDF（共 ${total} 页）。`, [parts.length, total]);
        groupsHint.classList.remove("error");
      } catch (e) {
        groupsHint.textContent = localizeMessage(e.message);
        groupsHint.classList.add("error");
      }
    };
    mode.addEventListener("change", () => {
      groups.parentElement.hidden = mode.value !== "groups";
      updateGroupsHint();
    });
    groups.addEventListener("input", () => {
      invalidate();
      updateGroupsHint();
    });
    controls._updateGroupsHint = updateGroupsHint;
  }

  if (tool === "images-to-pdf") {
    paper = select("doc-paper", t("Page size", "纸张尺寸"), [
      ["a4", "A4"],
      ["letter", "Letter"],
      ["fit", t("Fit image (96 dpi)", "适应图片（96 dpi）")]
    ]);
    orientation = select("doc-orientation", t("Orientation", "页面方向"), [
      ["auto", t("Auto (match each image)", "自动（按每张图片宽高）")],
      ["portrait", t("Portrait", "纵向")],
      ["landscape", t("Landscape", "横向")]
    ]);
    margin = select("doc-margin", t("Margin", "页面边距"), [
      ["24", t("Normal (24 pt)", "常规（24 pt）")],
      ["12", t("Small (12 pt)", "窄（12 pt）")],
      ["36", t("Large (36 pt)", "宽（36 pt）")],
      ["0", t("None", "无边距")]
    ]);
    controls.append(el("p", t("Photos are EXIF orientation-corrected and capped at 4096 px on the long edge (≤ 24 MP).", "自动校正照片方向，长边上限 4096 像素（≤ 2400 万像素）。"), { class: "document-limit" }));
    paper.addEventListener("change", () => {
      orientation.disabled = busy || paper.value === "fit";
    });
  }

  if (tool === "pdf-merge") {
    const mergeMeta = el("p", "", { id: "doc-merge-meta", class: "document-limit" });
    controls.append(mergeMeta);
    controls._mergeMeta = mergeMeta;
  }

  const filename = field("doc-name", t("Output filename", "输出文件名"));
  filename.value = tool === "pdf-merge" ? "merged" : tool === "pdf-pages" ? "pdf-pages" : "images";
  filename.maxLength = 100;

  // Sticky Footer Actions inside Settings Sidebar
  const actionsWrap = el("div", void 0, { class: "document-actions-wrap" });
  const actions = el("div", void 0, { class: "document-actions" });
  const exportButton = button(actions, "doc-export", tool === "pdf-merge" ? t("Merge & download", "合并并下载") : t("Export & download", "导出并下载"), exportDocument);
  exportButton.classList.add("primary", "doc-export-btn");
  const secondaryActions = el("div", void 0, { class: "document-actions-secondary" });
  const downloadButton = button(secondaryActions, "doc-download", t("Download again", "再次下载"), triggerDownload);
  downloadButton.disabled = true;
  const clearButton = button(secondaryActions, "doc-clear", t("Clear", "清空"), () => reset(t("Cleared. Files were not uploaded.", "已清空，文件未上传。")));
  actions.append(secondaryActions);
  const statusEl = el("p", t("Choose files to begin. All processing stays in this browser.", "请选择文件开始，所有处理均在当前浏览器内完成。"), { id: "doc-status", role: "status", "aria-live": "polite" });
  const progressBox = el("div", void 0, { id: "doc-progress-box", class: "document-progress", hidden: "" });
  const progressLabel = el("p", "", { id: "doc-progress-label", "aria-live": "polite" });
  const progressBar = el("progress", void 0, { id: "doc-progress", max: "100", value: "0", "aria-labelledby": "doc-progress-label" });
  progressBox.append(progressLabel, progressBar);
  actionsWrap.append(actions, progressBox, statusEl);
  settings.append(actionsWrap);

  // Lightbox Modal for High-Res Preview
  const lightbox = el("div", void 0, { id: "doc-lightbox", class: "doc-lightbox", role: "dialog", "aria-modal": "true", "aria-labelledby": "doc-lightbox-title", hidden: "" });
  const lbDialog = el("div", void 0, { class: "doc-lightbox-dialog" });
  const lbHead = el("div", void 0, { class: "doc-lightbox-head" });
  const lbTitle = el("h3", "", { id: "doc-lightbox-title" });
  const lbClose = button(lbHead, "doc-lightbox-close", "×", closeLightbox, { "aria-label": t("Close preview", "关闭预览") });
  lbHead.prepend(lbTitle);
  const lbBody = el("div", void 0, { class: "doc-lightbox-body" });
  const lbFoot = el("div", void 0, { class: "doc-lightbox-foot" });
  const lbNav = el("div", void 0, { class: "doc-lightbox-nav" });
  const lbPrev = button(lbNav, "doc-lb-prev", t("← Prev", "← 上一页"), () => stepLightbox(-1));
  const lbCounter = el("span", "", { class: "doc-lightbox-counter" });
  lbNav.append(lbCounter);
  const lbNext = button(lbNav, "doc-lb-next", t("Next →", "下一页 →"), () => stepLightbox(1));
  const lbOps = el("div", void 0, { class: "doc-lightbox-ops" });
  lbFoot.append(lbNav, lbOps);
  lbDialog.append(lbHead, lbBody, lbFoot);
  lightbox.append(lbDialog);
  host.append(lightbox);

  lightbox.addEventListener("click", (event) => {
    if (event.target === lightbox) closeLightbox();
  });

  function closeLightbox() {
    lightboxRenderTask?.cancel();
    lightboxRenderTask = null;
    lightboxState = null;
    lightbox.hidden = true;
    lbBody.replaceChildren();
    lbOps.replaceChildren();
  }

  async function renderLightbox() {
    if (!lightboxState) return;
    lightboxRenderTask?.cancel();
    lightboxRenderTask = null;
    lbBody.replaceChildren(el("p", t("Rendering high-resolution preview…", "正在渲染高清预览…"), { class: "doc-lightbox-loading" }));
    lbOps.replaceChildren();

    if (tool === "pdf-merge") {
      const item = files[lightboxState.fileIndex];
      if (!item) return closeLightbox();
      const pageNum = Math.max(0, Math.min(item.count - 1, lightboxState.pageIndex));
      lightboxState.pageIndex = pageNum;
      lbTitle.textContent = `${item.name} · ${t("Page {0} / {1}", `第 ${pageNum + 1} / ${item.count} 页`, [pageNum + 1, item.count])}`;
      lbCounter.textContent = `${pageNum + 1} / ${item.count}`;
      lbPrev.disabled = pageNum === 0;
      lbNext.disabled = pageNum >= item.count - 1;
      await renderPdfIntoLightbox(item, pageNum, 0);
    } else if (tool === "pdf-pages") {
      const pos = Math.max(0, Math.min(pages.length - 1, lightboxState.index));
      const p = pages[pos];
      if (!p) return closeLightbox();
      lightboxState.index = pos;
      lbTitle.textContent = `#${pos + 1} · ${t("Original page {0}", `原始第 ${p.index + 1} 页`, [p.index + 1])}` + (p.rotation ? ` (${p.rotation}°)` : "");
      lbCounter.textContent = `${pos + 1} / ${pages.length}`;
      lbPrev.disabled = pos === 0;
      lbNext.disabled = pos >= pages.length - 1;
      const selBtn = button(lbOps, "", p.selected ? t("Selected ✓", "已选中 ✓") : t("Not selected", "未选中"), () => {
        pushHistory();
        p.selected = !p.selected;
        invalidate();
        render();
        renderLightbox();
      });
      if (p.selected) selBtn.classList.add("primary");
      button(lbOps, "", "↺", () => {
        pushHistory();
        p.rotation = (p.rotation + 270) % 360;
        invalidate();
        render();
        renderLightbox();
      }, { "aria-label": t("Rotate left 90°", "逆时针旋转 90°"), title: t("Rotate left 90°", "逆时针旋转 90°") });
      button(lbOps, "", "↻", () => {
        pushHistory();
        p.rotation = (p.rotation + 90) % 360;
        invalidate();
        render();
        renderLightbox();
      }, { "aria-label": t("Rotate right 90°", "顺时针旋转 90°"), title: t("Rotate right 90°", "顺时针旋转 90°") });
      button(lbOps, "", t("Delete", "删除此页"), () => {
        pushHistory();
        pages = pages.filter((x) => x !== p);
        invalidate();
        render();
        if (!pages.length) closeLightbox();
        else {
          lightboxState.index = Math.min(pos, pages.length - 1);
          renderLightbox();
        }
      }, { class: "doc-button doc-btn-danger" });
      await renderPdfIntoLightbox(files[0], p.index, p.rotation);
    } else if (tool === "images-to-pdf") {
      const pos = Math.max(0, Math.min(files.length - 1, lightboxState.index));
      const item = files[pos];
      if (!item) return closeLightbox();
      lightboxState.index = pos;
      lbTitle.textContent = `${pos + 1}. ${item.name}` + (item.width ? ` (${item.width}×${item.height})` : "") + (item.rotation ? ` · ${item.rotation}°` : "");
      lbCounter.textContent = `${pos + 1} / ${files.length}`;
      lbPrev.disabled = pos === 0;
      lbNext.disabled = pos >= files.length - 1;
      button(lbOps, "", "↺", () => {
        item.rotation = (item.rotation + 270) % 360;
        invalidate();
        render();
        renderLightbox();
      }, { "aria-label": t("Rotate left 90°", "逆时针旋转 90°") });
      button(lbOps, "", "↻", () => {
        item.rotation = (item.rotation + 90) % 360;
        invalidate();
        render();
        renderLightbox();
      }, { "aria-label": t("Rotate right 90°", "顺时针旋转 90°") });
      button(lbOps, "", t("Delete", "删除"), () => {
        removeFile(item.id);
        if (!files.length) closeLightbox();
        else {
          lightboxState.index = Math.min(pos, files.length - 1);
          renderLightbox();
        }
      }, { class: "doc-button doc-btn-danger" });
      const sheet = createImagePaperSheet(item, true);
      lbBody.replaceChildren(sheet);
    }
  }

  async function renderPdfIntoLightbox(item, pageIndex, rotation) {
    const token = lightboxState;
    try {
      const doc = await previewDoc(item);
      if (lightboxState !== token) return;
      const page = await doc.getPage(pageIndex + 1);
      const initial = page.getViewport({ scale: 1, rotation: (page.rotate + rotation) % 360 });
      const maxW = Math.min(920, window.innerWidth - 72);
      const maxH = Math.min(720, window.innerHeight - 210);
      const scale = Math.min(2.2, maxW / initial.width, maxH / initial.height);
      const viewport = page.getViewport({ scale: Math.max(0.5, scale), rotation: (page.rotate + rotation) % 360 });
      const canvas = el("canvas", void 0, { class: "doc-lightbox-canvas", "aria-label": t("Page {0} full preview", `第 ${pageIndex + 1} 页大图预览`, [pageIndex + 1]) });
      canvas.width = Math.ceil(viewport.width);
      canvas.height = Math.ceil(viewport.height);
      const task = page.render({ canvasContext: canvas.getContext("2d"), viewport, annotationMode: 0 });
      lightboxRenderTask = task;
      try {
        await task.promise;
      } finally {
        if (lightboxRenderTask === task) lightboxRenderTask = null;
      }
      if (lightboxState === token) lbBody.replaceChildren(canvas);
      page.cleanup();
    } catch (error) {
      if (lightboxState === token) lbBody.replaceChildren(el("p", t("Preview unavailable for this page.", "此页预览不可用。"), { class: "doc-lightbox-loading" }));
    }
  }

  function openLightbox(state) {
    lightboxState = state;
    lightbox.hidden = false;
    renderLightbox();
    lbClose.focus();
  }

  function stepLightbox(delta) {
    if (!lightboxState) return;
    if (tool === "pdf-merge") lightboxState.pageIndex += delta;
    else lightboxState.index += delta;
    renderLightbox();
  }

  document.addEventListener("keydown", (event) => {
    if (!lightbox.hidden) {
      if (event.key === "Escape") { event.preventDefault(); closeLightbox(); }
      else if (event.key === "ArrowLeft") { event.preventDefault(); stepLightbox(-1); }
      else if (event.key === "ArrowRight") { event.preventDefault(); stepLightbox(1); }
      return;
    }
    if (tool === "pdf-pages" && (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "z" && !event.shiftKey) {
      if (document.activeElement?.matches("input,textarea,select")) return;
      if (history.length && !busy) {
        event.preventDefault();
        undo();
      }
    }
  });

  // Undo helpers for pdf-pages
  function pushHistory() {
    if (tool !== "pdf-pages") return;
    history.push(pages.map((p) => ({ ...p })));
    if (history.length > 30) history.shift();
  }
  function undo() {
    if (!history.length || busy) return;
    pages = history.pop();
    invalidate();
    render();
    status(t("Undid last change.", "已撤销上一步操作。"));
  }

  function triggerDownload() {
    if (!downloadUrl || !result) return;
    const name = filename.value.trim().replace(/\.(pdf|zip)$/i, "").replace(/[\\/:*?"<>|\x00-\x1f]/g, "_").slice(0, 100) || "document";
    const a = el("a", void 0, { href: downloadUrl, download: name + (result.type === "application/zip" ? ".zip" : ".pdf") });
    a.click();
  }

  function mergeProgress(progress) {
    progressBox.hidden = false;
    if (progress.percent === null) progressBar.removeAttribute("value");
    else progressBar.value = progress.percent;
    const message = progress.stage === "loading"
      ? t("Reading PDFs {0} / {1}", `读取 PDF：${progress.currentFile} / ${progress.totalFiles}`, [progress.currentFile, progress.totalFiles])
      : progress.stage === "saving"
        ? t("All {0} pages processed. Writing PDF…", `已处理全部 ${progress.totalPages} 页，正在写入 PDF…`, [progress.totalPages])
        : progress.stage === "done"
          ? t("Complete · 100%", "完成 · 100%")
          : t("File {0} / {1} · pages {2} / {3} · {4}%", `文件 ${progress.currentFile} / ${progress.totalFiles} · 页面 ${progress.completedPages} / ${progress.totalPages} · ${progress.percent}%`, [progress.currentFile, progress.totalFiles, progress.completedPages, progress.totalPages, progress.percent]);
    progressLabel.textContent = message;
    progressBar.setAttribute("aria-valuetext", message);
    status(message);
  }

  // Whole-workspace drag & drop for files
  let dragDepth = 0;
  host.addEventListener("dragenter", (event) => {
    if ([...event.dataTransfer.types].includes("Files")) {
      event.preventDefault();
      dragDepth++;
      host.classList.add("drag-over-workspace");
      drop.classList.add("drag-over");
    }
  });
  host.addEventListener("dragover", (event) => {
    if ([...event.dataTransfer.types].includes("Files")) event.preventDefault();
  });
  host.addEventListener("dragleave", (event) => {
    if ([...event.dataTransfer.types].includes("Files")) {
      dragDepth = Math.max(0, dragDepth - 1);
      if (dragDepth === 0) {
        host.classList.remove("drag-over-workspace");
        drop.classList.remove("drag-over");
      }
    }
  });
  host.addEventListener("drop", (event) => {
    if (event.dataTransfer.files.length) {
      event.preventDefault();
      dragDepth = 0;
      host.classList.remove("drag-over-workspace");
      drop.classList.remove("drag-over");
      addFiles([...event.dataTransfer.files]);
    }
  });

  // Card drag-and-drop reordering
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
      if (busy) { event.preventDefault(); return; }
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
  function wireCardDrag(card, itemList, getId, id, recordHistory = false) {
    card.draggable = !busy;
    card.dataset.sortKey = String(id);
    card.addEventListener("dragstart", (event) => {
      if (busy) { event.preventDefault(); return; }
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
          if (recordHistory) pushHistory();
          const [moved] = itemList.splice(from, 1);
          itemList.splice(to, 0, moved);
          invalidate();
          render();
        }
      }
    });
    card.addEventListener("dragend", clearDrag);
  }

  // Build top canvas toolbar buttons per tool
  if (tool === "pdf-merge") {
    button(pageActions, "doc-sort-asc", "A→Z", () => {
      if (busy || files.length < 2) return;
      files.sort((a, b) => a.name.localeCompare(b.name, undefined, { numeric: true, sensitivity: "base" }));
      invalidate();
      render();
    }, { title: t("Sort by name A–Z", "按文件名升序排列") });
    button(pageActions, "doc-sort-desc", "Z→A", () => {
      if (busy || files.length < 2) return;
      files.sort((a, b) => b.name.localeCompare(a.name, undefined, { numeric: true, sensitivity: "base" }));
      invalidate();
      render();
    }, { title: t("Sort by name Z–A", "按文件名降序排列") });
    button(pageActions, "doc-reverse", t("Reverse", "反序"), () => {
      if (busy || files.length < 2) return;
      files.reverse();
      invalidate();
      render();
    });
    button(pageActions, "doc-add-more", t("+ Add PDFs", "+ 添加 PDF"), () => {
      if (!busy) picker.click();
    });
  } else if (tool === "images-to-pdf") {
    button(pageActions, "doc-sort-asc", "A→Z", () => {
      if (busy || files.length < 2) return;
      files.sort((a, b) => a.name.localeCompare(b.name, undefined, { numeric: true, sensitivity: "base" }));
      invalidate();
      render();
    }, { title: t("Sort by filename A–Z", "按文件名升序排列") });
    button(pageActions, "doc-sort-desc", "Z→A", () => {
      if (busy || files.length < 2) return;
      files.sort((a, b) => b.name.localeCompare(a.name, undefined, { numeric: true, sensitivity: "base" }));
      invalidate();
      render();
    }, { title: t("Sort by filename Z–A", "按文件名降序排列") });
    button(pageActions, "doc-rotate-all", t("Rotate all ↻", "全部旋转 ↻"), () => {
      if (busy || !files.length) return;
      files.forEach((f) => { f.rotation = (f.rotation + 90) % 360; });
      invalidate();
      render();
    });
    button(pageActions, "doc-add-more", t("+ Add images", "+ 添加图片"), () => {
      if (!busy) picker.click();
    });
  } else if (tool === "pdf-pages") {
    const batch = [
      ["doc-select-all", t("All", "全选"), () => pages.forEach((p) => { p.selected = true; })],
      ["doc-select-none", t("None", "取消"), () => pages.forEach((p) => { p.selected = false; })],
      ["doc-invert", t("Invert", "反选"), () => pages.forEach((p) => { p.selected = !p.selected; })],
      ["doc-select-odd", t("Odd", "奇数页"), () => pages.forEach((p, idx) => { p.selected = idx % 2 === 0; })],
      ["doc-select-even", t("Even", "偶数页"), () => pages.forEach((p, idx) => { p.selected = idx % 2 === 1; })],
      ["doc-reverse-pages", t("Reverse", "倒序"), () => pages.reverse()],
      ["doc-rotate-left", "↺", () => pages.forEach((p) => { if (p.selected) p.rotation = (p.rotation + 270) % 360; }), { "aria-label": t("Rotate selected left 90°", "逆时针旋转所选页"), title: t("Rotate selected left 90°", "逆时针旋转所选页") }],
      ["doc-rotate-selected", "↻", () => pages.forEach((p) => { if (p.selected) p.rotation = (p.rotation + 90) % 360; }), { "aria-label": t("Rotate selected right 90°", "顺时针旋转所选页"), title: t("Rotate selected right 90°", "顺时针旋转所选页") }],
      ["doc-delete-selected", t("Delete selected", "删除所选"), () => { pages = pages.filter((p) => !p.selected); }]
    ];
    for (const [id, text, fn, attrs] of batch) {
      button(pageActions, id, text, () => {
        if (busy || !pages.length) return;
        pushHistory();
        fn();
        invalidate();
        render();
      }, attrs);
    }
    undoBtn = button(pageActions, "doc-undo", t("Undo", "撤销"), undo, { title: t("Undo (Ctrl+Z)", "撤销（Ctrl+Z）") });
    button(pageActions, "doc-restore", t("Restore", "恢复原页"), () => {
      if (busy || !files[0]) return;
      pushHistory();
      pages = Array.from({ length: files[0].count }, (_, index) => ({ index, rotation: 0, selected: true }));
      invalidate();
      render();
    });
  }

  function status(message, error = false) {
    message = localizeMessage(message);
    statusEl.textContent = message;
    statusEl.classList.toggle("error", error);
    heroStatus.textContent = files.length ? "" : message;
    heroStatus.classList.toggle("error", error);
  }

  function invalidate() {
    const hadOutput = Boolean(result || downloadUrl);
    if (downloadUrl) URL.revokeObjectURL(downloadUrl);
    downloadUrl = null;
    result = null;
    downloadButton.disabled = true;
    progressBox.hidden = true;
    if (hadOutput) status(t("Files or settings changed. Export again to update.", "文件或设置已修改，请重新导出。"));
  }

  function updateSteps() {
    const active = !files.length ? 0 : downloadUrl ? 2 : 1;
    stepNodes.forEach((node, i) => {
      node.classList.toggle("active", i === active);
      node.classList.toggle("done", i < active);
    });
  }

  function updateExportLabel() {
    if (tool === "pdf-merge") {
      exportButton.textContent = files.length >= 2
        ? t("Merge {0} PDFs & download", `合并 ${files.length} 个 PDF 并下载`, [files.length])
        : t("Merge & download", "合并并下载");
    } else if (tool === "pdf-pages") {
      const count = pages.filter((p) => p.selected).length;
      exportButton.textContent = count
        ? t("Export {0} pages & download", `导出 ${count} 页并下载`, [count])
        : t("Export & download", "导出并下载");
    } else {
      exportButton.textContent = files.length
        ? t("Export {0} images to PDF", `导出 ${files.length} 张图片为 PDF`, [files.length])
        : t("Export & download", "导出并下载");
    }
  }

  function updateControls() {
    host.dataset.state = files.length ? "loaded" : "empty";
    if (busy) for (const node of host.querySelectorAll(".document-cards button,.document-cards input")) node.disabled = true;
    exportButton.disabled = busy || (tool === "pdf-merge" ? files.length < 2 : tool === "pdf-pages" ? !pages.some((p) => p.selected) : !files.length);
    downloadButton.disabled = busy || !downloadUrl;
    picker.disabled = busy;
    for (const n of controls.querySelectorAll("input,select,button")) n.disabled = busy;
    if (orientation) orientation.disabled = busy || paper.value === "fit";
    for (const n of pageActions.querySelectorAll("button")) n.disabled = busy || !files.length;
    if (undoBtn) undoBtn.disabled = busy || !history.length;
    if (replacePdfBtn) replacePdfBtn.disabled = busy;
    fileBanner.hidden = !(tool === "pdf-pages" && files[0]);
    if (tool === "pdf-pages" && files[0]) {
      fileBannerName.textContent = files[0].name;
      fileBannerName.title = files[0].name;
      fileBannerMeta.textContent = `${files[0].count} ${t("pages", "页")} · ${formatSize(files[0].file.size)}`;
    }
    if (controls._mergeMeta) {
      const totalPages = files.reduce((n, f) => n + (f.count || 0), 0);
      const totalBytes = files.reduce((n, f) => n + f.file.size, 0);
      controls._mergeMeta.textContent = files.length
        ? t("{0} PDFs · {1} pages · {2} total", `共 ${files.length} 个 PDF · ${totalPages} 页 · 总大小 ${formatSize(totalBytes)}`, [files.length, totalPages, formatSize(totalBytes)])
        : limitText;
    }
    controls._updateGroupsHint?.();
    updateExportLabel();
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
    closeLightbox();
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
    for (const item of previews.values()) item.task?.destroy().catch(() => {});
    previews.clear();
    for (const url of imageUrls) URL.revokeObjectURL(url);
    imageUrls.clear();
    files = [];
    pages = [];
    history = [];
    lastCheckedPos = null;
    picker.value = "";
    if (range) range.value = "";
    if (groups) groups.value = "";
    settings.classList.remove("settings-open");
    settingsToggle.setAttribute("aria-expanded", "false");
    invalidate();
    setBusy(false);
    render();
    status(message, error);
  }

  function readImageDimensions(url) {
    return new Promise((resolve) => {
      const probe = new Image();
      probe.onload = () => resolve({ width: probe.naturalWidth, height: probe.naturalHeight });
      probe.onerror = () => resolve({ width: 0, height: 0 });
      probe.src = url;
    });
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
            for (const old of previews.values()) old.task?.destroy().catch(() => {});
            previews.clear();
            files = [];
            history = [];
            lastCheckedPos = null;
            pages = Array.from({ length: item.count }, (_, index) => ({ index, rotation: 0, selected: true }));
          }
        } else {
          item.url = URL.createObjectURL(file);
          imageUrls.add(item.url);
          const dims = await readImageDimensions(item.url);
          if (current !== epoch) return;
          item.width = dims.width;
          item.height = dims.height;
        }
        files.push(item);
        render();
      }
      status(tool === "pdf-merge" && files.length < 2
        ? t("Add at least one more PDF to merge.", "请再添加至少 1 个 PDF 即可合并。")
        : t("{0} files ready. Arrange them, then export.", `${files.length} 个文件已就绪，整理后点击导出。`, [files.length]));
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

  function move(items, index, delta, recordHistory = false) {
    if (busy) return;
    const next = index + delta;
    if (next < 0 || next >= items.length) return;
    if (recordHistory) pushHistory();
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
    previews.get(id)?.task?.destroy().catch(() => {});
    previews.delete(id);
    if (tool !== "images-to-pdf") request({ type: "remove", id }).catch(() => {});
    if (tool === "pdf-pages") {
      pages = [];
      history = [];
    }
    invalidate();
    render();
    if (!files.length) status(t("Choose files to begin. All processing stays in this browser.", "请选择文件开始，所有处理均在当前浏览器内完成。"));
  }

  // WYSIWYG paper preview sheet for images-to-pdf (matches pdf-lib layout math exactly)
  function createImagePaperSheet(item, large = false) {
    const pMode = paper.value;
    const oMode = orientation.value;
    const mPt = Number(margin.value);
    const rot = ((item.rotation % 360) + 360) % 360;
    const swapped = rot === 90 || rot === 270;
    const iw = item.width || 300, ih = item.height || 400;
    const rw = swapped ? ih : iw, rh = swapped ? iw : ih;

    let pw, ph;
    if (pMode === "fit") {
      pw = rw * 0.75 + mPt * 2;
      ph = rh * 0.75 + mPt * 2;
    } else {
      [pw, ph] = pMode === "a4" ? [595.28, 841.89] : [612, 792];
      const useLandscape = oMode === "landscape" || (oMode === "auto" && rw > rh);
      if (useLandscape) [pw, ph] = [ph, pw];
    }

    const innerW = Math.max(1, pw - mPt * 2), innerH = Math.max(1, ph - mPt * 2);
    const scale = Math.min(innerW / rw, innerH / rh);
    const imgWPct = (iw * scale / innerW) * 100;
    const imgHPct = (ih * scale / innerH) * 100;

    const frameW = large ? Math.min(680, window.innerWidth - 110) : 148;
    const frameH = large ? Math.min(540, window.innerHeight - 250) : 186;
    const sheetScale = Math.min(frameW / pw, frameH / ph);
    const sheetW = Math.max(44, Math.round(pw * sheetScale));
    const sheetH = Math.max(44, Math.round(ph * sheetScale));
    const padPx = Math.round(mPt * sheetScale);

    const sheet = el("div", void 0, { class: "paper-sheet" });
    sheet.style.width = sheetW + "px";
    sheet.style.height = sheetH + "px";
    sheet.style.padding = padPx + "px";

    const inner = el("div", void 0, { class: "paper-inner" });
    const img = el("img", void 0, { src: item.url, alt: item.name, class: "paper-img", loading: large ? "eager" : "lazy", decoding: "async" });
    img.style.width = imgWPct.toFixed(2) + "%";
    img.style.height = imgHPct.toFixed(2) + "%";
    img.style.transform = `translate(-50%, -50%) rotate(${rot}deg)`;
    inner.append(img);
    sheet.append(inner);
    return sheet;
  }

  function appendAddMoreCard() {
    if (files.length >= LIMITS.files) return;
    const addCard = el("button", void 0, { type: "button", class: "doc-add-card" });
    addCard.append(
      el("span", "+", { class: "doc-add-plus", "aria-hidden": "true" }),
      el("span", tool === "images-to-pdf" ? t("Add more images", "添加更多图片") : t("Add more PDFs", "添加更多 PDF"))
    );
    addCard.disabled = busy;
    addCard.addEventListener("click", () => { if (!busy) picker.click(); });
    cards.append(addCard);
  }

  const zoomButton = (parent, onClick) => {
    const b = button(parent, "", "", onClick, { class: "doc-icon-btn", "aria-label": t("Zoom preview", "放大预览"), title: t("Zoom preview", "放大预览") });
    b.append(svgIcon("M11 19a8 8 0 1 0 0-16 8 8 0 0 0 0 16Zm10 2-4.35-4.35"));
    b.disabled = busy;
    return b;
  };
  function render() {
    const version2 = ++view;
    observer?.disconnect();
    queue = [];
    for (const task of renderTasks) task.cancel();
    renderTasks.clear();
    cards.replaceChildren();

    if (!files.length) {
      summary.textContent = t("Page preview", "页面预览");
      updateControls();
      return;
    }

    if (tool === "pdf-merge") {
      const totalPages = files.reduce((n, f) => n + f.count, 0);
      const totalBytes = files.reduce((n, f) => n + f.file.size, 0);
      summary.textContent = t("{0} PDFs · {1} pages · {2}", `${files.length} 个 PDF · 共 ${totalPages} 页 · ${formatSize(totalBytes)}`, [files.length, totalPages, formatSize(totalBytes)]);
      const jobs = new WeakMap();
      observer = new IntersectionObserver((entries) => {
        for (const entry of entries) if (entry.isIntersecting) {
          observer.unobserve(entry.target);
          queue.push(jobs.get(entry.target));
        }
        pump();
      }, { rootMargin: "250px" });
      files.forEach((item, index) => {
        const card = el("article", void 0, { class: "document-page merge-file-card", "data-merge-file": item.id, draggable: String(!busy), "aria-label": `${index + 1}. ${item.name}` });
        const head = el("div", void 0, { class: "doc-card-head" });
        head.append(el("span", String(index + 1).padStart(2, "0"), { class: "doc-card-badge" }));
        const headTools = el("div", void 0, { class: "doc-card-head-tools" });
        const grip = el("span", "⠿", { class: "merge-drag-grip", role: "button", tabindex: "0", "aria-label": t("Drag to reorder PDF", "拖动调整 PDF 顺序"), "aria-describedby": "doc-sort-hint" });
        headTools.append(grip);
        zoomButton(headTools, () => openLightbox({ fileIndex: index, pageIndex: 0 }));
        const remove = button(headTools, "", "×", () => removeFile(item.id), { class: "doc-icon-btn doc-icon-danger", "aria-label": t("Remove PDF", "移除 PDF"), title: t("Remove PDF", "移除 PDF") });
        remove.disabled = busy;
        head.append(headTools);

        const frame = el("div", void 0, { class: "document-thumb" + (item.count > 1 ? " stacked" : "") });
        frame.append(el("span", t("Loading preview…", "加载预览中…")));
        frame.addEventListener("dblclick", () => openLightbox({ fileIndex: index, pageIndex: 0 }));

        const name = el("h3", item.name, { class: "merge-file-name", title: item.name });
        const info = el("p", `${item.count} ${t("pages", "页")} · ${formatSize(item.file.size)}`, { class: "merge-file-info" });
        const ops = el("div", void 0, { class: "document-page-tools" });
        for (const [delta, label] of [[-1, t("Move PDF earlier", "PDF 前移")], [1, t("Move PDF later", "PDF 后移")]]) {
          const b = button(ops, "", delta < 0 ? "←" : "→", () => move(files, index, delta), { "aria-label": label, title: label });
          b.disabled = busy || index + delta < 0 || index + delta >= files.length;
        }
        card.append(head, frame, name, info, ops);
        cards.append(card);
        wireDrag(card, grip, item.id);
        jobs.set(frame, { item, index: 0, rotation: 0, frame, version: version2 });
        observer.observe(frame);
      });
      appendAddMoreCard();
    } else if (tool === "images-to-pdf") {
      const totalBytes = files.reduce((n, f) => n + f.file.size, 0);
      summary.textContent = t("{0} images → {1} pages · {2}", `${files.length} 张图片 → ${files.length} 页 PDF · ${formatSize(totalBytes)}`, [files.length, files.length, formatSize(totalBytes)]);
      files.forEach((item, index) => {
        const card = el("article", void 0, { class: "document-page sortable-card image-page-card", "aria-label": `${index + 1}. ${item.name}` });
        wireCardDrag(card, files, (x) => x.id, item.id, false);
        const head = el("div", void 0, { class: "doc-card-head" });
        head.append(el("span", String(index + 1).padStart(2, "0"), { class: "doc-card-badge" }));
        const headTools = el("div", void 0, { class: "doc-card-head-tools" });
        zoomButton(headTools, () => openLightbox({ index }));
        const remove = button(headTools, "", "×", () => removeFile(item.id), { class: "doc-icon-btn doc-icon-danger", "aria-label": t("Remove image", "删除图片"), title: t("Remove image", "删除图片") });
        remove.disabled = busy;
        head.append(headTools);

        const frame = el("div", void 0, { class: "document-thumb paper-thumb" });
        frame.append(createImagePaperSheet(item, false));
        frame.addEventListener("dblclick", () => openLightbox({ index }));

        const name = el("h3", item.name, { class: "merge-file-name", title: item.name });
        const dimsText = item.width ? `${item.width}×${item.height} · ` : "";
        const info = el("p", `${dimsText}${formatSize(item.file.size)}` + (item.rotation ? ` · ${item.rotation}°` : ""), { class: "merge-file-info" });
        const ops = el("div", void 0, { class: "document-page-tools" });
        const leftBtn = button(ops, "", "←", () => move(files, index, -1), { "aria-label": t("Move image earlier", "图片前移"), title: t("Move image earlier", "图片前移") });
        leftBtn.disabled = busy || index === 0;
        const rightBtn = button(ops, "", "→", () => move(files, index, 1), { "aria-label": t("Move image later", "图片后移"), title: t("Move image later", "图片后移") });
        rightBtn.disabled = busy || index === files.length - 1;
        button(ops, "", "↺", () => {
          if (busy) return;
          item.rotation = (item.rotation + 270) % 360;
          invalidate();
          render();
        }, { "aria-label": t("Rotate left 90°", "逆时针旋转 90°"), title: t("Rotate left 90°", "逆时针旋转 90°") }).disabled = busy;
        button(ops, "", "↻", () => {
          if (busy) return;
          item.rotation = (item.rotation + 90) % 360;
          invalidate();
          render();
        }, { "aria-label": t("Rotate", "旋转"), title: t("Rotate right 90°", "顺时针旋转 90°") }).disabled = busy;

        card.append(head, frame, name, info, ops);
        cards.append(card);
      });
      appendAddMoreCard();
    } else if (tool === "pdf-pages") {
      const item = files[0];
      const selectedCount = pages.filter((p) => p.selected).length;
      summary.textContent = t("{0} / {1} pages selected", `已选 ${selectedCount} / ${pages.length} 页`, [selectedCount, pages.length]);
      const jobs = new WeakMap();
      observer = new IntersectionObserver((entries) => {
        for (const entry of entries) if (entry.isIntersecting) {
          observer.unobserve(entry.target);
          queue.push(jobs.get(entry.target));
        }
        pump();
      }, { rootMargin: "250px" });

      pages.forEach((p, index) => {
        const card = el("article", void 0, { class: "document-page sortable-card pdf-page-card" + (p.selected ? " selected" : " unselected"), "data-page": String(p.index + 1) });
        wireCardDrag(card, pages, (x) => x.index, p.index, true);

        const toggleSelection = (shiftKey) => {
          if (busy) return;
          pushHistory();
          if (shiftKey && lastCheckedPos !== null && lastCheckedPos < pages.length) {
            const targetVal = !p.selected;
            const [lo, hi] = lastCheckedPos < index ? [lastCheckedPos, index] : [index, lastCheckedPos];
            for (let i = lo; i <= hi; i++) pages[i].selected = targetVal;
          } else {
            p.selected = !p.selected;
          }
          lastCheckedPos = index;
          invalidate();
          render();
        };

        const head = el("div", void 0, { class: "doc-card-head" });
        const headLeft = el("div", void 0, { class: "doc-card-head-left" });
        const cb = el("input", void 0, { type: "checkbox", "aria-label": t("Select page {0}", `选择第 ${p.index + 1} 页`, [p.index + 1]) });
        cb.checked = p.selected;
        cb.disabled = busy;
        cb.addEventListener("click", (e) => {
          e.stopPropagation();
          e.preventDefault();
          toggleSelection(e.shiftKey);
        });
        headLeft.append(
          cb,
          el("span", `#${index + 1}`, { class: "doc-card-badge" }),
          el("span", `P.${p.index + 1}`, { class: "doc-orig-tag", title: t("Original page {0}", `原始第 ${p.index + 1} 页`, [p.index + 1]) })
        );
        const headTools = el("div", void 0, { class: "doc-card-head-tools" });
        zoomButton(headTools, (e) => {
          e.stopPropagation();
          openLightbox({ index });
        });
        const del = button(headTools, "", "×", (e) => {
          e.stopPropagation();
          if (busy) return;
          pushHistory();
          pages = pages.filter((x) => x !== p);
          invalidate();
          render();
        }, { class: "doc-icon-btn doc-icon-danger", "aria-label": t("Delete page", "删除页面"), title: t("Delete page", "删除页面") });
        del.disabled = busy;
        head.append(headLeft, headTools);

        const frame = el("div", void 0, { class: "document-thumb" });
        frame.append(el("span", t("Loading preview…", "加载预览中…")));
        frame.addEventListener("click", (e) => toggleSelection(e.shiftKey));
        frame.addEventListener("dblclick", (e) => {
          e.stopPropagation();
          openLightbox({ index });
        });

        const ops = el("div", void 0, { class: "document-page-tools" });
        for (const [label, title, fn, disabled] of [
          ["←", t("Move page earlier", "页面前移"), () => move(pages, index, -1, true), index === 0],
          ["→", t("Move page later", "页面后移"), () => move(pages, index, 1, true), index === pages.length - 1],
          ["↺", t("Rotate page left 90°", "逆时针旋转 90°"), () => {
            pushHistory();
            p.rotation = (p.rotation + 270) % 360;
            invalidate();
            render();
          }, false],
          ["↻", t("Rotate page 90°", "页面旋转 90°"), () => {
            pushHistory();
            p.rotation = (p.rotation + 90) % 360;
            invalidate();
            render();
          }, false]
        ]) {
          const b = button(ops, "", label, (e) => {
            e.stopPropagation();
            if (!busy) fn();
          }, { "aria-label": title, title });
          b.disabled = busy || disabled;
        }

        card.append(head, frame, ops);
        cards.append(card);
        jobs.set(frame, { item, index: p.index, rotation: p.rotation, frame, version: version2 });
        observer.observe(frame);
      });
    }
    updateControls();
  }

  async function previewDoc(item) {
    if (!previews.has(item.id)) {
      const owner = epoch, record = {};
      record.promise = item.file.arrayBuffer().then((data) => {
        if (owner !== epoch) throw Error("Cancelled");
        record.task = getDocument({
          data: new Uint8Array(data),
          isEvalSupported: false,
          useWasm: false,
          useSystemFonts: true,
          disableFontFace: true,
          cMapUrl: "/assets/tools/pdf-assets/cmaps/",
          cMapPacked: true,
          standardFontDataUrl: "/assets/tools/pdf-assets/standard_fonts/",
          maxImageSize: 24e6,
          canvasMaxAreaInBytes: 16e6,
          verbosity: 0
        });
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
          const page = await doc.getPage(job.index + 1);
          const initial = page.getViewport({ scale: 1, rotation: (page.rotate + job.rotation) % 360 });
          const viewport = page.getViewport({ scale: Math.min(180 / initial.width, 210 / initial.height), rotation: (page.rotate + job.rotation) % 360 });
          const canvas = el("canvas", void 0, { "aria-label": t("Page {0} preview", `第 ${job.index + 1} 页预览`, [job.index + 1]) });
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
      if (tool === "pdf-pages") Object.assign(data, {
        id: files[0].id,
        pages: pages.filter((p) => p.selected).map(({ index, rotation }) => ({ index, rotation })),
        mode: mode.value,
        groups: groups.value
      });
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
      triggerDownload();
      status(t("Exported · {0} · Download started", `已生成 · ${formatSize(output.bytes.length)} · 已开始下载`, [formatSize(output.bytes.length)]));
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
