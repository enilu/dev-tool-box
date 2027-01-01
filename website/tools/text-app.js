import { setupWorkspace } from "./workspace.js";
const zh = document.documentElement.lang === "zh-CN";
const t = (en, cn) => zh ? cn : en;
const host = document.querySelector("#tool-app"), tool = host.dataset.tool;
const liveTool = ["json", "encoding", "jwt", "timestamp", "convert", "qrcode"].includes(tool);
host.inert = true;
const $ = (id) => document.getElementById(id);
const el = (tag, text, attrs = {}) => {
  const e = document.createElement(tag);
  if (text !== void 0) e.textContent = text;
  for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
  return e;
};
const names = { json: ["JSON workbench", "JSON 工作台"], encoding: ["Encoding & hashes", "编码与哈希"], jwt: ["JWT inspector", "JWT 解析"], uuid: ["UUID & secrets", "UUID 与密钥"], timestamp: ["Timestamp converter", "时间戳"], regex: ["Regex extractor", "正则提取"], diff: ["Text diff", "文本对比"], convert: ["Numbers & colors", "进制与颜色"], qrcode: ["QR codes", "二维码"] };
const actions = {
  json: [["format", "Format / 格式化"], ["compact", "Compact / 压缩"], ["sort", "Sort keys / 键排序"], ["tree", "Tree / 折叠树"], ["escape", "Escape / 转义"], ["unescape", "Unescape / 去转义"], ["yaml", "JSON → YAML"], ["from-yaml", "YAML → JSON"], ["toml", "JSON → TOML"], ["from-toml", "TOML → JSON"], ["xml", "JSON → XML"], ...["typescript", "java", "go", "rust", "python", "kotlin"].map((s) => ["code-" + s, "JSON → " + s])],
  encoding: [...[["base64", "Base64"], ["url", "URL"], ["hex", "Hex"], ["unicode", "Unicode"], ["html", "HTML"], ["gzip", "Gzip"]].flatMap(([k, label]) => [[k + "-encode", label + " " + t("encode", "编码")], [k + "-decode", label + " " + t("decode", "解码")]]), ["md5", "MD5"], ["SHA-1", "SHA-1"], ["SHA-256", "SHA-256"], ["SHA-512", "SHA-512"], ["crc32", "CRC32"], ["hmac", "HMAC-SHA256"], ["aes-encrypt", "AES-128-CBC " + t("encrypt", "加密")], ["aes-decrypt", "AES-128-CBC " + t("decrypt", "解密")]],
  uuid: [["v4", "UUID v4"], ["v7", "UUID v7"], ["nanoid", "NanoID"], ["hex", "Hex " + t("key", "密钥")], ["base64", "Base64 " + t("key", "密钥")], ["password", t("Password", "随机密码")]],
  convert: [["radix", t("Number base", "进制转换")], ["color", t("Color", "颜色转换")]]
};
const samples = { json: '{"name":"Dev Toolbox","id":9007199254740993,"active":true,"tags":["local","web"],"meta":{"version":"0.3.0"}}', encoding: "Hello 你好 🌍", jwt: "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJkZW1vIiwiZXhwIjoxODkzNDU2MDAwfQ.", uuid: "", timestamp: "1735689600\n2025-01-01T00:00:00Z", regex: "Order A-1024\nOrder B-2048", diff: "Hello world\nVersion 1\n", convert: "255", qrcode: "https://toolbox.microapp.store/" };
let worker, timer, liveTimer, full = "", busy = false, generation = 0, canvas, logoFile, workbench;
const toolbar = el("div", void 0, { class: "tool-toolbar" });
host.append(toolbar);
function field(id, label, type = "text", value = "", parent = toolbar) {
  const wrap = el("label", void 0, { class: "tool-field" });
  wrap.append(el("span", label));
  const input2 = el("input", void 0, { id, type, value });
  if (type === "password") {
    const group = el("span", void 0, { class: "secret-input" });
    const toggle = el("button", t("Show", "显示"), { type: "button", class: "secret-toggle", "aria-pressed": "false", "aria-label": t("Show secret", "显示密钥") });
    toggle.addEventListener("click", (event) => {
      event.preventDefault();
      const visible = input2.type === "password";
      input2.type = visible ? "text" : "password";
      toggle.textContent = visible ? t("Hide", "隐藏") : t("Show", "显示");
      toggle.setAttribute("aria-pressed", String(visible));
      toggle.setAttribute("aria-label", visible ? t("Hide secret", "隐藏密钥") : t("Show secret", "显示密钥"));
    });
    group.append(input2, toggle);
    wrap.append(group);
  } else {
    wrap.append(input2);
  }
  parent.append(wrap);
  return input2;
}
function select(id, label, options) {
  const wrap = el("label", void 0, { class: "tool-field" });
  wrap.append(el("span", label));
  const s = el("select", void 0, { id });
  for (const [value, text] of options) s.append(el("option", text, { value }));
  wrap.append(s);
  toolbar.append(wrap);
  return s;
}
if (actions[tool]) select("action", t("Operation", "操作"), actions[tool]);
if (tool === "encoding" || tool === "jwt") field("param", tool === "jwt" ? t("Secret (optional)", "Secret（可选）") : t("HMAC secret / AES Key|IV", "HMAC 密钥 / AES Key|IV"), "password");
if (tool === "uuid") {
  field("count", t("Count (1–500)", "数量（1–500）"), "number", "10");
  field("length", t("Length / bytes for keys", "长度 / 密钥字节数"), "number", "32");
  select("style", t("UUID style", "UUID 格式"), [["default", t("Default", "默认")], ["compact", t("No hyphens", "去横杠")], ["upper", t("Uppercase", "大写")], ["compact-upper", t("Uppercase, no hyphens", "大写并去横杠")]]);
}
if (tool === "regex") {
  field("param", t("Pattern (JavaScript)", "表达式（JavaScript）"), "text", "[A-Z]-([0-9]+)");
  select("flags", t("Flags", "标志"), [["g", "g"], ["gi", "gi"], ["gm", "gm"], ["gim", "gim"], ["gs", "gs"], ["gu", "gu"]]);
}
if (tool === "convert") select("base", t("Input base", "输入进制"), [["10", "10"], ["2", "2"], ["8", "8"], ["16", "16"]]);
if (tool === "qrcode") {
  const level = select("level", t("Error correction", "容错等级"), ["L", "M", "Q", "H"].map((v) => [v, v]));
  level.value = "M";
  level.addEventListener("change", () => execute());
  const size = select("size", t("PNG size", "PNG 尺寸"), ["320", "512", "1024"].map((s) => [s, s + " px"]));
  size.addEventListener("change", () => execute());
  const margin = select("margin", t("Margin (modules)", "边距（模块）"), Array.from({ length: 13 }, (_, n) => [String(n), n === 4 ? t("4 (recommended)", "4（推荐）") : String(n)]));
  margin.value = "4";
  margin.addEventListener("change", () => execute());
  const logo = el("input", void 0, { id: "logo", type: "file", accept: "image/png,image/jpeg,image/webp", hidden: "" });
  const logoWrap = el("div", void 0, { class: "tool-file-control" });
  const logoButton = el("button", t("Logo", "中心图片"), { id: "logo-trigger", type: "button", class: "panel-action", title: t("Optional center logo (≤ 2 MiB)", "可选中心图片（≤ 2 MiB）") });
  logoButton.addEventListener("click", () => logo.click());
  const logoChip = el("span", void 0, { id: "logo-chip", class: "file-chip", hidden: "" });
  const logoName = el("span", "", { class: "file-chip-name" });
  const logoRemove = el("button", "×", { id: "logo-remove", type: "button", class: "file-chip-clear", "aria-label": t("Remove logo", "移除中心图片") });
  logoRemove.addEventListener("click", () => {
    logo.value = "";
    logoFile = null;
    logoChip.hidden = true;
    execute();
  });
  logoChip.append(logoName, logoRemove);
  logoWrap.append(logo, logoButton, logoChip);
  toolbar.append(logoWrap);
  logo.addEventListener("change", () => {
    logoFile = logo.files[0];
    if (logoFile?.size > 2 * 1024 * 1024) {
      status(t("Logo exceeds 2 MiB", "中心图片超过 2 MiB"), true);
      logo.value = "";
      logoFile = null;
      logoChip.hidden = true;
      return;
    }
    if (logoFile) {
      logoName.textContent = logoFile.name;
      logoName.title = logoFile.name;
      logoChip.hidden = false;
    } else {
      logoChip.hidden = true;
    }
    execute();
  });
}
function syncConditionalFields() {
  if (tool === "encoding") {
    const needsSecret = ["hmac", "aes-encrypt", "aes-decrypt"].includes($("action").value);
    $("param")?.closest(".tool-field")?.toggleAttribute("hidden", !needsSecret);
  }
  if (tool === "convert") {
    $("base")?.closest(".tool-field")?.toggleAttribute("hidden", $("action").value === "color");
  }
}
syncConditionalFields();
const grid = el("div", void 0, { class: "tool-grid" });
host.append(grid);
const inputPanel = el("section", void 0, { class: "tool-panel" });
grid.append(inputPanel);
const inputLabel = el("label", t("Input", "输入"), { for: "input", class: "panel-label" });
inputPanel.append(inputLabel);
const input = el("textarea", void 0, { id: "input", spellcheck: "false", "aria-describedby": "tool-hint", placeholder: t("Paste text here…", "在此粘贴文本…") });
input.value = samples[tool];
inputPanel.append(input);
if (tool === "uuid") {
  inputPanel.hidden = true;
  grid.classList.add("single");
}
if (tool === "diff") {
  const l = el("label", t("Modified text", "修改后文本"), { for: "second", class: "panel-label" });
  const s = el("textarea", void 0, { id: "second", spellcheck: "false" });
  s.value = "Hello world\nVersion 2\n";
  inputPanel.append(l, s);
}
const outputPanel = el("section", void 0, { class: "tool-panel" });
grid.append(outputPanel);
outputPanel.append(el("h2", t("Result", "结果"), { class: "panel-label" }));
const output = el("textarea", void 0, { id: "output", readonly: "", spellcheck: "false", "aria-label": t("Result", "结果") });
outputPanel.append(output);
const preview = el("div", void 0, { id: "preview" });
outputPanel.append(preview);
const buttons = el("div", void 0, { class: "tool-buttons" });
host.insertBefore(buttons, grid);
function button(id, title, fn, primary = false) {
  const b = el("button", title, { id, type: "button", class: "button " + (primary ? "button-primary" : "button-secondary") });
  b.addEventListener("click", fn);
  buttons.append(b);
  return b;
}
const runButton = liveTool ? null : button("run", tool === "diff" ? t("Compare", "对比") : t("Run", "执行"), () => execute(), true);
if (runButton && tool !== "diff") runButton.classList.add("heading-primary");
button("sample", t("Example", "示例"), () => {
  input.value = samples[tool];
  if (tool === "diff" && $("second")) $("second").value = "Hello world\nVersion 2\n";
  if (tool === "convert") {
    $("action").value = "radix";
    syncConditionalFields();
  }
  execute();
});
button("clear", t("Clear", "清空"), () => {
  stop();
  generation++;
  input.value = "";
  if ($("second")) $("second").value = "";
  if ($("param")) $("param").value = "";
  if ($("logo")) $("logo").value = "";
  if ($("logo-chip")) $("logo-chip").hidden = true;
  logoFile = null;
  full = "";
  output.value = "";
  preview.replaceChildren();
  canvas = null;
  workbench?.reset();
  stop();
  updateOutputButtons();
  status(t("Cleared", "已清空"));
});
const copyButton = button("copy", t("Copy", "复制"), async () => {
  if (!full) return;
  try {
    await navigator.clipboard.writeText(full);
    status(t("Copied", "已复制"));
  } catch {
    status(t("Clipboard unavailable; select and copy the result.", "剪贴板不可用，请选中结果手动复制。"), true);
  }
});
function download(blob, name) {
  const u = URL.createObjectURL(blob), a = el("a", void 0, { href: u, download: name });
  a.click();
  setTimeout(() => URL.revokeObjectURL(u), 1e3);
}
const downloadButton = button("download", t("Export", "导出"), () => {
  if (canvas) canvas.toBlob((b) => {
    if (b) download(b, "dev-toolbox-qr.png");
  });
  else if (full) download(new Blob([full], { type: "text/plain;charset=utf-8" }), "dev-toolbox-" + tool + ".txt");
});
downloadButton.title = tool === "qrcode" ? t("Export PNG", "导出 PNG") : t("Export result", "导出结果");
if (tool === "qrcode") copyButton.hidden = true;
function updateOutputButtons() {
  if (tool === "qrcode") {
    copyButton.hidden = true;
    downloadButton.disabled = !canvas;
  } else {
    copyButton.disabled = !full;
    downloadButton.disabled = !full;
  }
}
updateOutputButtons();
if (tool === "timestamp") button("now", t("Current time", "当前时间"), () => {
  input.value = String(Date.now());
  execute();
});
if (tool === "encoding") {
  const f = el("input", void 0, { id: "file", type: "file", hidden: "" });
  const trigger = el("button", t("File SHA-256", "文件 SHA-256"), { id: "file-trigger", type: "button", class: "panel-action", title: t("Hash a local file with SHA-256 (≤ 64 MiB)", "计算本地文件 SHA-256（≤ 64 MiB）") });
  trigger.addEventListener("click", () => f.click());
  buttons.append(f, trigger);
  f.addEventListener("change", async () => {
    const file = f.files[0];
    if (!file) return;
    if (file.size > 64 * 1024 * 1024) {
      status(t("File exceeds 64 MiB", "文件超过 64 MiB"), true);
      f.value = "";
      return;
    }
    await execute(file);
    f.value = "";
  });
}
const statusEl = el("p", t("Ready. Inputs stay in this browser.", "就绪。输入仅在当前浏览器中处理。"), { id: "status", role: "status", "aria-live": "polite" });
host.append(statusEl);
function status(text, error = false) {
  statusEl.textContent = text;
  statusEl.classList.toggle("tool-error", error);
}
function stop() {
  worker?.terminate();
  clearTimeout(timer);
  clearTimeout(liveTimer);
  busy = false;
  if (runButton) runButton.disabled = false;
  host.setAttribute("aria-busy", "false");
}
function scheduleLive() {
  if (!liveTool) return;
  stop();
  generation++;
  full = "";
  output.value = "";
  preview.replaceChildren();
  canvas = null;
  workbench?.reset();
  updateOutputButtons();
  if (tool !== "encoding" && !input.value.trim()) {
    status(t("Cleared", "已清空"));
    return;
  }
  status(t("Updating result…", "正在更新结果…"));
  liveTimer = setTimeout(() => execute(), 200);
}
if (liveTool) input.addEventListener("input", scheduleLive);
if (tool === "encoding" || tool === "jwt") $("param").addEventListener("input", scheduleLive);
if (tool === "convert") $("base").addEventListener("change", () => execute());
if (tool === "uuid") {
  $("action").addEventListener("change", () => execute());
  $("style").addEventListener("change", () => execute());
  for (const id of ["count", "length"]) {
    $(id).addEventListener("change", () => execute());
  }
}
async function show(result, job) {
  full = result.text ?? "";
  output.value = full.length > 2e5 ? full.slice(0, 2e5) + "\n" + t("Preview truncated; copy/download keeps the full result.", "预览已截断，复制或下载可获取完整结果。") : full;
  preview.replaceChildren();
  canvas = null;
  output.hidden = Boolean(result.matrix);
  inputPanel.hidden = tool === "uuid";
  if (result.matrix) {
    const c = el("canvas", void 0, { "aria-label": t("Generated QR code", "生成的二维码"), role: "img" });
    const size = Number($("size").value), margin = Number($("margin").value), modules = result.size + 2 * margin;
    c.width = c.height = size;
    const ctx = c.getContext("2d");
    ctx.fillStyle = "#fff";
    ctx.fillRect(0, 0, size, size);
    ctx.fillStyle = "#000";
    result.matrix.forEach((v, i) => {
      if (!v) return;
      const x = i % result.size + margin, y = Math.floor(i / result.size) + margin;
      const left = Math.round(x * size / modules), top = Math.round(y * size / modules);
      ctx.fillRect(left, top, Math.round((x + 1) * size / modules) - left, Math.round((y + 1) * size / modules) - top);
    });
    if (logoFile) {
      const image = await createImageBitmap(logoFile);
      try {
        if (job !== generation) return;
        const s = Math.round(size * result.size / modules * 0.2), o = (size - s) / 2;
        ctx.fillStyle = "#fff";
        ctx.fillRect(o - 4, o - 4, s + 8, s + 8);
        const ratio = Math.min(s / image.width, s / image.height);
        ctx.drawImage(image, (size - image.width * ratio) / 2, (size - image.height * ratio) / 2, image.width * ratio, image.height * ratio);
      } finally {
        image.close();
      }
    }
    canvas = c;
    preview.append(c, el("p", t("Scan-test before sharing. Logos can reduce readability; use H correction.", "分享前请扫码验证。中心图片会降低可识别性，建议使用 H 容错。") + (margin < 4 ? t(" Margins below 4 modules can reduce scan reliability.", " 边距小于 4 个模块可能影响扫码识别。") : "")));
  }
  if (result.hex) {
    const swatch = el("input", void 0, { type: "color", value: result.hex, "aria-label": t("Color preview", "颜色预览"), disabled: "" });
    preview.append(swatch);
  }
  updateOutputButtons();
}
async function execute(file) {
  stop();
  if (liveTool && tool !== "encoding" && !file && !input.value.trim()) {
    scheduleLive();
    return;
  }
  const job = ++generation;
  const started = performance.now();
  full = "";
  output.value = "";
  preview.replaceChildren();
  canvas = null;
  updateOutputButtons();
  busy = true;
  if (runButton) runButton.disabled = true;
  host.setAttribute("aria-busy", "true");
  status(t("Processing…", "处理中…"));
  try {
    if (new TextEncoder().encode(input.value).length > 2 * 1024 * 1024) throw Error(t("Input exceeds 2 MiB", "输入超过 2 MiB"));
    const payload = { tool, input: input.value, second: $("second")?.value, action: workbench?.getAction?.() ?? ($("action")?.value || ""), param: $("param")?.value || "", flags: $("flags")?.value, count: $("count")?.value, length: $("length")?.value, style: $("style")?.value, base: $("base")?.value, level: $("level")?.value };
    if (file) payload.fileBytes = await file.arrayBuffer();
    if (job !== generation) return;
    worker = new Worker("/assets/tools/worker.js" + ("?v=" + host.dataset.assetVersion), { type: "module" });
    worker.onmessage = async ({ data }) => {
      if (job !== generation) return;
      stop();
      if (data.error) {
        status(data.error, true);
        workbench?.error(data.error);
        return;
      }
      try {
        await show(data.result, job);
        if (job !== generation) return;
        workbench?.render(data.result, payload);
        if (job === generation) status(t("Done · processed locally", "完成 · 已在浏览器本地处理") + ` · ${Math.round(performance.now() - started)} ms`);
      } catch (e) {
        if (job === generation) status(e.message, true);
      }
    };
    worker.onerror = () => {
      if (job !== generation) return;
      stop();
      status(t("Processing failed. Please reload or check browser compatibility.", "处理失败，请刷新页面或检查浏览器兼容性。"), true);
    };
    worker.postMessage(payload, payload.fileBytes ? [payload.fileBytes] : []);
    timer = setTimeout(() => {
      if (job !== generation) return;
      stop();
      generation++;
      status(t("Timed out (10 seconds). Reduce input or simplify the regex.", "处理超过 10 秒，已终止。请减少输入或简化正则。"), true);
    }, 1e4);
  } catch (e) {
    stop();
    status(e.message, true);
  }
}
$("action")?.addEventListener("change", () => {
  if (tool === "convert") input.value = $("action").value === "color" ? "#28745a" : "255";
  syncConditionalFields();
  if (liveTool && tool !== "json") execute();
});
function executeShortcut(e) {
  if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
    e.preventDefault();
    e.stopPropagation();
    execute();
  }
}
host.addEventListener("keydown", executeShortcut, true);
document.querySelector(".tool-heading")?.addEventListener("keydown", executeShortcut, true);
window.addEventListener("pagehide", () => {
  stop();
});
window.addEventListener("pageshow", (event) => {
  if (event.persisted && liveTool) execute();
});
if (runButton) runButton.disabled = true;
workbench = await setupWorkspace({ host, toolbar, grid, inputPanel, outputPanel, input, output, preview, buttons, status, execute, onInputChange: scheduleLive });
if (runButton) runButton.disabled = false;
host.dataset.ready = "true";
host.inert = false;
if (tool === "uuid" || liveTool) execute();
