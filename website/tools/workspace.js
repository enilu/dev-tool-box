import { t, localizeMessage } from "./i18n.js";
import { parse, stringify, isLosslessNumber } from "lossless-json";
async function setupWorkspace(ctx) {
  const { host, toolbar, grid, inputPanel, outputPanel, input, output, preview, buttons, status, execute } = ctx;
  const tool = host.dataset.tool, $ = (id) => document.getElementById(id);
  const el = (tag, text, attrs = {}) => {
    const n = document.createElement(tag);
    if (text !== void 0) n.textContent = text;
    for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, v);
    return n;
  };
  const action = (parent, text, fn, attrs = {}) => {
    const b = el("button", text, { type: "button", class: "panel-action", ...attrs });
    b.addEventListener("click", fn);
    parent.append(b);
    return b;
  };
  let colorPicker;
  host.classList.add("workbench");
  inputPanel.classList.add("input-panel");
  outputPanel.classList.add("output-panel");
  inputPanel.id = "panel-input";
  outputPanel.id = "panel-output";
  const inputBar = el("div", void 0, { class: "panel-bar" }), outputBar = el("div", void 0, { class: "panel-bar" });
  inputPanel.prepend(inputBar);
  outputPanel.prepend(outputBar);
  inputBar.append(inputPanel.querySelector(".panel-label"), $("sample"), $("clear"));
  outputBar.append(outputPanel.querySelector(".panel-label"), $("copy"), $("download"));
  for (const b of [inputBar, outputBar]) for (const n of b.querySelectorAll("button")) n.className = "panel-action";
  $("clear")?.classList.add("panel-action-danger");
  if ($("now")) {
    $("now").className = "panel-action";
  }
  if ($("file") && $("file-trigger")) {
    buttons.prepend(el("span", void 0, { class: "toolbar-sep", "aria-hidden": "true" }));
  }
  let secondPanel;
  if (tool === "diff") {
    const second = $("second"), label = inputPanel.querySelector('label[for="second"]');
    secondPanel = el("section", void 0, { class: "tool-panel input-panel second-panel", id: "panel-second" });
    const secondBar = el("div", void 0, { class: "panel-bar" });
    secondBar.append(label);
    action(secondBar, t("Clear", "清空"), () => {
      second.value = "";
      editors.get("second")?.clearMarks();
    }).classList.add("panel-action-danger");
    secondPanel.append(secondBar, second);
    grid.insertBefore(secondPanel, outputPanel);
    grid.classList.add("diff-grid");
    const compare = el("div", void 0, { class: "diff-compare" });
    const swap = el("button", t("⇄ Swap", "⇄ 交换"), { id: "swap", type: "button", class: "panel-action", title: t("Swap original and modified text", "交换左右文本") });
    swap.addEventListener("click", () => {
      const a = input.value;
      input.value = second.value;
      second.value = a;
      execute();
    });
    compare.append($("run"), swap);
    grid.insertBefore(compare, secondPanel);
    inputBar.querySelector(".panel-label").textContent = t("Original", "原始文本");
  }
  const mobile = el("div", void 0, { class: "workspace-tabs", role: "tablist", "aria-label": t("Workspace panels", "工作区域") });
  host.insertBefore(mobile, grid);
  const tabs = {};
  function setTab(name) {
    host.dataset.mobileView = name;
    for (const [key, b] of Object.entries(tabs)) {
      b.setAttribute("aria-selected", String(key === name));
      b.tabIndex = key === name ? 0 : -1;
    }
  }
  if (tool !== "uuid") tabs.input = action(mobile, t("Input", "输入"), () => setTab("input"), { role: "tab", "aria-controls": "panel-input" });
  tabs.output = action(mobile, t("Result", "结果"), () => setTab("output"), { role: "tab", "aria-controls": "panel-output" });
  setTab(tool === "uuid" ? "output" : "input");
  mobile.addEventListener("keydown", (event) => {
    if (["ArrowLeft", "ArrowRight", "Home", "End"].includes(event.key)) {
      event.preventDefault();
      const key = event.key === "Home" ? "input" : event.key === "End" ? "output" : host.dataset.mobileView === "input" ? "output" : "input";
      if (tabs[key]) {
        setTab(key);
        tabs[key].focus();
      }
    }
  });
  const allMenus = [];
  function enhanceSelectMenu(selectEl, {
    prefix = "",
    placeholder = "",
    hideValues = [],
    activeWhen = null,
    wide = false,
    groups = null
  } = {}) {
    if (!selectEl) return null;
    const oldWrap = selectEl.closest(".tool-field");
    let wrap = oldWrap;
    if (oldWrap && oldWrap.tagName === "LABEL") {
      wrap = el("div", void 0, { class: "tool-field tool-field-menu" });
      if (oldWrap.hidden) wrap.hidden = true;
      oldWrap.replaceWith(wrap);
      wrap.append(selectEl);
    } else if (oldWrap) {
      oldWrap.querySelector(":scope > span")?.remove();
      oldWrap.classList.add("tool-field-menu");
    }
    const details = el("details", void 0, { class: "tool-menu" + (wide ? " tool-menu-wide" : ""), id: selectEl.id + "-menu" });
    const summary = el("summary", "", { class: "panel-action" });
    const panel = el("div", void 0, { class: "tool-menu-panel", role: "menu" });
    details.append(summary, panel);

    const itemButtons = new Map();
    const visibleOptions = [...selectEl.options].filter((o) => !o.hidden && !hideValues.includes(o.value));
    const addBtn = (parent, opt) => {
      const b = el("button", opt.textContent, { type: "button", class: "tool-menu-item", role: "menuitemradio", "data-value": opt.value, "aria-checked": "false" });
      b.addEventListener("click", () => {
        selectEl.value = opt.value;
        details.open = false;
        selectEl.dispatchEvent(new Event("change", { bubbles: true }));
        sync();
      });
      parent.append(b);
      itemButtons.set(opt.value, b);
    };
    if (groups) {
      const byVal = new Map(visibleOptions.map((o) => [o.value, o]));
      for (const [groupLabel, values] of groups) {
        const sec = el("div", void 0, { class: "tool-menu-group" });
        sec.append(el("span", groupLabel, { class: "tool-menu-group-label" }));
        for (const val of values) {
          const opt = byVal.get(val);
          if (opt) addBtn(sec, opt);
        }
        panel.append(sec);
      }
    } else {
      for (const opt of visibleOptions) addBtn(panel, opt);
    }

    const sync = () => {
      const selected = selectEl.options[selectEl.selectedIndex];
      const isDisabled = Boolean(selectEl.disabled);
      details.classList.toggle("is-disabled", isDisabled);
      summary.setAttribute("aria-disabled", String(isDisabled));
      if (isDisabled) details.open = false;
      const val = selectEl.value;
      const isActive = activeWhen ? activeWhen(val) : false;
      summary.setAttribute("aria-pressed", String(isActive));
      const labelText = placeholder && (!val || hideValues.includes(val))
        ? placeholder
        : prefix
          ? prefix + (selected?.textContent || "")
          : (selected?.textContent || placeholder);
      summary.textContent = labelText + " ▾";
      for (const [v, b] of itemButtons) b.setAttribute("aria-checked", String(v === val));
    };

    summary.addEventListener("click", (event) => {
      if (selectEl.disabled) { event.preventDefault(); return; }
      for (const other of allMenus) if (other !== details) other.open = false;
    });
    details.addEventListener("keydown", (event) => {
      if (event.key === "Escape") {
        details.open = false;
        summary.focus();
      }
    });
    selectEl.addEventListener("change", sync);
    selectEl.classList.add("visually-hidden");
    selectEl.tabIndex = -1;
    selectEl.after(details);
    sync();
    allMenus.push(details);
    return { details, summary, sync };
  }
  document.addEventListener("click", (event) => {
    for (const m of allMenus) if (!m.contains(event.target)) m.open = false;
  });

  let jsonAction = "format";
  if (tool === "json") {
    const select = $("action");
    select.closest("label").querySelector("span").remove();
    select.setAttribute("aria-label", t("Convert format", "格式转换"));
    for (const option of [...select.options]) {
      if (option.value.startsWith("code-") || ["tree", "compact", "sort", "escape", "unescape"].includes(option.value)) option.remove();
    }
    select.options[0].textContent = t("JSON → JSON", "JSON → JSON");
    const placeholder = el("option", t("Format conversion…", "格式转换…"), { value: "", hidden: "" });
    select.prepend(placeholder);
    select.value = "format";
    const code = el("select", void 0, { id: "code-language", "aria-label": t("Generate entity code", "生成实体类") });
    code.append(el("option", t("Entity code…", "实体类代码…"), { value: "" }));
    for (const [value, label] of [["typescript", "TypeScript"], ["java", "Java"], ["go", "Go"], ["rust", "Rust"], ["python", "Python"], ["kotlin", "Kotlin"]]) code.append(el("option", label, { value }));
    const wrap = el("label", void 0, { class: "tool-field" });
    wrap.append(code);
    toolbar.append(wrap);
    const quick = el("div", void 0, { class: "quick-actions" });
    const formatMenu = enhanceSelectMenu(select, {
      placeholder: t("Convert", "格式转换"),
      hideValues: ["", "format"],
      activeWhen: (v) => Boolean(v && v !== "format")
    });
    const codeMenu = enhanceSelectMenu(code, {
      placeholder: t("Entity", "实体类"),
      hideValues: [""],
      activeWhen: (v) => Boolean(v)
    });
    const syncJsonControls = () => {
      for (const btn of quick.querySelectorAll("button[data-action]")) {
        btn.setAttribute("aria-pressed", String(btn.dataset.action === jsonAction));
      }
      formatMenu?.sync();
      codeMenu?.sync();
    };
    const setAction = (value) => {
      jsonAction = value;
      if (value.startsWith("code-")) {
        select.value = "";
      } else {
        code.value = "";
        select.value = ["compact", "sort", "escape", "unescape"].includes(value) ? "format" : value;
      }
      syncJsonControls();
    };
    code.addEventListener("change", () => {
      if (code.value) {
        setAction("code-" + code.value);
        execute();
      } else if (jsonAction.startsWith("code-")) {
        setAction("format");
        execute();
      }
    });
    select.addEventListener("change", () => {
      if (select.value) {
        setAction(select.value);
        execute();
      }
    });
    for (const [value, en, cn] of [["format", "Format", "格式化"], ["compact", "Compact", "压缩"], ["sort", "Sort keys", "键排序"], ["escape", "Escape", "转义"], ["unescape", "Unescape", "去转义"]]) action(quick, t(en, cn), () => {
      setAction(value);
      execute();
    }, { "data-action": value, "aria-pressed": String(value === "format") });
    buttons.prepend(quick, el("span", void 0, { class: "toolbar-sep", "aria-hidden": "true" }), toolbar);
  } else if (tool === "encoding") {
    enhanceSelectMenu($("action"), {
      wide: true,
      groups: [
        [t("Encoding", "编解码"), ["base64-encode", "base64-decode", "url-encode", "url-decode", "hex-encode", "hex-decode", "unicode-encode", "unicode-decode", "html-encode", "html-decode", "gzip-encode", "gzip-decode"]],
        [t("Hash & cipher", "哈希与加密"), ["md5", "SHA-1", "SHA-256", "SHA-512", "crc32", "hmac", "aes-encrypt", "aes-decrypt"]]
      ]
    });
  } else if (tool === "regex") {
    enhanceSelectMenu($("flags"), { prefix: t("Flags: ", "标志：") });
  } else if (tool === "convert") {
    const modeMenu = enhanceSelectMenu($("action"));
    $("sample").addEventListener("click", () => modeMenu.sync());
    enhanceSelectMenu($("base"), { prefix: t("Base: ", "输入进制：") });
    const { setupColorPicker } = await import("./color-picker.js");
    colorPicker = setupColorPicker({ toolbar, input, status, onColor: hex => {
      $("action").value = "color";
      modeMenu.sync();
      ctx.syncConditionalFields();
      input.value = hex;
      execute();
    } });
  } else if (tool === "qrcode") {
    enhanceSelectMenu($("level"), { prefix: t("Level: ", "容错：") });
    enhanceSelectMenu($("size"), { prefix: t("Size: ", "尺寸：") });
    enhanceSelectMenu($("margin"), { prefix: t("Margin: ", "边距：") });
  }
  const editors = /* @__PURE__ */ new Map();
  if (["json", "encoding", "regex", "diff"].includes(tool)) {
    const { mountEditor } = await import("./editor.js");
    for (const textarea of [input, $("second"), output].filter(Boolean)) {
      const lang = tool === "json" ? "json" : "";
      editors.set(textarea.id, mountEditor(textarea, { language: lang, readOnly: textarea === output, onChange: textarea === input ? ctx.onInputChange : void 0, label: textarea === output ? t("Result editor", "结果编辑器") : textarea === $("second") ? t("Modified text editor", "修改后文本编辑器") : t("Input editor", "输入编辑器") }));
    }
    for (const [id, editor] of editors) {
      const bar = id === "output" ? outputBar : id === "second" ? secondPanel.firstChild : inputBar;
      action(bar, t("Find", "查找"), () => editor.search());
      action(bar, "⛶", async () => {
        try {
          if (document.fullscreenElement) await document.exitFullscreen();
          else await editor.parent.closest(".tool-panel").requestFullscreen();
        } catch {
          status(t("Fullscreen unavailable", "全屏不可用"), true);
        }
      }, { "aria-label": t("Fullscreen editor", "全屏编辑器"), title: t("Fullscreen editor", "全屏编辑器") });
    }
    const errorLink = action(inputBar, t("Go to error", "定位错误"), () => {
      setTab("input");
      editors.get("input").locate(errorOffset);
    }, { id: "goto-error" });
    errorLink.hidden = true;
  }
  if (tool !== "uuid" && tool !== "diff") {
    let ratio = function(value) {
      value = Math.min(75, Math.max(25, value));
      grid.style.gridTemplateColumns = `minmax(0,${value}fr) 10px minmax(0,${100 - value}fr)`;
      handle.setAttribute("aria-valuenow", String(Math.round(value)));
    };
    const handle = el("div", void 0, { class: "panel-divider", role: "separator", tabindex: "0", "aria-label": t("Resize editor panels", "调整左右面板宽度"), "aria-orientation": "vertical", "aria-valuemin": "25", "aria-valuemax": "75", "aria-valuenow": "50" });
    grid.insertBefore(handle, outputPanel);
    handle.addEventListener("pointerdown", (e) => {
      handle.setPointerCapture(e.pointerId);
    });
    handle.addEventListener("pointermove", (e) => {
      if (handle.hasPointerCapture(e.pointerId)) {
        const box = grid.getBoundingClientRect();
        ratio((e.clientX - box.x) / box.width * 100);
      }
    });
    handle.addEventListener("pointerup", (e) => {
      if (handle.hasPointerCapture(e.pointerId)) handle.releasePointerCapture(e.pointerId);
    });
    handle.addEventListener("keydown", (e) => {
      if (["ArrowLeft", "ArrowRight", "Home", "End"].includes(e.key)) {
        e.preventDefault();
        ratio(e.key === "Home" ? 25 : e.key === "End" ? 75 : Number(handle.getAttribute("aria-valuenow")) + (e.key === "ArrowLeft" ? -5 : 5));
      }
    });
    handle.addEventListener("dblclick", () => ratio(50));
  }
  let viewMode = "text", lastResult, lastPayload, errorOffset = 0;
  if (tool === "uuid") {
    buttons.append($("clear"));
    $("run").textContent = t("Generate", "生成");
    enhanceSelectMenu($("action"));
    const styleMenu = enhanceSelectMenu($("style"), { prefix: t("Style: ", "格式：") });
    const updateOptions = () => {
      const uuid = ["v4", "v7"].includes($("action").value);
      $("length").disabled = uuid;
      $("style").disabled = !uuid;
      styleMenu?.sync();
    };
    $("action").addEventListener("change", updateOptions);
    updateOptions();
  }
  const special = ["jwt", "uuid", "timestamp", "convert", "qrcode", "regex", "diff"].includes(tool);
  const viewButtons = el("div", void 0, { class: "result-views" });
  outputBar.insertBefore(viewButtons, $("copy"));
  const views = {};
  if (tool === "json" || special && tool !== "qrcode") {
    for (const [name, label] of tool === "json" ? [["text", t("Text", "文本")], ["tree", t("Tree", "树视图")]] : [["structured", t("Preview", "结构化")], ["text", t("Raw text", "原文")]]) views[name] = action(viewButtons, label, () => {
      viewMode = name;
      display();
    }, { "data-view": name, "aria-pressed": "false" });
    viewMode = tool === "json" ? "text" : "structured";
  }
  const treeActions = el("div", void 0, { class: "tree-actions" });
  if (tool === "json") for (const [open, en, cn] of [[true, "Expand all", "全部展开"], [false, "Collapse all", "全部折叠"]]) action(treeActions, t(en, cn), () => {
    for (const n of preview.querySelectorAll("details")) n.open = open;
  });
  function row(parent, label, value) {
    const entry = el("div", void 0, { class: "value-row" });
    entry.append(el("span", label, { class: "value-label" }), el("code", String(value).length > 500 ? String(value).slice(0, 500) + "…" : String(value)));
    action(entry, t("Copy", "复制"), () => copy(String(value)));
    parent.append(entry);
  }
  async function copy(value) {
    try {
      await navigator.clipboard.writeText(value);
      status(t("Copied", "已复制"));
    } catch {
      status(t("Clipboard unavailable", "剪贴板不可用"), true);
    }
  }
  function section(title) {
    const box = el("section", void 0, { class: "result-card" });
    box.append(el("h3", title));
    preview.append(box);
    return box;
  }
  function renderTree() {
    try {
      let node = function(value2, key, depth = 0) {
        count++;
        if (depth > 64 || count > 1500) return el("p", t("Preview limit reached", "预览已达上限"));
        if (value2 && typeof value2 === "object" && !isLosslessNumber(value2)) {
          const d = el("details"), summary = el("summary", key + (Array.isArray(value2) ? ` [${value2.length}]` : ` {${Object.keys(value2).length}}`));
          d.open = depth < 2;
          d.append(summary);
          for (const [k, v] of Object.entries(value2)) {
            if (count >= 1500) {
              d.append(el("p", t("More nodes available in text/download", "更多节点请查看文本或下载")));
              break;
            }
            d.append(node(v, k, depth + 1));
          }
          return d;
        }
        return el("pre", key + ": " + stringify(value2));
      };
      const value = parse(lastResult.text);
      preview.append(treeActions);
      let count = 0;
      preview.append(node(value, "root"));
      output.hidden = true;
    } catch {
      viewMode = "text";
      output.hidden = false;
      status(t("This result is not JSON; showing text.", "当前结果不是 JSON，已显示文本。"), true);
    }
  }
  function display() {
    if (!lastResult) return;
    if (tool === "qrcode") return;
    preview.replaceChildren();
    output.hidden = false;
    if (viewMode === "tree") renderTree();
    else if (viewMode === "structured") {
      output.hidden = true;
      if (tool === "jwt") {
        const data = parse(lastResult.text), badge = section(t("Verification & time", "验签与时间"));
        const signature = el("p", localizeMessage(data.signature), { class: "signature-state" });
        if (data.signature.startsWith("Signature valid")) signature.classList.add("valid");
        else if (data.signature.startsWith("Signature invalid")) signature.classList.add("invalid");
        badge.append(signature);
        row(badge, t("Expiration", "有效期"), data.expired === null ? t("No exp claim", "未提供 exp") : data.expired ? t("Expired", "已过期") : t("Not expired", "尚未过期"));
        for (const [key, value] of Object.entries(data.times)) row(badge, key, value.utc + " · " + value.local);
        for (const key of ["header", "payload"]) {
          const card = section(key === "header" ? "Header" : "Payload");
          card.append(el("pre", stringify(data[key], null, 2)));
          action(card, t("Copy", "复制"), () => copy(stringify(data[key], null, 2)));
        }
        preview.append(el("p", localizeMessage(data.note), { class: "result-note" }));
      } else if (tool === "uuid") {
        const values = lastResult.text.split("\n"), card = section(t("{0} generated values", `${values.length} 个生成结果`, [values.length]));
        values.forEach((v, i) => row(card, String(i + 1).padStart(2, "0"), v));
      } else if (tool === "timestamp") {
        const blocks = lastResult.text.split("\n\n");
        for (const block of blocks.slice(0, 100)) {
          const [title, ...lines] = block.split("\n"), card = section(title);
          for (const line of lines) {
            const index = line.indexOf(": ");
            row(card, line.slice(0, index), line.slice(index + 2));
          }
        }
        if (blocks.length > 100) preview.append(el("p", t("Showing first 100; download for all results.", "仅预览前 100 项，下载获取全部结果。")));
      } else if (tool === "convert") {
        const card = section(lastResult.hex ? t("Color values", "颜色值") : t("Base conversion", "进制转换"));
        if (lastResult.hex) {
          colorPicker?.sync(lastResult.hex);
          const picker = el("input", void 0, { type: "color", value: lastResult.hex, "aria-label": t("Choose a color", "选择颜色") });
          picker.addEventListener("change", () => {
            input.value = picker.value;
            execute();
          });
          card.append(picker);
        }
        for (const line of lastResult.text.split("\n")) {
          const index = line.indexOf(": ");
          row(card, index < 0 ? "" : line.slice(0, index), index < 0 ? line : line.slice(index + 2));
        }
      } else if (tool === "regex") {
        const matches = lastResult.matches || JSON.parse(lastResult.text), card = section(t("{0} matches", `${matches.length} 个匹配`, [matches.length]));
        const table = el("table", void 0, { class: "matches-table" }), thead = el("thead"), tr = el("tr");
        for (const name of ["#", t("Position", "位置"), t("Match", "匹配"), t("Groups", "捕获组")]) tr.append(el("th", name));
        thead.append(tr);
        table.append(thead);
        const body = el("tbody");
        for (const [i, m] of matches.slice(0, 500).entries()) {
          const r = el("tr");
          for (const value of [i + 1, m.index, m.match, JSON.stringify(m.groups || [])]) r.append(el("td", String(value).slice(0, 2e3)));
          r.addEventListener("click", () => {
            setTab("input");
            editors.get("input").locate(m.index);
          });
          body.append(r);
        }
        table.append(body);
        card.append(table);
        if (matches.length > 500) card.append(el("p", t("Preview: first 500 matches. Copy/download includes all.", "预览前 500 个匹配，复制或下载包含全部。")));
      } else if (tool === "diff") {
        const card = section(t("Unified changes", "差异预览"));
        let count = 0;
        for (const line of lastResult.text.split("\n")) {
          if (++count > 2e3) {
            card.append(el("p", t("Preview truncated; download the full patch.", "预览已截断，请下载完整差异。")));
            break;
          }
          card.append(el("pre", line.slice(0, 4e3), { class: line.startsWith("+") ? "diff-added" : line.startsWith("-") ? "diff-removed" : "diff-context" }));
        }
      }
    }
    for (const [name, b] of Object.entries(views)) b.setAttribute("aria-pressed", String(name === viewMode));
  }
  const api = {
    getAction() {
      return tool === "json" ? jsonAction : ($("action")?.value || "");
    },
    reset() {
      lastResult = null;
      preview.replaceChildren();
      editors.forEach((e) => e.clearMarks());
      $("goto-error")?.setAttribute("hidden", "");
      output.hidden = special;
      if (special) showPlaceholder();
    },
    error(message) {
      const m = message.match(/(?:position|offset)\s*(\d+)/i);
      if (m && editors.has("input")) {
        errorOffset = Number(m[1]);
        $("goto-error").hidden = false;
      }
    },
    render(result, payload) {
      lastResult = result;
      lastPayload = payload;
      $("goto-error")?.setAttribute("hidden", "");
      if (tool === "json") editors.get("output").setLanguage(payload.action?.startsWith("code-") ? payload.action.slice(5) : ["format", "compact", "sort", "unescape", "from-yaml", "from-toml"].includes(payload.action) ? "json" : "");
      if (tool === "regex") {
        const matches = result.matches || JSON.parse(result.text);
        editors.get("input").highlight(matches.map((m) => [m.index, m.index + m.match.length]));
      }
      if (tool === "diff" && result.changes) {
        let left = 0, right = 0;
        const removed = [], added = [];
        for (const p of result.changes) {
          if (p.removed) {
            removed.push([left, left + p.value.length]);
            left += p.value.length;
          } else if (p.added) {
            added.push([right, right + p.value.length]);
            right += p.value.length;
          } else {
            left += p.value.length;
            right += p.value.length;
          }
        }
        editors.get("input").highlight(removed, "diff-removed");
        editors.get("second").highlight(added, "diff-added");
      }
      display();
      if (!["json", "encoding", "jwt", "timestamp", "convert", "qrcode"].includes(tool) && matchMedia("(max-width: 800px)").matches) setTab("output");
    }
  };
  function showPlaceholder() {
    preview.replaceChildren();
    if (tool === "qrcode") preview.append(el("p", t("Enter text to generate a QR code.", "输入内容后将在此处实时生成二维码。"), { class: "preview-placeholder" }));
    else if (tool === "diff") preview.append(el("p", t("Click Compare to see the differences.", "点击“对比”查看两份文本的差异。"), { class: "preview-placeholder" }));
    else if (tool === "regex") preview.append(el("p", t("Run to see structured results.", "执行后将在此处显示结构化结果。"), { class: "preview-placeholder" }));
    else preview.append(el("p", t("Enter input to preview structured results.", "输入内容后将在此处实时显示结构化结果。"), { class: "preview-placeholder" }));
  }
  if (special) {
    output.hidden = true;
    showPlaceholder();
  }
  return api;
}
export {
  setupWorkspace
};
