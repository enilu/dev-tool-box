const host = document.querySelector("#tool-app");
const picker = document.querySelector(".tool-picker");
if (picker) {
  document.addEventListener("click", event => { if (!picker.contains(event.target)) picker.open = false; });
  picker.addEventListener("keydown", event => {
    if (event.key === "Escape") { picker.open = false;picker.querySelector("summary").focus(); }
  });
}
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
