const host = document.querySelector("#tool-app");
if (["pdf-merge", "pdf-pages", "images-to-pdf"].includes(host.dataset.tool)) {
  const { setupDocuments } = await import("./documents.js");
  setupDocuments(host);
} else if (host.dataset.tool === "markdown") {
  const { setupMarkdown } = await import("./markdown.js");
  setupMarkdown(host);
} else if (host.dataset.tool === "notepad") {
  const { setupNotepad } = await import("./notepad.js");
  setupNotepad(host);
} else {
  await import("./text-app.js");
}
