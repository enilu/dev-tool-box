import { localDraft } from "./local-draft.js";
function setupTodo(host) {
  const zh = document.documentElement.lang === "zh-CN", t = (en, cn) => zh ? cn : en;
  const el = (tag, text, attrs = {}) => {
    const n = document.createElement(tag);
    if (text !== void 0) n.textContent = text;
    for (const [key, value] of Object.entries(attrs)) n.setAttribute(key, value);
    return n;
  };
  host.classList.add("todo-workspace");
  const menu = el("details", void 0, { class: "todo-menu" });
  menu.append(el("summary", "···", { "aria-label": t("More options", "更多操作"), title: t("More options", "更多操作") }));
  const add = el("form", void 0, { class: "todo-add" });
  const input = el("input", void 0, { id: "todo-input", type: "text", maxlength: "500", placeholder: t("Add a task · press Enter", "添加任务，按 Enter 确认"), "aria-label": t("New task", "新增待办"), autocomplete: "off" });
  const addButton = el("button", "↵", { type: "submit", class: "todo-primary", "aria-label": t("Add task", "添加待办"), title: t("Add task (Enter)", "添加待办（Enter）") });
  add.append(el("span", "+", { class: "todo-add-icon", "aria-hidden": "true" }), input, addButton);
  const bar = el("div", void 0, { class: "todo-toolbar" }), filters = el("div", void 0, { class: "todo-filters", role: "group", "aria-label": t("Filter tasks", "筛选待办") });
  const counts = el("span", "", { id: "todo-counts" });
  bar.append(filters, counts, menu);
  const list = el("ul", void 0, { id: "todo-list", "aria-label": t("Tasks", "待办清单") });
  const empty = el("p", "", { class: "todo-empty", id: "todo-empty" });
  const actions = el("div", void 0, { class: "todo-actions" });
  menu.append(actions);
  const state = el("p", "", { id: "todo-state", class: "local-save-state", role: "status", "aria-live": "polite" });
  const file = el("input", void 0, { id: "todo-file", type: "file", accept: ".json,application/json", hidden: "" });
  const content = el("div", void 0, { class: "todo-content" });
  content.append(list, empty);
  host.append(bar, content, add, state, file);
  document.addEventListener("click", (event) => {
    if (!menu.contains(event.target)) menu.open = false;
  });
  menu.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      menu.open = false;
      menu.querySelector("summary").focus();
    }
  });
  actions.addEventListener("click", (event) => {
    if (event.target.closest("button")) menu.open = false;
  });
  let model = { version: 1, tasks: [], draft: "", edit: null }, composerText = "", filter = "all", storage, importJob = 0;
  function status(message, error = false) {
    state.textContent = message;
    state.classList.toggle("error", error);
  }
  function button(parent, text, fn, attrs = {}) {
    const b = el("button", text, { type: "button", class: "panel-action", ...attrs });
    b.addEventListener("click", fn);
    parent.append(b);
    return b;
  }
  function validate(value) {
    if (!value || value.version !== 1 || !Array.isArray(value.tasks) || value.tasks.length > 1e3 || typeof value.draft !== "string" || value.draft.length > 500) throw Error("Invalid task backup");
    const ids = /* @__PURE__ */ new Set();
    for (const task of value.tasks) {
      if (!task || typeof task.id !== "string" || task.id.length > 100 || ids.has(task.id) || typeof task.text !== "string" || !task.text.trim() || task.text.length > 500 || typeof task.done !== "boolean") throw Error("Invalid task");
      ids.add(task.id);
      if (task.createdAt !== void 0 && (typeof task.createdAt !== "string" || !Number.isFinite(Date.parse(task.createdAt)))) throw Error("Invalid task timestamp");
    }
    if (value.edit !== null && (!value.edit || !ids.has(value.edit.id) || typeof value.edit.text !== "string" || value.edit.text.length > 500)) throw Error("Invalid edit draft");
  }
  function changed(redraw = false) {
    storage.changed();
    if (redraw) render();
  }
  function commit() {
    changed(true);
    storage.save();
  }
  for (const [value, label] of [["all", t("All", "全部")], ["active", t("Active", "未完成")], ["done", t("Completed", "已完成")]]) {
    button(filters, label, () => {
      filter = value;
      render();
    }, { "data-filter": value, "aria-pressed": String(value === "all") });
  }
  function render() {
    input.value = composerText;
    const active = model.tasks.filter((task) => !task.done).length;
    counts.textContent = t(`${active} remaining · ${model.tasks.length - active} completed`, `${active} 项未完成 · ${model.tasks.length - active} 项已完成`);
    for (const b of filters.children) b.setAttribute("aria-pressed", String(b.dataset.filter === filter));
    list.replaceChildren();
    const visible = model.tasks.filter((task) => filter === "all" || (filter === "done" ? task.done : !task.done));
    empty.hidden = visible.length > 0;
    empty.textContent = model.tasks.length === 0 ? t("Start with one small task.", "还没有待办，从一件小事开始。") : t("No tasks in this view.", "当前筛选下没有待办事项。");
    clearCompleted.disabled = model.tasks.every((task) => !task.done);
    for (const task of visible) {
      const row = el("li", void 0, { class: "todo-row" + (task.done ? " completed" : ""), "data-id": task.id });
      const check = el("input", void 0, { type: "checkbox", "aria-label": t("Mark completed: ", "标记完成：") + task.text });
      check.checked = task.done;
      check.addEventListener("change", () => {
        task.done = check.checked;
        commit();
      });
      row.append(check);
      if (model.edit?.id === task.id) {
        const editor = el("input", void 0, { class: "todo-edit-input", type: "text", maxlength: "500", "aria-label": t("Edit task", "编辑待办") });
        editor.value = model.edit.text;
        editor.addEventListener("input", () => {
          model.edit.text = editor.value;
        });
        const save = () => {
          const value = editor.value.trim();
          if (!value) {
            status(t("Task cannot be empty.", "待办内容不能为空。"), true);
            return;
          }
          task.text = value;
          model.edit = null;
          commit();
        };
        editor.addEventListener("keydown", (event) => {
          if (event.key === "Enter") {
            event.preventDefault();
            save();
          }
          if (event.key === "Escape") {
            model.edit = null;
            render();
          }
        });
        row.append(editor);
        button(row, t("Save", "保存"), save);
        button(row, t("Cancel", "取消"), () => {
          model.edit = null;
          render();
        });
      } else {
        const textEl = el("span", task.text, { class: "todo-text", title: t("Double-click to edit", "双击编辑") });
        const startEdit = () => {
          model.edit = { id: task.id, text: task.text };
          render();
          list.querySelector(".todo-edit-input")?.focus();
        };
        textEl.addEventListener("dblclick", startEdit);
        row.append(textEl);
        button(row, t("Edit", "编辑"), startEdit, { "data-action": "edit" });
      }
      button(row, t("Delete", "删除"), () => {
        model.tasks = model.tasks.filter((item) => item.id !== task.id);
        if (model.edit?.id === task.id) model.edit = null;
        commit();
      }, { "data-action": "delete", "aria-label": t("Delete task: ", "删除待办：") + task.text });
      const created = task.createdAt ? new Date(task.createdAt) : null;
      row.append(el("time", created ? created.toLocaleString(zh ? "zh-CN" : "en-US", { month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit" }) : "—", { class: "todo-created", ...created ? { datetime: task.createdAt } : {}, title: created ? created.toLocaleString(zh ? "zh-CN" : "en-US") : t("Creation time was not recorded for this older task", "此旧待办未记录创建时间") }));
      list.append(row);
    }
  }
  input.addEventListener("input", () => {
    composerText = input.value;
  });
  let composing = false;
  input.addEventListener("compositionstart", () => {
    composing = true;
  });
  input.addEventListener("compositionend", () => {
    composing = false;
  });
  add.addEventListener("submit", (event) => {
    event.preventDefault();
    if (composing) return;
    const text = input.value.trim();
    if (!text) return;
    if (model.tasks.length >= 1e3) {
      status(t("Limit: 1,000 tasks. Export or clear completed tasks.", "最多保存 1000 项待办，请导出备份或清理已完成事项。"), true);
      return;
    }
    model.tasks.unshift({ id: crypto.randomUUID(), text, done: false, createdAt: (/* @__PURE__ */ new Date()).toISOString() });
    composerText = "";
    model.draft = "";
    filter = "all";
    commit();
    content.scrollTop = 0;
    input.focus();
  });
  button(actions, t("Export backup", "导出备份"), () => {
    const url = URL.createObjectURL(new Blob([JSON.stringify({ version: 1, tasks: model.tasks, draft: "", edit: null }, null, 2)], { type: "application/json;charset=utf-8" }));
    el("a", void 0, { href: url, download: "dev-toolbox-todos.json" }).click();
    setTimeout(() => URL.revokeObjectURL(url), 1e3);
  }, { id: "todo-export" });
  button(actions, t("Import backup", "导入备份"), () => file.click(), { id: "todo-import" });
  const clearCompleted = button(actions, t("Clear completed", "清理已完成"), () => {
    if (!confirm(t("Delete all completed tasks?", "删除所有已完成的待办事项？"))) return;
    model.tasks = model.tasks.filter((task) => !task.done);
    if (model.edit && !model.tasks.some((task) => task.id === model.edit.id)) model.edit = null;
    commit();
  }, { id: "todo-clear-completed" });
  file.addEventListener("change", async () => {
    const selected = file.files[0];
    if (!selected) return;
    const current = ++importJob;
    try {
      if (selected.size > 1024 * 1024) throw Error("Backup exceeds 1 MiB");
      const value = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(await selected.arrayBuffer()));
      validate(value);
      if (current !== importJob) return;
      if (!confirm(t("Replace this list and its drafts with the imported backup?", "用备份替换当前清单及输入草稿？"))) return;
      model = value;
      model.draft = "";
      model.edit = null;
      composerText = "";
      commit();
    } catch {
      status(t("Invalid backup. Import a Dev Toolbox JSON backup up to 1 MiB; the current list was kept.", "备份无效，请导入不超过 1 MiB 的 Dev Toolbox JSON 备份，当前清单已保留。"), true);
    } finally {
      file.value = "";
    }
  });
  storage = localDraft({ key: "dev-toolbox.todos.v1", host, validate, initialValue: model, getValue: () => ({ version: 1, tasks: model.tasks, draft: "", edit: null }), applyValue(value) {
    model = value;
    model.draft = "";
    model.edit = null;
    render();
  }, status });
  host.dataset.ready = "true";
  if (matchMedia("(pointer: fine)").matches) input.focus({ preventScroll: true });
}
export {
  setupTodo
};
