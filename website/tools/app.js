const host = document.querySelector("#tool-app");
const picker = document.querySelector(".tool-picker");
if (picker) {
  let pinned = false, closeTimer;
  const close = () => { clearTimeout(closeTimer);pinned = false;picker.open = false; };
  picker.addEventListener("pointerenter", event => {
    if (event.pointerType !== "mouse" || !matchMedia("(hover: hover)").matches) return;
    clearTimeout(closeTimer);picker.open = true;
  });
  picker.addEventListener("pointerleave", event => {
    if (event.pointerType === "mouse" && !pinned) closeTimer = setTimeout(close, 180);
  });
  picker.querySelector("summary").addEventListener("click", event => {
    event.preventDefault();clearTimeout(closeTimer);pinned = !pinned;picker.open = pinned;
  });
  document.addEventListener("click", event => { if (!picker.contains(event.target)) close(); });
  picker.addEventListener("keydown", event => {
    if (event.key === "Escape") { close();picker.querySelector("summary").focus(); }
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
} else if (host.dataset.tool === "todos") {
  const { setupTodo } = await import("./todo.js");
  setupTodo(host);
} else {
  await import("./text-app.js");
}
