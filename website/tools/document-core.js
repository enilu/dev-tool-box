import { PDFDocument, degrees } from "pdf-lib";
import { zipSync } from "fflate";
const LIMITS = { files: 50, fileBytes: 32 * 1024 * 1024, totalBytes: 64 * 1024 * 1024, pages: 300, outputBytes: 128 * 1024 * 1024 };
function checkFiles(files) {
  if (files.length > LIMITS.files) throw Error("At most 50 files / 最多 50 个文件");
  let total = 0;
  for (const f of files) {
    if (!f.size || f.size > LIMITS.fileBytes) throw Error("Each file must be 1 byte–32 MiB / 单文件须大于 0 且不超过 32 MiB");
    total += f.size;
  }
  if (total > LIMITS.totalBytes) throw Error("Total size exceeds 64 MiB / 文件总大小超过 64 MiB");
}
async function loadPdf(bytes) {
  if (!bytes?.byteLength || bytes.byteLength > LIMITS.fileBytes) throw Error("Invalid PDF size / PDF 大小无效或超过 32 MiB");
  try {
    const doc = await PDFDocument.load(bytes, { updateMetadata: false, throwOnInvalidObject: true });
    if (doc.isEncrypted) throw Error("Encrypted PDF");
    if (!doc.getPageCount() || doc.getPageCount() > LIMITS.pages) throw Error("PDF must contain 1–300 pages / PDF 须包含 1–300 页");
    return doc;
  } catch (e) {
    if (/encrypt|password/i.test(e.message)) throw Error("Encrypted PDFs are not supported / 暂不支持加密 PDF");
    throw Error("Cannot read PDF / 无法读取 PDF：" + e.message);
  }
}
async function inspectPdf(bytes) {
  const doc = await loadPdf(bytes);
  return { count: doc.getPageCount(), pages: doc.getPages().map((p) => ({ width: p.getWidth(), height: p.getHeight(), rotation: p.getRotation().angle })) };
}
function parsePages(text, count) {
  if (!Number.isInteger(count) || count < 1 || count > LIMITS.pages) throw Error("Invalid page count / 页数无效");
  text = text.trim();
  if (!text) throw Error("Enter page numbers, e.g. 1-3,5 / 请输入页码，例如 1-3,5");
  const result = [], seen = /* @__PURE__ */ new Set();
  for (const token of text.split(/[,，]/)) {
    const m = token.trim().match(/^(\d+)(?:\s*-\s*(\d+))?$/);
    if (!m) throw Error("Invalid page range / 页码格式无效：" + token);
    const start = Number(m[1]), end = Number(m[2] || m[1]);
    if (start < 1 || start > count || end < start || end > count) throw Error("Page range out of bounds / 页码超出范围或区间反向：" + token);
    for (let page = start; page <= end; page++) if (!seen.has(page)) {
      seen.add(page);
      result.push(page - 1);
    }
  }
  return result;
}
function validatePages(pages, count) {
  if (!pages.length || pages.length > LIMITS.pages) throw Error("Select 1–300 pages / 请选择 1–300 页");
  const seen = /* @__PURE__ */ new Set();
  for (const p of pages) {
    if (!Number.isInteger(p.index) || p.index < 0 || p.index >= count || seen.has(p.index)) throw Error("Invalid or duplicate page / 页码无效或重复");
    if (!Number.isInteger(p.rotation) || p.rotation % 90) throw Error("Rotation must be a multiple of 90° / 旋转角度须为 90° 的倍数");
    seen.add(p.index);
  }
}
function outputCheck(bytes) {
  if (bytes.length > LIMITS.outputBytes) throw Error("Output exceeds 128 MiB / 输出超过 128 MiB");
  return bytes;
}
async function mergePdfs(sources, { onProgress = () => {
} } = {}) {
  if (sources.length < 2 || sources.length > LIMITS.files) throw Error("Select 2–50 PDFs / 请选择 2–50 个 PDF");
  checkFiles(sources.map((b) => ({ size: b.byteLength })));
  const out = await PDFDocument.create();
  let count = 0;
  const documents = [];
  onProgress({ stage: "loading", percent: 0, currentFile: 0, totalFiles: sources.length });
  for (const [index, bytes] of sources.entries()) {
    const doc = await loadPdf(bytes);
    count += doc.getPageCount();
    if (count > LIMITS.pages) throw Error("Total page count exceeds 300 / 总页数超过 300");
    documents.push(doc);
    onProgress({ stage: "loading", percent: Math.round((index + 1) / sources.length * 15), currentFile: index + 1, totalFiles: sources.length });
  }
  let completedPages = 0;
  for (const [index, doc] of documents.entries()) {
    onProgress({ stage: "copying", percent: 15 + Math.floor(completedPages / count * 70), completedPages, totalPages: count, currentFile: index + 1, totalFiles: sources.length });
    for (const page of await out.copyPages(doc, doc.getPageIndices())) {
      out.addPage(page);
      completedPages++;
      onProgress({ stage: "copying", percent: 15 + Math.floor(completedPages / count * 70), completedPages, totalPages: count, currentFile: index + 1, totalFiles: sources.length });
    }
  }
  onProgress({ stage: "saving", percent: null, completedPages, totalPages: count, totalFiles: sources.length });
  const result = outputCheck(await out.save());
  onProgress({ stage: "done", percent: 100, completedPages, totalPages: count, totalFiles: sources.length });
  return result;
}
async function exportPages(bytes, pages, mode = "single", groupsText = "") {
  const source = await loadPdf(bytes);
  validatePages(pages, source.getPageCount());
  async function create(selected) {
    const out = await PDFDocument.create();
    const copied = await out.copyPages(source, selected.map((p) => p.index));
    copied.forEach((page, i) => {
      page.setRotation(degrees(((page.getRotation().angle + selected[i].rotation) % 360 + 360) % 360));
      out.addPage(page);
    });
    return outputCheck(await out.save());
  }
  if (mode === "single") return { bytes: await create(pages), name: "pdf-pages.pdf", type: "application/pdf", count: pages.length };
  let groups;
  if (mode === "each") groups = pages.map((p) => [p]);
  else if (mode === "groups") {
    const requested = groupsText.split(/[;；]/);
    if (requested.length > LIMITS.pages) throw Error("Too many groups / 分组过多");
    const byIndex = new Map(pages.map((p) => [p.index, p]));
    groups = requested.map((group) => parsePages(group, source.getPageCount()).map((index) => {
      if (!byIndex.has(index)) throw Error("Group includes an unselected/deleted page / 分组包含未选中或已删除的页");
      return byIndex.get(index);
    }));
  } else throw Error("Invalid export mode / 导出模式无效");
  const files = {};
  let total = 0, totalPages = 0;
  for (const [index, group] of groups.entries()) {
    totalPages += group.length;
    if (totalPages > LIMITS.pages) throw Error("Split output exceeds 300 pages / 拆分总页数超过 300");
    const result = await create(group);
    total += result.length;
    if (total > LIMITS.outputBytes) throw Error("Split output exceeds 128 MiB / 拆分输出超过 128 MiB");
    files[`part-${String(index + 1).padStart(3, "0")}.pdf`] = [result, { level: 0 }];
  }
  return { bytes: outputCheck(zipSync(files, { level: 0 })), name: "pdf-split.zip", type: "application/zip", count: groups.length };
}
async function imagesToPdf(images, { paper = "a4", orientation = "auto", margin = 24 } = {}) {
  if (!images.length || images.length > LIMITS.files) throw Error("Select 1–50 images / 请选择 1–50 张图片");
  checkFiles(images.map((image) => ({ size: image.bytes.byteLength })));
  if (!["a4", "letter", "fit"].includes(paper) || !["auto", "portrait", "landscape"].includes(orientation) || ![0, 12, 24, 36].includes(Number(margin))) throw Error("Invalid page settings / 页面设置无效");
  const out = await PDFDocument.create();
  for (const item of images) {
    const image = item.type === "image/jpeg" ? await out.embedJpg(item.bytes) : await out.embedPng(item.bytes);
    const rotation = ((360 - (item.rotation || 0)) % 360 + 360) % 360;
    if (![0, 90, 180, 270].includes(rotation)) throw Error("Invalid image rotation");
    const rotated = rotation === 90 || rotation === 270, iw = rotated ? image.height : image.width, ih = rotated ? image.width : image.height;
    const pageSize = paper === "fit" ? [iw * 0.75 + margin * 2, ih * 0.75 + margin * 2] : paper === "a4" ? [595.28, 841.89] : [612, 792];
    const useLandscape = orientation === "landscape" || (orientation === "auto" && iw > ih);
    if (paper !== "fit" && useLandscape) pageSize.reverse();
    const page = out.addPage(pageSize), scale = Math.min((pageSize[0] - margin * 2) / iw, (pageSize[1] - margin * 2) / ih), width = image.width * scale, height = image.height * scale;
    const x = (pageSize[0] - iw * scale) / 2, y = (pageSize[1] - ih * scale) / 2;
    page.drawImage(image, { x: x + (rotation === 90 ? height : rotation === 180 ? width : 0), y: y + (rotation === 180 ? height : rotation === 270 ? width : 0), width, height, rotate: degrees(rotation) });
  }
  return { bytes: outputCheck(await out.save()), name: "images.pdf", type: "application/pdf", count: images.length };
}
export {
  LIMITS,
  checkFiles,
  exportPages,
  imagesToPdf,
  inspectPdf,
  loadPdf,
  mergePdfs,
  parsePages
};
