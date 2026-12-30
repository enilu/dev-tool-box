const host = document.querySelector("#tool-app");
if (["pdf-merge", "pdf-pages", "images-to-pdf"].includes(host.dataset.tool)) {
  const { setupDocuments } = await import("./documents.js");
  setupDocuments(host);
} else {
  await import("./text-app.js");
}
