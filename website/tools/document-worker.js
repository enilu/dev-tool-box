import { LIMITS, inspectPdf, mergePdfs, exportPages, imagesToPdf } from "./document-core.js";
const sources = /* @__PURE__ */ new Map();
async function normalizeImage(file) {
  const bitmap = await createImageBitmap(new Blob([file.bytes], { type: file.type }));
  try {
    if (bitmap.width * bitmap.height > 24e6) throw Error("Image exceeds 24 megapixels / 图片超过 2400 万像素");
    const scale = Math.min(1, 4096 / Math.max(bitmap.width, bitmap.height)), canvas = new OffscreenCanvas(Math.max(1, Math.round(bitmap.width * scale)), Math.max(1, Math.round(bitmap.height * scale)));
    canvas.getContext("2d").drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    const type = file.type === "image/jpeg" ? "image/jpeg" : "image/png";
    return { bytes: new Uint8Array(await (await canvas.convertToBlob({ type, quality: 0.94 })).arrayBuffer()), type, rotation: file.rotation };
  } finally {
    bitmap.close();
  }
}
self.onmessage = async ({ data }) => {
  const { requestId, type } = data;
  try {
    let result;
    if (type === "add") {
      const bytes = new Uint8Array(data.bytes), info = await inspectPdf(bytes);
      let total = bytes.length;
      for (const b of sources.values()) total += b.length;
      if (total > LIMITS.totalBytes) throw Error("Total size exceeds 64 MiB / 文件总大小超过 64 MiB");
      sources.set(data.id, bytes);
      result = info;
    } else if (type === "remove") {
      sources.delete(data.id);
      result = {};
    } else if (type === "export") {
      if (data.tool === "pdf-merge") result = { bytes: await mergePdfs(data.order.map((id) => {
        const b = sources.get(id);
        if (!b) throw Error("Please select the files again / 请重新选择文件");
        return b;
      }), { onProgress: (progress) => self.postMessage({ requestId, progress }) }), name: "merged.pdf", type: "application/pdf" };
      else if (data.tool === "pdf-pages") {
        const source = sources.get(data.id);
        if (!source) throw Error("Please select the PDF again / 请重新选择 PDF");
        result = await exportPages(source, data.pages, data.mode, data.groups);
      } else if (data.tool === "images-to-pdf") {
        const images = [];
        let total = 0;
        for (const [i, file] of data.images.entries()) {
          const image = await normalizeImage(file);
          total += image.bytes.length;
          if (total > LIMITS.totalBytes) throw Error("Normalized images exceed 64 MiB. Select fewer images / 处理后图片超过 64 MiB，请减少图片数量");
          images.push(image);
          self.postMessage({ requestId, progress: `${i + 1} / ${data.images.length}` });
        }
        result = await imagesToPdf(images, data.options);
      } else throw Error("Unknown document tool");
    } else throw Error("Unknown operation");
    self.postMessage({ requestId, result }, result.bytes ? [result.bytes.buffer] : []);
  } catch (e) {
    self.postMessage({ requestId, error: e.message || String(e) });
  }
};
