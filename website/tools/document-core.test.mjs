import { test } from "node:test";
import assert from "node:assert/strict";
import { PDFDocument, PDFName } from "pdf-lib";
import { unzipSync } from "fflate";
import { checkFiles, parsePages, inspectPdf, mergePdfs, exportPages, imagesToPdf } from "./document-core.js";
async function fixture(widths) {
  const pdf = await PDFDocument.create();
  widths.forEach((width, index) => pdf.addPage([width, 400]).drawText("Original page " + (index + 1), { x: 20, y: 300 }));
  return pdf.save();
}
const png = new Uint8Array(Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=", "base64"));
const widePng = new Uint8Array(Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAQAAABeK7cBAAAADElEQVR42mNkYGBgAAAABAABJzQnCgAAAABJRU5ErkJggg==", "base64"));
test("merge preserves source order and original PDF page dimensions", async () => {
  const first = await fixture([201, 202]), second = await fixture([301]);
  const info = await inspectPdf(first);
  assert.equal(info.count, 2);
  const out = await PDFDocument.load(await mergePdfs([second, first]));
  assert.deepEqual(out.getPages().map((p) => p.getWidth()), [301, 201, 202]);
  assert.ok(out.getPages().every((p) => p.node.Contents()));
  const progress = [];
  await mergePdfs([first, second], { onProgress: (event) => progress.push(event) });
  assert.equal(progress[0].percent, 0);
  assert.ok(progress.some((event) => event.stage === "copying" && event.completedPages === 2 && event.totalPages === 3));
  assert.ok(progress.some((event) => event.stage === "saving" && event.percent === null));
  assert.equal(progress.at(-1).percent, 100);
  assert.equal(progress.at(-1).completedPages, 3);
  const percentages = progress.filter((event) => event.percent !== null).map((event) => event.percent);
  assert.deepEqual(percentages, [...percentages].sort((a, b) => a - b));
  await assert.rejects(() => mergePdfs([first]), /2–50/);
});
test("page ranges preserve requested order and reject ambiguous or out-of-range input", () => {
  assert.deepEqual(parsePages("3,1-2,2", 5), [2, 0, 1]);
  assert.deepEqual(parsePages("1，3-4", 4), [0, 2, 3]);
  for (const s of ["", "0", "2-1", "1-5", "1.5", "abc", "1,,2"]) assert.throws(() => parsePages(s, 4));
  assert.throws(() => checkFiles([{ size: 33 * 1024 * 1024 }]));
  assert.throws(() => checkFiles(Array.from({ length: 3 }, () => ({ size: 24 * 1024 * 1024 }))));
});
test("extract, reorder, rotate, per-page ZIP and grouped ZIP have correct content and counts", async () => {
  const source = await fixture([201, 202, 203, 204]);
  const selection = [{ index: 2, rotation: 90 }, { index: 0, rotation: 0 }, { index: 3, rotation: 270 }];
  const result = await exportPages(source, selection);
  const pdf = await PDFDocument.load(result.bytes);
  assert.deepEqual(pdf.getPages().map((p) => p.getWidth()), [203, 201, 204]);
  assert.deepEqual(pdf.getPages().map((p) => p.getRotation().angle), [90, 0, 270]);
  const each = unzipSync((await exportPages(source, selection, "each")).bytes);
  assert.equal(Object.keys(each).length, 3);
  for (const [index, bytes] of Object.values(each).entries()) {
    const doc = await PDFDocument.load(bytes);
    assert.equal(doc.getPageCount(), 1);
    assert.equal(doc.getPage(0).getWidth(), [203, 201, 204][index]);
  }
  const groups = unzipSync((await exportPages(source, selection, "groups", "1,3;4")).bytes);
  assert.equal((await PDFDocument.load(groups["part-001.pdf"])).getPageCount(), 2);
  assert.equal((await PDFDocument.load(groups["part-002.pdf"])).getPage(0).getRotation().angle, 270);
  await assert.rejects(() => exportPages(source, selection, "groups", "2;4"), /unselected/);
  await assert.rejects(() => exportPages(source, [{ index: 0, rotation: 45 }]), /90/);
  await assert.rejects(() => exportPages(source, []), /1–300/);
});
test("images produce A4, landscape, letter and image-sized PDF pages", async () => {
  const images = [{ bytes: png, type: "image/png", rotation: 90 }, { bytes: png, type: "image/png", rotation: 0 }];
  const out = await PDFDocument.load((await imagesToPdf(images, { paper: "a4", orientation: "landscape", margin: 24 })).bytes);
  assert.equal(out.getPageCount(), 2);
  assert.ok(Math.abs(out.getPage(0).getWidth() - 841.89) < 0.01);
  const fit = await PDFDocument.load((await imagesToPdf(images.slice(0, 1), { paper: "fit", margin: 12 })).bytes);
  assert.equal(fit.getPage(0).getWidth(), 24.75);
  const letter = await PDFDocument.load((await imagesToPdf(images.slice(0, 1), { paper: "letter", margin: 0 })).bytes);
  assert.equal(letter.getPage(0).getWidth(), 612);
  const auto = await PDFDocument.load((await imagesToPdf([{ bytes: widePng, type: "image/png", rotation: 0 }, { bytes: widePng, type: "image/png", rotation: 90 }], { paper: "a4", orientation: "auto", margin: 24 })).bytes);
  assert.ok(Math.abs(auto.getPage(0).getWidth() - 841.89) < 0.01);
  assert.ok(Math.abs(auto.getPage(1).getWidth() - 595.28) < 0.01);
  await assert.rejects(() => imagesToPdf([], {}));
  await assert.rejects(() => imagesToPdf(images, { margin: 500 }));
});
test("invalid and encrypted-marked PDFs are rejected before page processing", async () => {
  await assert.rejects(() => inspectPdf(new Uint8Array([1, 2, 3])), /Cannot read PDF/);
  const pdf = await PDFDocument.create();
  pdf.addPage();
  pdf.context.trailerInfo.Encrypt = pdf.context.obj({ Filter: PDFName.of("Standard") });
  const bytes = await pdf.save();
  await assert.rejects(() => inspectPdf(bytes), /Encrypted/);
});
