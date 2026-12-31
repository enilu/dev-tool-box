const host = document.querySelector("#tool-app");
const picker = document.querySelector(".tool-picker");
if (picker) {
  let pinned = false, closeTimer, openTimer;
  const close = () => { clearTimeout(openTimer);clearTimeout(closeTimer);pinned = false;picker.open = false; };
  picker.addEventListener("pointerenter", event => {
    if (event.pointerType !== "mouse" || !matchMedia("(hover: hover)").matches) return;
    clearTimeout(closeTimer);clearTimeout(openTimer);
    if (!picker.open) openTimer = setTimeout(() => { picker.open = true; }, 120);
  });
  picker.addEventListener("pointerleave", event => {
    clearTimeout(openTimer);
    if (event.pointerType === "mouse" && !pinned) closeTimer = setTimeout(close, 180);
  });
  picker.querySelector("summary").addEventListener("click", event => {
    event.preventDefault();clearTimeout(openTimer);clearTimeout(closeTimer);pinned = !pinned;picker.open = pinned;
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

// Keep tool-wide controls beside the tool switcher; panel-specific controls
// stay with their editor, and document settings stay with their files.
const heading = document.querySelector(".tool-heading");
if (heading && !["notepad", "diff", "pdf-merge", "pdf-pages", "images-to-pdf"].includes(host.dataset.tool)) {
  const controls = [...host.children].filter(node => node.matches(".md-toolbar,.todo-toolbar,.tool-toolbar,.tool-buttons") && node.childElementCount);
  if (controls.length) {
    const actions = document.createElement("div");
    actions.className = "heading-actions";
    actions.dataset.tool = host.dataset.tool;
    actions.setAttribute("role", "group");
    actions.setAttribute("aria-label", document.documentElement.lang === "zh-CN" ? "工具操作" : "Tool actions");
    actions.append(...controls);
    heading.append(actions);
  }
}
