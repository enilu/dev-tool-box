import { test, expect } from "@playwright/test";
import path from "node:path";
import { readFile } from "node:fs/promises";
import { PDFDocument } from "pdf-lib";
import { unzipSync } from "fflate";
test("screen color picking switches modes and updates HEX RGB HSL in all languages", async ({ page }) => {
  await page.addInitScript(() => {
    window.EyeDropper = class {
      open() {
        window.pickerCalls = (window.pickerCalls || 0) + 1;
        return Promise.resolve({ sRGBHex: "#123456" });
      }
    };
  });
  for (const [prefix, title] of [["zh-CN/", "屏幕取色"], ["", "Pick screen color"], ["ja/", "画面から色を取得"]]) {
    await page.goto(`/${prefix}tools/convert/`);
    await expect(page.locator("#status")).toContainText(/Done|完成|完了/);
    await expect(page.locator("#pick-screen-color")).toHaveText(title);
    expect(await page.evaluate(() => window.pickerCalls || 0)).toBe(0);
    await page.locator("#pick-screen-color").click();
    await expect(page.locator("#action")).toHaveValue("color");
    await expect(page.locator("#base")).toBeHidden();
    await expect(page.locator("#input")).toHaveValue("#123456");
    await expect(page.locator("#preview")).toContainText("#123456");
    await expect(page.locator("#preview")).toContainText("rgb(18, 52, 86)");
    await expect(page.locator("#preview")).toContainText("hsl(");
    await expect(page.locator("#color-palette")).toHaveValue("#123456");
    await expect(page.locator("#pick-screen-color")).toBeEnabled();
    await page.setViewportSize({ width: 390, height: 844 });
    await page.locator("#tools-theme-toggle").click();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    await expect(page.locator("#pick-screen-color")).toBeVisible();
    await page.setViewportSize({ width: 1440, height: 900 });
  }
});

test("screen picker cancellation, failure and late results keep current input safe", async ({ page }) => {
  await page.addInitScript(() => {
    window.EyeDropper = class {
      open({ signal }) {
        window.pickerSignal = signal;
        if (window.pickMode === "cancel") return Promise.reject(new DOMException("Cancelled", "AbortError"));
        if (window.pickMode === "error") return Promise.reject(new Error("Unavailable"));
        return new Promise(resolve => { window.resolveColor = resolve; });
      }
    };
  });
  await page.goto("/zh-CN/tools/convert/");
  await expect(page.locator("#status")).toContainText("完成");
  const previousOutput = await page.locator("#output").inputValue();
  for (const [mode, message] of [["cancel", "已取消取色"], ["error", "取色失败"]]) {
    await page.evaluate(mode => { window.pickMode = mode; }, mode);
    await page.locator("#pick-screen-color").click();
    await expect(page.locator("#status")).toContainText(message);
    await expect(page.locator("#input")).toHaveValue("255");
    await expect(page.locator("#output")).toHaveValue(previousOutput);
    await expect(page.locator("#pick-screen-color")).toBeEnabled();
  }
  await page.evaluate(() => { window.pickMode = "pending"; });
  await page.locator("#pick-screen-color").click();
  await expect(page.locator("#pick-screen-color")).toBeDisabled();
  await page.locator("#clear").click();
  expect(await page.evaluate(() => window.pickerSignal.aborted)).toBe(true);
  await page.evaluate(() => window.resolveColor({ sRGBHex: "#abcdef" }));
  await expect(page.locator("#input")).toHaveValue("");
  await expect(page.locator("#output")).toHaveValue("");
  await expect(page.locator("#status")).toContainText("已清空");
  await expect(page.locator("#pick-screen-color")).toBeEnabled();
});

test("unsupported browsers retain a localized palette and working conversions", async ({ page }) => {
  await page.addInitScript(() => { window.EyeDropper = undefined; });
  for (const prefix of ["", "zh-CN/", "ja/"]) {
    await page.goto(`/${prefix}tools/convert/`);
    await expect(page.locator("#pick-screen-color")).toBeDisabled();
    await expect(page.locator("#screen-color-hint")).toBeVisible();
    await page.locator("#color-palette").evaluate(el => {
      el.value = "#aabbcc";
      el.dispatchEvent(new Event("input", { bubbles: true }));
    });
    await expect(page.locator("#input")).toHaveValue("#aabbcc");
    await expect(page.locator("#action")).toHaveValue("color");
    await expect(page.locator("#preview")).toContainText("#aabbcc");
    await page.setViewportSize({ width: 390, height: 844 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    await page.setViewportSize({ width: 1440, height: 900 });
  }
});

test("Japanese pages expose localized navigation, metadata and all fifteen tools", async ({ page }) => {
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  for (const route of ["", "download/", "changelog/", "tools/"]) {
    await page.goto("/ja/" + route);
    await expect(page.locator("html")).toHaveAttribute("lang", "ja");
    await expect(page.locator('link[rel="canonical"]')).toHaveAttribute("href", "https://toolbox.microapp.store/ja/" + route);
    await expect(page.locator('link[hreflang="ja"]')).toHaveAttribute("href", "https://toolbox.microapp.store/ja/" + route);
    await expect(page.locator('.language-menu a[hreflang="en"]')).toHaveAttribute("href", "/" + route);
    await expect(page.locator('.language-menu a[hreflang="zh-CN"]')).toHaveAttribute("href", "/zh-CN/" + route);
    await expect(page.locator(".site-header")).toContainText("オンラインツール");
  }
  const links = await page.locator(".tool-card").evaluateAll(nodes => nodes.map(node => node.getAttribute("href")));
  expect(links).toHaveLength(15);
  for (const url of links) {
    await page.goto(url);
    await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
    await expect(page.locator(".tool-help summary")).toHaveText("使い方と制限");
    await expect(page.locator("#tools-theme-toggle")).toHaveText("☾ ダークモード");
    await page.locator("#tools-theme-toggle").click();
    await expect(page.locator("#tools-theme-toggle")).toHaveText("☀ ライトモード");
    await page.locator("#tools-theme-toggle").click();
    await page.setViewportSize({ width: 390, height: 844 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    await page.setViewportSize({ width: 1440, height: 900 });
  }
  expect(errors).toEqual([]);
});

test("Japanese writing tools retain drafts across languages and translate dynamic labels and search", async ({ page }) => {
  await page.goto("/ja/tools/notepad/");
  await expect(page.locator(".notepad-tab.active")).toContainText("メモ 1");
  await fillInput(page, "note-text", "日本語のメモ\n二行目");
  await expect(page.locator("#note-state")).toContainText("端末に保存済み");
  await expect(page.locator("#note-stats")).toContainText("2 行");
  await expect(page.locator("#note-cursor")).toContainText("2 行、4 列");
  await page.locator("#note-add-tab").click();
  await expect(page.locator(".notepad-tab.active")).toContainText("メモ 2");
  await page.locator("#note-find").click();
  await expect(page.locator(".cm-search")).toContainText("すべて置換");
  await page.locator(".cm-search").press("Escape");
  await page.locator(".notepad-tab-btn").first().click();
  await page.goto("/zh-CN/tools/notepad/");
  await expect(page.locator("#note-text")).toHaveValue("日本語のメモ\n二行目");
  await page.goto("/ja/tools/markdown/");
  await expect(page.locator("#md-preview h1")).toHaveText("Markdown エディター");
  await page.goto("/ja/tools/todos/");
  await page.locator("#todo-input").fill("日語対応を確認する");
  await page.locator("#todo-input").press("Enter");
  await expect(page.locator("#todo-counts")).toHaveText("未完了 1 件・完了 0 件");
  await page.locator('#todo-list input[type="checkbox"]').check();
  await expect(page.locator("#todo-counts")).toHaveText("未完了 0 件・完了 1 件");
});

test("Japanese developer tools execute and show localized errors", async ({ page }) => {
  for (const tool of ["json", "encoding", "jwt", "uuid", "timestamp", "regex", "diff", "convert", "qrcode"]) {
    await page.goto(`/ja/tools/${tool}/`);
    if (tool === "regex" || tool === "diff") await page.locator("#run").click();
    await expect(page.locator("#status")).toContainText("完了・端末内で処理");
    if (tool === "qrcode") await expect(page.locator("canvas")).toHaveCount(1);
    else expect(await page.locator("#output").inputValue()).not.toBe("");
  }
  await page.goto("/ja/tools/jwt/");
  await fillInput(page, "input", "invalid");
  await expect(page.locator("#status")).toHaveText("JWT の形式が無効です");
});

test("encoding runs live, JSON controls share a row, and Compare sits between diff sources", async ({ page }) => {
  await page.goto("/zh-CN/tools/encoding/");
  await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
  await expect(page.locator("#run")).toHaveCount(0);
  await fillInput(page, "input", "abc");
  await expect(page.locator("#output")).toHaveValue("YWJj");
  await page.locator("#action").selectOption("hex-encode");
  await expect(page.locator("#output")).toHaveValue("616263");
  await expect(page.locator("#param")).toBeHidden();
  await page.locator("#action").selectOption("hmac");
  await expect(page.locator("#param")).toBeVisible();
  await page.locator("#param").fill("secret-one");
  await expect(page.locator("#output")).toHaveValue(/^[a-f0-9]{64}$/);
  const first = await page.locator("#output").inputValue();
  await page.locator(".secret-toggle").click();
  await expect(page.locator("#param")).toHaveAttribute("type", "text");
  await page.locator("#param").fill("secret-two");
  await expect(page.locator("#output")).not.toHaveValue(first);
  await expect(page.locator("#output")).toHaveValue(/^[a-f0-9]{64}$/);
  await page.locator("#clear").click();
  await page.waitForTimeout(350);
  await expect(page.locator("#output")).toHaveValue("");
  await expect(page.locator("#status")).toHaveText("已清空");
  await page.goto("/zh-CN/tools/json/");
  await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
  await expect(page.locator(".tool-toolbar .tool-field>span")).toHaveCount(0);
  const menuSummary = await page.locator("#action-menu > summary").boundingBox(), quick = await page.locator("[data-action=format]").boundingBox();
  expect(Math.abs(menuSummary.y + menuSummary.height / 2 - quick.y - quick.height / 2)).toBeLessThan(2);
  await page.locator("[data-action=compact]").click();
  await expect(page.locator("[data-action=compact]")).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator("#action-menu > summary")).toHaveText("格式转换 ▾");
  await page.locator("#code-language-menu > summary").click();
  await page.locator('#code-language-menu [data-value="typescript"]').click();
  await expect(page.locator("#code-language-menu > summary")).toHaveText("TypeScript ▾");
  await expect(page.locator("#code-language-menu > summary")).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator("#action-menu > summary")).toHaveText("格式转换 ▾");
  await page.goto("/zh-CN/tools/diff/");
  await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
  await expect(page.locator("#run")).toHaveText("对比");
  const left = await page.locator("#panel-input").boundingBox(), right = await page.locator("#panel-second").boundingBox(), compare = await page.locator("#run").boundingBox();
  expect(compare.x).toBeGreaterThanOrEqual(left.x + left.width);
  expect(compare.x + compare.width).toBeLessThanOrEqual(right.x);
  await page.locator("#clear").click();
  await page.locator("#sample").click();
  await expect(page.locator("#status")).toContainText("完成");
  await expect(page.locator("#output")).toHaveValue(/Version 2/);
});
test("to-do input is not saved before Enter and committed tasks show creation time", async ({ page }) => {
  await page.goto("/zh-CN/tools/todos/");
  await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
  await expect(page.locator(".todo-intro,.todo-heading")).toHaveCount(0);
  const original = await page.evaluate(() => localStorage.getItem("dev-toolbox.todos.v1"));
  await page.locator("#todo-input").fill("尚未提交");
  await page.waitForTimeout(400);
  expect(await page.evaluate(() => localStorage.getItem("dev-toolbox.todos.v1"))).toBe(original);
  await page.reload();
  await expect(page.locator("#todo-input")).toHaveValue("");
  await page.locator("#todo-input").fill("回车后保存");
  await page.locator("#todo-input").press("Enter");
  await expect(page.locator(".todo-created")).toHaveAttribute("datetime", /^\d{4}-/);
  const activeBg = await page.locator("[data-filter=all]").evaluate((n) => getComputedStyle(n).backgroundColor);
  const inactiveBg = await page.locator("[data-filter=active]").evaluate((n) => getComputedStyle(n).backgroundColor);
  expect(activeBg).not.toBe(inactiveBg);
  await page.reload();
  await expect(page.locator(".todo-text")).toHaveText("回车后保存");
  await expect(page.locator(".todo-created")).not.toHaveText("—");
  await page.locator(".todo-text").dblclick();
  await expect(page.locator(".todo-edit-input")).toBeVisible();
});
test("notepad, Markdown and to-do drafts survive a real browser restart", async ({ playwright }, info) => {
  const profile = info.outputPath("local-browser-profile");
  const options = { headless: true, channel: process.env.CI ? void 0 : "chrome", baseURL: "http://127.0.0.1:4173" };
  let context = await playwright.chromium.launchPersistentContext(profile, options);
  try {
    let page = await context.newPage();
    await page.goto("/zh-CN/tools/notepad/");
    await fillInput(page, "note-text", "浏览器重启后保留的记事");
    await expect(page.locator("#note-state")).toContainText("已本地保存");
    await page.goto("/zh-CN/tools/markdown/");
    await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
    const editor = page.locator('.code-editor[data-for="md-input"] .cm-content');
    await editor.click();
    await editor.press("ControlOrMeta+a");
    await page.keyboard.insertText("# 重启后恢复\n\nMarkdown 草稿");
    await expect(page.locator("#md-save-state")).toHaveText("已本地保存");
    await page.goto("/zh-CN/tools/todos/");
    await page.locator("#todo-input").fill("完成日报");
    await page.locator("#todo-input").press("Enter");
    await page.locator("#todo-list input[type=checkbox]").check();
    await page.locator("#todo-list [data-action=edit]").click();
    await page.locator(".todo-edit-input").fill("尚未提交的编辑");
    await page.locator("#todo-input").fill("尚未添加的新待办");
    await expect(page.locator("#todo-state")).toHaveText("已本地保存");
    await context.close();
    context = await playwright.chromium.launchPersistentContext(profile, options);
    page = await context.newPage();
    await page.goto("/tools/notepad/");
    await expect(page.locator("#note-text")).toHaveValue("浏览器重启后保留的记事");
    await page.goto("/tools/markdown/");
    await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
    await expect(page.locator("#md-filename")).toHaveCount(0);
    await expect(page.locator('.code-editor[data-for="md-input"] .cm-content')).toContainText("Markdown 草稿");
    await expect(page.locator("#md-preview h1")).toHaveText("重启后恢复");
    await page.goto("/tools/todos/");
    await expect(page.locator("#todo-input")).toHaveValue("");
    await expect(page.locator(".todo-edit-input")).toHaveCount(0);
    await expect(page.locator("#todo-list input[type=checkbox]")).toBeChecked();
    await expect(page.locator(".todo-text")).toHaveText("完成日报");
  } finally {
    await context.close();
  }
});
test("to-do tasks support filters, edits, backup round trips and safe text rendering", async ({ page }) => {
  const outbound = [];
  page.on("request", (r) => {
    if (r.method() !== "GET" || !r.url().startsWith("http://127.0.0.1:4173/")) outbound.push(r.url());
  });
  await page.goto("/zh-CN/tools/todos/");
  for (const text of ["第一项", "<img src=x onerror=alert(1)>"]) {
    await page.locator("#todo-input").fill(text);
    await page.locator("#todo-input").press("Enter");
    await expect(page.locator("#todo-input")).toHaveValue("");
    await expect(page.locator("#todo-input")).toBeFocused();
  }
  await expect(page.locator("#todo-list li")).toHaveCount(2);
  await expect(page.locator("#todo-list img")).toHaveCount(0);
  await page.locator("#todo-list li").last().locator("input[type=checkbox]").check();
  await page.locator("[data-filter=active]").click();
  await expect(page.locator("#todo-list li")).toHaveCount(1);
  await page.locator("[data-filter=done]").click();
  await expect(page.locator(".todo-text")).toHaveText("第一项");
  await page.locator("[data-action=edit]").click();
  await page.locator(".todo-edit-input").fill("已编辑");
  await page.locator(".todo-edit-input").press("Enter");
  await expect(page.locator(".todo-text")).toHaveText("已编辑");
  const downloading = page.waitForEvent("download");
  await page.locator(".todo-menu summary").click();
  await page.locator("#todo-export").click();
  const backup = await readFile(await (await downloading).path());
  expect(JSON.parse(backup).tasks).toHaveLength(2);
  page.once("dialog", (d) => d.accept());
  await page.locator(".todo-menu summary").click();
  await page.locator("#todo-clear-completed").click();
  await expect(page.locator("#todo-list li")).toHaveCount(0);
  await page.locator("[data-filter=all]").click();
  await page.locator("[data-action=delete]").click();
  await expect(page.locator("#todo-list li")).toHaveCount(0);
  page.once("dialog", (d) => d.accept());
  await page.locator("#todo-file").setInputFiles({ name: "tasks.json", mimeType: "application/json", buffer: backup });
  await expect(page.locator("#todo-list li")).toHaveCount(2);
  await page.reload();
  await expect(page.locator("#todo-list li")).toHaveCount(2);
  await page.locator("#todo-file").setInputFiles({ name: "bad.json", mimeType: "application/json", buffer: Buffer.from('{"tasks":"invalid"}') });
  await expect(page.locator("#todo-state")).toContainText("备份无效");
  await expect(page.locator("#todo-list li")).toHaveCount(2);
  await page.setViewportSize({ width: 390, height: 844 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  expect(outbound).toEqual([]);
});
test("Markdown pauses conflicting saves and storage failures retain editable to-do data", async ({ page, context }) => {
  await page.goto("/tools/markdown/");
  await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
  const other = await context.newPage();
  await other.goto("/tools/");
  await page.evaluate(() => {
    document.querySelector("#md-input").value = "# My pending text";
  });
  await other.evaluate(() => localStorage.setItem("dev-toolbox.markdown.v1", JSON.stringify({ filename: "remote.md", text: "# Other tab" })));
  await expect(page.locator(".local-draft-conflict")).toBeVisible();
  await expect(page.locator('.code-editor[data-for="md-input"] .cm-content')).toContainText("My pending text");
  await page.getByRole("button", { name: "Save this version", exact: true }).click();
  await expect(page.locator("#md-save-state")).toHaveText("Saved locally");
  await page.reload();
  await expect(page.locator("#md-preview h1")).toHaveText("My pending text");
  await page.goto("/tools/todos/");
  await page.evaluate(() => {
    Storage.prototype.setItem = () => {
      throw new DOMException("quota", "QuotaExceededError");
    };
  });
  await page.locator("#todo-input").fill("Keep this task");
  await page.locator("#todo-input").press("Enter");
  await expect(page.locator(".todo-text")).toHaveText("Keep this task");
  await expect(page.locator("#todo-state")).toContainText("Local save failed");
  const downloading = page.waitForEvent("download");
  await page.locator(".todo-menu summary").click();
  await page.locator("#todo-export").click();
  expect(JSON.parse(await readFile(await (await downloading).path(), "utf8")).tasks[0].text).toBe("Keep this task");
});
test("localized home actions and compact grouped tool navigation work on desktop and mobile", async ({ page }) => {
  const staleStyles = [];
  await page.route(/\/assets\/(?:style|tools|tools-theme|markdown)\.css(?:\?.*)?$/, (route) => {
    if (!new URL(route.request().url()).searchParams.get("v")) {
      staleStyles.push(route.request().url());
      return route.fulfill({ contentType: "text/css", body: ".md-grid{display:grid;grid-template-columns:1fr 1fr}" });
    }
    return route.continue();
  });
  await page.goto("/zh-CN/");
  await expect(page.locator(".hero-actions a")).toHaveCount(2);
  await expect(page.locator(".hero-actions .button-primary")).toHaveText("打开在线工具");
  await expect(page.locator(".hero-download-details")).toContainText("下载与校验");
  await expect(page.locator(".hero-download-details")).not.toContainText("校验和");
  for (const [prefix, summary] of [["zh-CN/", "记事本"], ["", "Notepad"]]) {
    await page.goto("/" + prefix + "tools/notepad/");
    await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
    await expect(page.locator(".tool-tabs")).toHaveCount(0);
    const picker = page.locator(".tool-picker");
    await picker.locator("summary").hover();
    await expect(picker).toHaveAttribute("open", "");
    await page.mouse.move(1e3, 700);
    await expect(picker).not.toHaveAttribute("open", "");
    await picker.locator("summary").click();
    await expect(picker.locator("summary")).toHaveText(summary);
    await expect(picker.locator(".tool-picker-groups a")).toHaveCount(15);
    await expect(picker.locator(".tool-directory-link")).toHaveAttribute("href", "/" + prefix + "tools/");
    expect(await picker.locator("summary").evaluate((n) => getComputedStyle(n).fontSize)).toBe(await page.locator(".tool-heading h1").evaluate((n) => getComputedStyle(n).fontSize));
    await expect(picker.locator("a[aria-current]")).toHaveAttribute("href", "/" + prefix + "tools/notepad/");
    await picker.locator("summary").press("Escape");
    await expect(picker).not.toHaveAttribute("open", "");
    await page.setViewportSize({ width: 390, height: 844 });
    await picker.locator("summary").click();
    const panel = await picker.locator("nav").boundingBox();
    expect(panel.x).toBeGreaterThanOrEqual(0);
    expect(panel.x + panel.width).toBeLessThanOrEqual(390);
    await picker.locator('a[href="/' + prefix + 'tools/markdown/"]').click();
    await expect(page.locator("#tool-app")).toHaveAttribute("data-tool", "markdown");
    await page.setViewportSize({ width: 1440, height: 900 });
    await expect(page.locator("#md-divider")).toBeVisible();
    const left = await page.locator("#md-source-panel").boundingBox(), right = await page.locator("#md-preview-panel").boundingBox();
    expect(right.y).toBe(left.y);
    expect(right.x).toBeGreaterThan(left.x + left.width);
    await page.locator(".tool-picker summary").click();
    await page.locator(".tool-heading h1").click();
    await expect(page.locator(".tool-picker")).not.toHaveAttribute("open", "");
    await page.locator("#tools-theme-toggle").click();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  }
  expect(staleStyles).toEqual([]);
});
test("All tools menu opens on touch and supports keyboard navigation without a back arrow", async ({ browser }) => {
  const context = await browser.newContext({ hasTouch: true, isMobile: true, viewport: { width: 390, height: 844 } });
  try {
    const page = await context.newPage();
    await page.goto("http://127.0.0.1:4173/zh-CN/tools/pdf-pages/");
    await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
    const picker = page.locator(".tool-picker"), summary = picker.locator("summary");
    await expect(summary).toHaveText("PDF 页面管理");
    await expect(page.locator(".tool-heading")).not.toContainText("←");
    await expect(page.locator(".tool-heading h1")).toHaveCSS("border-left-width", "0px");
    await summary.tap();
    await expect(picker).toHaveAttribute("open", "");
    await summary.tap();
    await expect(picker).not.toHaveAttribute("open", "");
    await summary.focus();
    await summary.press("Enter");
    await expect(picker).toHaveAttribute("open", "");
    await summary.press("Escape");
    await expect(picker).not.toHaveAttribute("open", "");
  } finally {
    await context.close();
  }
});
test("QR margins update automatically and downloaded PNG matches preview at the selected size", async ({ page }) => {
  async function border() {
    return page.locator("#preview canvas").evaluate((canvas) => {
      const { data } = canvas.getContext("2d").getImageData(0, 0, canvas.width, canvas.height);
      let left = canvas.width, top = canvas.height;
      for (let y = 0; y < canvas.height; y++) for (let x = 0; x < canvas.width; x++) {
        const i = (y * canvas.width + x) * 4;
        if (data[i] < 128 && data[i + 1] < 128 && data[i + 2] < 128) {
          left = Math.min(left, x);
          top = Math.min(top, y);
        }
      }
      return { left, top };
    });
  }
  for (const prefix of ["", "zh-CN/"]) {
    await page.goto("/" + prefix + "tools/qrcode/");
    await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
    await expect(page.locator("#run")).toHaveCount(0);
    await expect(page.locator("#copy")).toBeHidden();
    await expect(page.locator("#margin")).toHaveValue("4");
    await expect(page.locator("#preview canvas")).toHaveAttribute("width", "320");
    await page.locator("#size").selectOption("512");
    await expect(page.locator("#preview canvas")).toHaveAttribute("width", "512");
    const standard = await border();
    expect(standard.left).toBeGreaterThan(0);
    expect(standard.left).toBe(standard.top);
    await page.locator("#margin").selectOption("0");
    await expect(page.locator("#preview canvas")).toHaveAttribute("width", "512");
    expect(await border()).toEqual({ left: 0, top: 0 });
    await page.locator("#margin").selectOption("12");
    await expect(page.locator("#preview canvas")).toHaveAttribute("width", "512");
    const wide = await border();
    expect(wide.left).toBeGreaterThan(standard.left);
    expect(wide.top).toBe(wide.left);
    await expect(page.locator("#logo-chip")).toBeHidden();
    await page.locator("#logo").setInputFiles({ name: "logo.png", mimeType: "image/png", buffer: await readFile("static/logo.png") });
    await expect(page.locator("#logo-chip")).toBeVisible();
    await page.locator("#margin").selectOption("8");
    await expect(page.locator("#preview canvas")).toHaveAttribute("width", "512");
    expect((await border()).left).toBeGreaterThan(standard.left);
    const downloading = page.waitForEvent("download");
    await page.locator("#download").click();
    const png = await readFile(await (await downloading).path());
    expect(png.readUInt32BE(16)).toBe(512);
    expect(png.readUInt32BE(20)).toBe(512);
    const matches = await page.evaluate(async (bytes) => {
      const preview = document.querySelector("#preview canvas");
      const image = await createImageBitmap(new Blob([new Uint8Array(bytes)], { type: "image/png" }));
      const copy = document.createElement("canvas");
      copy.width = image.width;
      copy.height = image.height;
      copy.getContext("2d").drawImage(image, 0, 0);
      image.close();
      const digest = async (canvas) => Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", canvas.getContext("2d").getImageData(0, 0, canvas.width, canvas.height).data))).join(",");
      return await digest(preview) === await digest(copy);
    }, Array.from(png));
    expect(matches).toBe(true);
    await page.setViewportSize({ width: 390, height: 844 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    await page.setViewportSize({ width: 1280, height: 900 });
  }
});
test("JSON updates automatically after edits and operation changes, and cancels pending results on clear", async ({ page }) => {
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "clipboard", { value: { writeText: async (text) => {
      window.jsonCopied = text;
    } } });
  });
  for (const prefix of ["", "zh-CN/"]) {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto("/" + prefix + "tools/json/");
    await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
    await expect(page.locator("#run")).toHaveCount(0);
    await expect(page.locator("#status")).toContainText(/Done|完成/);
    await fillInput(page, "input", '{"count":1}');
    await expect(page.locator("#output")).toHaveValue('{\n  "count": 1\n}');
    await page.locator("#code-language").selectOption("typescript");
    await expect(page.locator("#output")).toHaveValue(/"count": number/);
    await fillInput(page, "input", '{"title":"Live"}');
    await expect(page.locator("#output")).toHaveValue(/"title": string/);
    await page.locator("#action").selectOption("format");
    await expect(page.locator("#output")).toHaveValue('{\n  "title": "Live"\n}');
    await page.locator('[data-view="tree"]').click();
    await fillInput(page, "input", '{"updated":42}');
    await expect(page.locator("#preview")).toContainText("updated: 42");
    await fillInput(page, "input", "{bad");
    await expect(page.locator("#status")).toHaveClass(/tool-error/);
    await expect(page.locator("#output")).toHaveValue("");
    await expect(page.locator("#copy")).toBeDisabled();
    await expect(page.locator("#download")).toBeDisabled();
    await fillInput(page, "input", '{"pending":true}');
    await page.locator("#clear").click();
    await page.waitForTimeout(350);
    await expect(page.locator("#output")).toHaveValue("");
    await expect(page.locator("#preview")).toBeEmpty();
    await expect(page.locator("#status")).toHaveText(/Cleared|已清空/);
    await fillInput(page, "input", '{"restored":true}');
    await expect(page.locator("#preview")).toContainText("restored: true");
    await page.setViewportSize({ width: 390, height: 844 });
    await fillInput(page, "input", '{"mobile":true}');
    await expect(page.locator("#preview")).toContainText("mobile: true");
    await expect(page.locator("#panel-input")).toBeVisible();
    await page.locator('.workspace-tabs [aria-controls="panel-output"]').click();
    await expect(page.locator("#panel-output")).toBeVisible();
  }
  expect(errors).toEqual([]);
});
test("Markdown divider resizes panels and preview-only mode preserves source and split width", async ({ page }) => {
  for (const prefix of ["", "zh-CN/"]) {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("/" + prefix + "tools/markdown/");
    await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
    const divider = page.locator("#md-divider"), left = page.locator("#md-source-panel"), right = page.locator("#md-preview-panel");
    const box = await divider.boundingBox(), grid = await page.locator(".md-grid").boundingBox();
    await page.mouse.move(box.x + box.width / 2, box.y + 80);
    await page.mouse.down();
    await page.mouse.move(grid.x + grid.width * 0.65, box.y + 80, { steps: 6 });
    await page.mouse.up();
    expect(Number(await divider.getAttribute("aria-valuenow"))).toBeGreaterThan(60);
    const width = (await left.boundingBox()).width;
    await page.locator("#md-preview-toggle").click();
    await expect(left).toBeHidden();
    await expect(divider).toBeHidden();
    await expect(right).toBeVisible();
    await expect(page.locator("#md-preview-toggle")).toHaveAttribute("aria-pressed", "true");
    expect((await right.boundingBox()).width).toBeGreaterThan(grid.width - 2);
    await expect(page.locator("#md-preview h1")).not.toBeEmpty();
    await page.locator("#tools-theme-toggle").click();
    await page.locator("#md-preview-toggle").click();
    await expect(left).toBeVisible();
    expect(Math.abs((await left.boundingBox()).width - width)).toBeLessThan(2);
    await divider.focus();
    await divider.press("Home");
    await expect(divider).toHaveAttribute("aria-valuenow", "25");
    await divider.press("End");
    await expect(divider).toHaveAttribute("aria-valuenow", "75");
    await divider.press("ArrowLeft");
    await expect(divider).toHaveAttribute("aria-valuenow", "73");
    await divider.dblclick();
    await expect(divider).toHaveAttribute("aria-valuenow", "50");
    const editor = page.locator('.code-editor[data-for="md-input"] .cm-content');
    await editor.click();
    await editor.press("ControlOrMeta+a");
    await page.keyboard.insertText("# Preserved\n\nKeep my source.");
    await page.locator("#md-preview-toggle").click();
    await expect(page.locator("#md-preview h1")).toHaveText("Preserved");
    const downloading = page.waitForEvent("download");
    await page.locator("#md-download").click();
    expect(await readFile(await (await downloading).path(), "utf8")).toBe("# Preserved\n\nKeep my source.");
    await page.setViewportSize({ width: 390, height: 844 });
    await expect(right).toBeVisible();
    await page.locator("#md-tab-edit").click();
    await expect(editor).toContainText("Keep my source.");
    await expect(right).toBeHidden();
    await page.setViewportSize({ width: 1440, height: 900 });
    await expect(left).toBeVisible();
    await expect(right).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  }
});
test("Markdown edits and previews locally, imports UTF-8, copies source and downloads Markdown in both languages", async ({ page }) => {
  const requests = [], errors = [];
  page.on("request", (r) => {
    if (r.method() !== "GET" || !r.url().startsWith("http://127.0.0.1:4173/")) requests.push(r.url());
  });
  page.on("pageerror", (e) => errors.push(e.message));
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "clipboard", { value: { writeText: async (text) => {
      window.copiedMarkdown = text;
    } } });
  });
  const source = '# 工作记录\n\n**完成**与*计划*\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n```js\nconsole.log("hello");\n```\n';
  for (const prefix of ["", "zh-CN/"]) {
    await page.goto("/" + prefix + "tools/markdown/");
    await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
    const editor = page.locator('.code-editor[data-for="md-input"] .cm-content');
    await editor.click();
    await editor.press("ControlOrMeta+a");
    await page.keyboard.insertText(source);
    await expect(page.locator("#md-preview h1")).toHaveText("工作记录");
    await expect(page.locator("#md-preview strong")).toHaveText("完成");
    await expect(page.locator("#md-preview table")).toHaveCount(1);
    await expect(page.locator("#md-preview pre code")).toContainText("console.log");
    const left = await page.locator("#md-source-panel").boundingBox(), right = await page.locator("#md-preview-panel").boundingBox();
    expect(right.x).toBeGreaterThan(left.x + left.width);
    await page.locator("#tools-theme-toggle").click();
    await expect(editor).toContainText("工作记录");
    await page.locator("#md-copy").click();
    expect(await page.evaluate(() => window.copiedMarkdown)).toBe(source);
    const download = page.waitForEvent("download");
    await editor.press("ControlOrMeta+s");
    const file = await download;
    expect(file.suggestedFilename()).toBe("document.md");
    expect(await readFile(await file.path(), "utf8")).toBe(source);
    page.once("dialog", (dialog) => dialog.accept());
    await page.locator("#md-file").setInputFiles({ name: "imported.md", mimeType: "text/markdown", buffer: Buffer.from("# Imported 中文\n\n- item") });
    await expect(page.locator("#md-preview h1")).toHaveText("Imported 中文");
    await expect(page.locator("#md-filename")).toHaveCount(0);
    await page.locator("#md-file").setInputFiles({ name: "invalid.md", mimeType: "text/plain", buffer: Buffer.from([255, 254, 255]) });
    await expect(page.locator("#md-status")).toContainText("UTF-8");
    await expect(editor).toContainText("Imported 中文");
    page.once("dialog", (dialog) => dialog.dismiss());
    await page.locator("#md-clear").click();
    await expect(editor).toContainText("Imported 中文");
    page.once("dialog", (dialog) => dialog.accept());
    await page.locator("#md-clear").click();
    await expect(page.locator("#md-preview")).toBeEmpty();
  }
  expect(requests).toEqual([]);
  expect(errors).toEqual([]);
});
test("Markdown blocks active HTML and image requests, rejects large imports and supports mobile preview", async ({ page }) => {
  await page.goto("/zh-CN/tools/markdown/");
  await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
  const editor = page.locator('.code-editor[data-for="md-input"] .cm-content');
  const outbound = [];
  page.on("request", (r) => {
    if (!r.url().startsWith("http://127.0.0.1:4173/")) outbound.push(r.url());
  });
  await editor.click();
  await editor.press("ControlOrMeta+a");
  await page.keyboard.insertText('# Safe\n\n<script>window.markdownXss=true<\/script>\n\n<img src="https://example.com/track" onerror="window.markdownXss=true">\n\n![外部图片](https://example.com/picture.png)\n\n[bad](javascript:alert(1))');
  await expect(page.locator("#md-preview h1")).toHaveText("Safe");
  await expect(page.locator("#md-preview .md-image")).toHaveText("[外部图片]");
  await expect(page.locator("#md-preview script,#md-preview img,#md-preview iframe")).toHaveCount(0);
  expect(await page.evaluate(() => window.markdownXss)).toBeUndefined();
  expect(outbound).toEqual([]);
  await page.locator("#md-file").setInputFiles({ name: "large.md", mimeType: "text/markdown", buffer: Buffer.alloc(1024 * 1024 + 1, 65) });
  await expect(page.locator("#md-status")).toContainText("1 MiB");
  await expect(editor).toContainText("Safe");
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(page.locator("#md-source-panel")).toBeVisible();
  await expect(page.locator("#md-preview-panel")).toBeHidden();
  await page.locator("#md-tab-preview").click();
  await expect(page.locator("#md-preview-panel")).toBeVisible();
  await expect(page.locator("#md-source-panel")).toBeHidden();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.locator("#md-tab-edit").click();
  await expect(editor).toContainText("Safe");
});
test("tools theme defaults to light, persists across tools and languages, and leaves marketing pages unchanged", async ({ page }) => {
  await page.emulateMedia({ colorScheme: "dark" });
  await page.goto("/zh-CN/tools/");
  await expect(page.locator("html")).toHaveAttribute("data-tools-theme", "light");
  await page.locator("#tools-theme-toggle").click();
  await expect(page.locator("html")).toHaveAttribute("data-tools-theme", "dark");
  await expect(page.locator("#tools-theme-toggle")).toHaveAttribute("aria-pressed", "true");
  await page.locator('.tool-card[href="/zh-CN/tools/json/"]').click();
  await fillInput(page, "input", '{"theme":"keep me"}');
  const input = page.locator('.code-editor[data-for="input"] .cm-content');
  await page.locator("#tools-theme-toggle").click();
  await expect(input).toContainText('"keep me"');
  await expect(page.locator(".cm-editor").first()).toHaveCSS("color", "rgb(36, 59, 45)");
  await page.locator("#tools-theme-toggle").click();
  await expect(page.locator(".cm-editor").first()).toHaveCSS("color", "rgb(224, 232, 227)");
  await expect(input).toContainText('"keep me"');
  await input.press("ControlOrMeta+z");
  await expect(input).not.toContainText('"keep me"');
  await input.press(process.platform === "darwin" ? "Meta+Shift+z" : "Control+y");
  await expect(input).toContainText('"keep me"');
  await page.goto("/tools/notepad/");
  await expect(page.locator("html")).toHaveAttribute("data-tools-theme", "dark");
  await fillInput(page, "note-text", "Keep this note while switching themes");
  await page.locator("#tools-theme-toggle").click();
  await expect(page.locator("#note-text")).toHaveValue("Keep this note while switching themes");
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-tools-theme", "light");
  await page.locator("#tools-theme-toggle").click();
  for (const route of ["/", "/zh-CN/", "/download/", "/zh-CN/changelog/"]) {
    await page.goto(route);
    expect(await page.locator("html").getAttribute("data-tools-theme")).toBeNull();
    await expect(page.locator("#tools-theme-toggle")).toHaveCount(0);
    await expect(page.locator('script[src*="theme.js"]')).toHaveCount(0);
    await expect(page.locator('meta[name="color-scheme"]')).toHaveAttribute("content", "light");
  }
  await page.goto("/zh-CN/tools/pdf-merge/");
  await expect(page.locator("html")).toHaveAttribute("data-tools-theme", "dark");
  for (const width of [390, 800, 1024]) {
    await page.setViewportSize({ width, height: 844 });
    await expect(page.locator("#tools-theme-toggle")).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  }
});
test("theme switching works when local storage is unavailable and updates other tabs", async ({ page, context }) => {
  await page.goto("/tools/");
  const other = await context.newPage();
  await other.goto("/zh-CN/tools/notepad/");
  await page.locator("#tools-theme-toggle").click();
  await expect(other.locator("html")).toHaveAttribute("data-tools-theme", "dark");
  await context.addInitScript(() => {
    Storage.prototype.getItem = () => {
      throw new DOMException("Blocked", "SecurityError");
    };
    Storage.prototype.setItem = () => {
      throw new DOMException("Blocked", "SecurityError");
    };
  });
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-tools-theme", "light");
  await page.locator("#tools-theme-toggle").click();
  await expect(page.locator("html")).toHaveAttribute("data-tools-theme", "dark");
  await page.locator("#tools-theme-toggle").click();
  await expect(page.locator("html")).toHaveAttribute("data-tools-theme", "light");
});
test("notepad saves locally, restores across languages, imports and downloads UTF-8 text", async ({ page }) => {
  const requests = [];
  page.on("request", (r) => {
    if (r.method() !== "GET" || !r.url().startsWith("http://127.0.0.1:4173/")) requests.push(r.url());
  });
  await page.goto("/zh-CN/tools/notepad/");
  await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
  await expect(page.locator("#note-copy")).toBeDisabled();
  await expect(page.locator("#note-download")).toBeDisabled();
  await expect(page.locator("#note-clear")).toBeDisabled();
  await expect(page.locator(".notepad-editor .cm-lineNumbers")).toBeVisible();
  await page.locator("#note-line-numbers").uncheck();
  await expect(page.locator(".notepad-editor .cm-lineNumbers")).toHaveCount(0);
  await page.locator("#note-line-numbers").check();
  await expect(page.locator(".notepad-editor .cm-lineNumbers")).toBeVisible();
  await fillInput(page, "note-text", "今天的记录 🌍\n第二行");
  await expect(page.locator("#note-state")).toContainText("已本地保存");
  await expect(page.locator("#note-stats")).toContainText("2 行");
  await expect(page.locator("#note-cursor")).toContainText("行 2");
  await page.locator("#note-find").click();
  await expect(page.locator('.notepad-editor .cm-search input[name="search"]')).toBeVisible();
  await page.locator(".notepad-editor .cm-search").press("Escape");
  await page.locator("#note-mono").check();
  await expect(page.locator("#tool-app")).toHaveClass(/notepad-mono/);
  await page.reload();
  await expect(page.locator("#note-text")).toHaveValue("今天的记录 🌍\n第二行");
  await expect(page.locator("#note-title")).toHaveCount(0);
  await expect(page.locator("#tool-app")).toHaveClass(/notepad-mono/);
  await page.locator("#note-add-tab").click();
  await expect(page.locator(".notepad-tab")).toHaveCount(2);
  await fillInput(page, "note-text", "b\na\na\n");
  await page.locator("#note-organize summary").click();
  await page.locator("#note-dedupe-lines").click();
  await page.locator("#note-organize summary").click();
  await page.locator("#note-remove-blank").click();
  await page.locator("#note-organize summary").click();
  await page.locator("#note-sort-lines").click();
  await expect(page.locator("#note-text")).toHaveValue("a\nb");
  await expect(page.locator("#note-state")).toContainText("已本地保存");
  page.once("dialog", (d) => d.accept());
  await page.locator(".notepad-tab.active .notepad-tab-close").click();
  await expect(page.locator(".notepad-tab")).toHaveCount(1);
  await expect(page.locator("#note-text")).toHaveValue("今天的记录 🌍\n第二行");
  await page.goto("/tools/notepad/");
  await expect(page.locator("#note-text")).toHaveValue("今天的记录 🌍\n第二行");
  const download = page.waitForEvent("download");
  await page.locator('.code-editor[data-for="note-text"] .cm-content').press("ControlOrMeta+s");
  const file = await download;
  expect(file.suggestedFilename()).toBe("note.txt");
  expect(await readFile(await file.path(), "utf8")).toBe("今天的记录 🌍\n第二行");
  page.once("dialog", (d) => d.accept());
  await page.locator("#note-file").setInputFiles({ name: "imported.txt", mimeType: "text/plain", buffer: Buffer.from("Imported 中文\nnew line") });
  await expect(page.locator("#note-title")).toHaveCount(0);
  await expect(page.locator("#note-text")).toHaveValue("Imported 中文\nnew line");
  await page.locator("#note-wrap").uncheck();
  await expect(page.locator("#note-text")).toHaveAttribute("wrap", "off");
  page.once("dialog", (d) => d.dismiss());
  await page.locator("#note-clear").click();
  await expect(page.locator("#note-text")).toHaveValue("Imported 中文\nnew line");
  page.once("dialog", (d) => d.accept());
  await page.locator("#note-clear").click();
  await page.reload();
  await expect(page.locator("#note-text")).toHaveValue("");
  expect(await page.evaluate(() => localStorage.getItem("dev-toolbox.notepad.v1"))).toBeNull();
  expect(requests).toEqual([]);
  await page.setViewportSize({ width: 390, height: 844 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});
test("notepad keeps text usable on storage failure and handles simultaneous tabs", async ({ page, context }) => {
  await page.goto("/tools/notepad/");
  await fillInput(page, "note-text", "First draft");
  await expect(page.locator("#note-state")).toContainText("Saved locally");
  const other = await context.newPage();
  await other.goto("/tools/notepad/");
  await expect(other.locator("#note-text")).toHaveValue("First draft");
  await fillInput(other, "note-text", "From another tab");
  await expect(other.locator("#note-state")).toContainText("Saved locally");
  await expect(page.locator("#note-text")).toHaveValue("From another tab");
  await page.evaluate(() => {
    Storage.prototype.setItem = () => {
      throw new DOMException("quota", "QuotaExceededError");
    };
  });
  await fillInput(page, "note-text", "Still editable");
  await expect(page.locator("#note-state")).toContainText("Local save failed");
  await expect(page.locator("#note-text")).toHaveValue("Still editable");
  const download = page.waitForEvent("download");
  await page.locator("#note-download").click();
  expect(await readFile(await (await download).path(), "utf8")).toBe("Still editable");
  await page.locator("#note-file").setInputFiles({ name: "invalid.txt", mimeType: "text/plain", buffer: Buffer.from([255, 254, 0, 255]) });
  await expect(page.locator("#note-state")).toContainText("UTF-8");
  await expect(page.locator("#note-text")).toHaveValue("Still editable");
});
async function fillInput(page, id, value) {
  await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
  const tab = page.locator('.workspace-tabs [aria-controls="panel-input"]');
  if (await tab.isVisible()) await tab.click();
  const editor = page.locator(`.code-editor[data-for="${id}"] .cm-content`);
  if (await editor.count()) {
    await editor.click();
    await editor.press("ControlOrMeta+a");
    await page.keyboard.insertText(value);
  } else await page.locator("#" + id).fill(value);
}
test("all nine tools execute in workers under site CSP, both languages", async ({ page }) => {
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => {
    if (m.type() === "error" && /Content Security Policy|Refused to/i.test(m.text())) errors.push(m.text());
  });
  const outbound = [];
  page.on("request", (r) => {
    if (r.method() !== "GET" || !r.url().startsWith("http://127.0.0.1:4173/")) outbound.push(r.url());
  });
  for (const lang of ["", "zh-CN/"]) for (const tool of ["json", "encoding", "jwt", "uuid", "timestamp", "regex", "diff", "convert", "qrcode"]) {
    await page.goto("/" + lang + "tools/" + tool + "/");
    if (tool === "regex" || tool === "diff") await page.locator("#run").click();
    await expect(page.locator("#status")).toContainText(/Done|完成/);
    if (tool === "qrcode") await expect(page.locator("canvas")).toHaveCount(1);
    else expect(await page.locator("#output").inputValue()).not.toBe("");
  }
  expect(errors).toEqual([]);
  expect(outbound).toEqual([]);
});
test("JSON tree, conversions, error feedback, file hashing and clearing secrets", async ({ page }) => {
  await page.goto("/zh-CN/tools/json/");
  await page.locator('[data-view="tree"]').click();
  await expect(page.locator("#preview details")).not.toHaveCount(0);
  await fillInput(page, "input", '{"hello":"你好"}');
  await page.locator("#action").selectOption("toml");
  await expect(page.locator("#output")).toHaveValue(/hello = "你好"/);
  await fillInput(page, "input", "{bad");
  await expect(page.locator("#status")).toHaveClass(/tool-error/);
  await expect(page.locator("#output")).toHaveValue("");
  await page.goto("/zh-CN/tools/encoding/");
  await page.locator("#file").setInputFiles({ name: "sample.txt", mimeType: "text/plain", buffer: Buffer.from("abc") });
  await expect(page.locator("#output")).toHaveValue("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
  await page.locator("#action").selectOption("hmac");
  await page.locator("#param").fill("secret");
  await page.locator("#clear").click();
  await expect(page.locator("#param")).toHaveValue("");
  await expect(page.locator("#output")).toHaveValue("");
});
test("regex timeout leaves the page usable and stale results do not reappear", async ({ page }) => {
  await page.addInitScript(() => {
    const NativeWorker = window.Worker;
    let stall = true;
    window.Worker = class extends NativeWorker {
      constructor(url, options) {
        super(url, options);
        this.stalled = stall && String(url).includes("/assets/tools/worker.js");
        if (this.stalled) stall = false;
      }
      postMessage(...args) {
        if (!this.stalled) super.postMessage(...args);
      }
    };
  });
  await page.goto("/tools/regex/");
  await page.locator("#param").fill("(a+)+$");
  await fillInput(page, "input", "a".repeat(100) + "!");
  await page.locator("#run").click();
  await expect(page.locator("#status")).toContainText("Timed out", { timeout: 15e3 });
  await page.locator("#clear").click();
  await page.locator("#param").fill("a");
  await fillInput(page, "input", "a");
  await page.locator("#run").click();
  await expect(page.locator("#status")).toContainText("Done");
});
test("desktop and mobile layouts fit; QR PNG is downloadable", async ({ page }) => {
  for (const width of [1280, 390]) {
    await page.setViewportSize({ width, height: 900 });
    for (const route of ["tools/", "tools/json/", "tools/encoding/", "tools/qrcode/"]) {
      await page.goto("/zh-CN/" + route);
      if (route !== "tools/") {
        await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
        await expect(page.locator(".tool-heading .heading-actions")).toBeVisible();
      }
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
      if (route !== "tools/") {
        const shell = await page.locator(".tool-shell").boundingBox();
        expect(shell.width).toBe(width);
        const buttons = await page.locator(".tool-buttons").boundingBox();
        const input = await page.locator("#panel-input").boundingBox();
        expect(buttons.y + buttons.height).toBeLessThanOrEqual(input.y);
      } else {
        const cards = await page.locator(".tool-cards").first().boundingBox();
        const header = await page.locator(".header-inner").boundingBox();
        expect(cards.width).toBe(header.width);
        expect(cards.x).toBe(header.x);
      }
    }
  }
  await expect(page.locator("canvas")).toHaveCount(1);
  await page.locator('.workspace-tabs [aria-controls="panel-output"]').click();
  const download = page.waitForEvent("download");
  await page.locator("#download").click();
  expect((await download).suggestedFilename()).toBe("dev-toolbox-qr.png");
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto("/zh-CN/tools/json/");
  await expect(page.locator("#status")).toContainText("完成");
  await page.screenshot({ path: path.resolve(`../runtime/${(/* @__PURE__ */ new Date()).toISOString().slice(0, 10).replaceAll("-", "")}/web-tools-desktop.png`), fullPage: true });
  await page.setViewportSize({ width: 390, height: 844 });
  await page.screenshot({ path: path.resolve(`../runtime/${(/* @__PURE__ */ new Date()).toISOString().slice(0, 10).replaceAll("-", "")}/web-tools-mobile.png`), fullPage: true });
});
test("editor search, quick actions, splitter and mobile panel switching", async ({ page }) => {
  await page.goto("/tools/json/");
  await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
  await fillInput(page, "input", '{"b":2,"a":1}');
  await page.locator('[data-action="sort"]').click();
  await expect(page.locator("#output")).toHaveValue('{\n  "a": 1,\n  "b": 2\n}');
  await expect(page.locator('[data-for="input"] .cm-lineNumbers')).toBeVisible();
  await page.locator("#panel-input").getByRole("button", { name: "Find", exact: true }).click();
  await expect(page.locator('#panel-input .cm-search input[name="search"]')).toBeVisible();
  const divider = page.getByRole("separator");
  await divider.focus();
  await divider.press("ArrowRight");
  await expect(divider).toHaveAttribute("aria-valuenow", "55");
  await page.locator('[data-view="tree"]').click();
  await expect(page.locator("#preview details")).not.toHaveCount(0);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.getByRole("tab", { name: "Result", exact: true }).click();
  await expect(page.locator("#panel-input")).toBeHidden();
  await expect(page.locator("#panel-output")).toBeVisible();
  await page.getByRole("tab", { name: "Input", exact: true }).click();
  await expect(page.locator("#panel-input")).toBeVisible();
  await fillInput(page, "input", "{bad");
  await expect(page.locator("#goto-error")).toBeVisible();
  await page.locator("#goto-error").click();
  await expect(page.locator('[data-for="input"] .cm-content')).toBeFocused();
});
test("specialized views, per-value copies and source diff highlights", async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "clipboard", { value: { writeText: async (text) => {
      window.lastCopied = text;
    } } });
  });
  await page.goto("/tools/uuid/");
  await expect(page.locator("#preview .value-row")).toHaveCount(10);
  await page.locator("#preview .value-row").first().getByRole("button", { name: "Copy", exact: true }).click();
  expect(await page.evaluate(() => window.lastCopied)).toMatch(/^[a-f0-9-]{36}$/);
  for (const tool of ["jwt", "timestamp", "convert"]) {
    await page.goto("/tools/" + tool + "/");
    await expect(page.locator("#status")).toContainText("Done");
    await expect(page.locator("#preview .result-card").first()).toBeVisible();
  }
  await page.locator("#action").selectOption("color");
  await expect(page.locator("#base")).toBeHidden();
  await expect(page.locator("#preview input[type=color]")).toBeVisible();
  await page.goto("/tools/regex/");
  await page.locator("#run").click();
  await expect(page.locator(".matches-table tbody tr")).toHaveCount(2);
  await expect(page.locator('[data-for="input"] .regex-hit')).toHaveCount(2);
  await page.goto("/tools/diff/");
  await page.locator("#run").click();
  await expect(page.locator("#status")).toContainText("Done");
  await expect(page.locator('[data-for="input"] .diff-removed')).not.toHaveCount(0);
  await expect(page.locator('[data-for="second"] .diff-added')).not.toHaveCount(0);
  const left = await page.locator("#panel-input").boundingBox(), right = await page.locator("#panel-second").boundingBox();
  expect(right.x).toBeGreaterThan(left.x + left.width);
});
async function documentFixture(widths) {
  const pdf = await PDFDocument.create();
  widths.forEach((w, i) => pdf.addPage([w, 400]).drawText("Document page " + (i + 1), { x: 20, y: 300 }));
  return Buffer.from(await pdf.save());
}
async function downloadDocument(page) {
  const event = page.waitForEvent("download");
  await page.locator("#doc-download").click();
  const file = await event;
  return { name: file.suggestedFilename(), bytes: new Uint8Array(await readFile(await file.path())) };
}
test("PDF merge works in both languages with local thumbnails and preserves selected file order", async ({ page }) => {
  const errors = [], outbound = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("request", (r) => {
    if (!r.url().startsWith("blob:") && (r.method() !== "GET" || !r.url().startsWith("http://127.0.0.1:4173/"))) outbound.push(r.url());
  });
  page.on("console", (m) => {
    if (m.type() === "error" && /Content Security Policy|Refused to/i.test(m.text())) errors.push(m.text());
  });
  for (const locale of ["", "zh-CN/"]) {
    await page.goto("/" + locale + "tools/pdf-merge/");
    await expect(page.locator("#tool-app")).toHaveAttribute("data-ready", "true");
    await expect(page.locator("#tool-app")).toHaveAttribute("data-state", "empty");
    await expect(page.locator(".document-hero")).toBeVisible();
    await expect(page.locator(".document-steps span").nth(0)).toHaveClass(/active/);
    await page.locator("#doc-files").setInputFiles([{ name: "first.pdf", mimeType: "application/pdf", buffer: await documentFixture([201, 202]) }, { name: "second.pdf", mimeType: "application/pdf", buffer: await documentFixture([301]) }]);
    await expect(page.locator("#tool-app")).toHaveAttribute("data-state", "loaded");
    await expect(page.locator(".document-steps span").nth(1)).toHaveClass(/active/);
    await expect(page.locator("[data-merge-file]")).toHaveCount(2);
    await expect(page.locator(".merge-file-info").first()).toContainText(/B|KB/);
    await expect(page.locator("#doc-export")).toBeEnabled();
    await expect(page.locator("#doc-cards canvas, #doc-cards .preview-failed").first()).toBeVisible();
    if (await page.locator("#doc-cards .preview-failed").count()) throw Error(await page.locator("#doc-cards .preview-failed").first().getAttribute("title"));
    await expect(page.locator("#doc-cards canvas").first()).toBeVisible();
    await page.locator("[data-merge-file]").first().getByRole("button", { name: /Zoom preview|放大预览/ }).click();
    await expect(page.locator("#doc-lightbox")).toBeVisible();
    await expect(page.locator("#doc-lightbox canvas")).toBeVisible();
    await page.locator("#doc-lightbox-close").click();
    await expect(page.locator("#doc-lightbox")).toBeHidden();
    await page.locator("[data-merge-file]").first().getByRole("button", { name: /Move PDF later|PDF 后移/ }).click();
    const autoDownload = page.waitForEvent("download");
    await page.locator("#doc-export").click();
    const firstDownload = await autoDownload;
    expect(firstDownload.suggestedFilename()).toBe("merged.pdf");
    await expect(page.locator("#doc-download")).toBeEnabled();
    await expect(page.locator(".document-steps span").nth(2)).toHaveClass(/active/);
    const result = await downloadDocument(page);
    expect(result.name).toBe("merged.pdf");
    const pdf = await PDFDocument.load(result.bytes);
    expect(pdf.getPages().map((p) => p.getWidth())).toEqual([301, 201, 202]);
  }
  expect(errors).toEqual([]);
  expect(outbound).toEqual([]);
});
test("merge file cards support drag reorder, deletion, touch controls and real progress", async ({ page }) => {
  await page.goto("/tools/pdf-merge/");
  await page.locator("#doc-files").setInputFiles([
    { name: "a.pdf", mimeType: "application/pdf", buffer: await documentFixture([201, 202]) },
    { name: "b.pdf", mimeType: "application/pdf", buffer: await documentFixture([301]) },
    { name: "c.pdf", mimeType: "application/pdf", buffer: await documentFixture([401]) }
  ]);
  await expect(page.locator("[data-merge-file]")).toHaveCount(3);
  await expect(page.locator("#doc-export")).toBeEnabled();
  await page.locator("#doc-sort-desc").click();
  await expect(page.locator(".merge-file-name")).toHaveText(["c.pdf", "b.pdf", "a.pdf"]);
  await page.locator("#doc-sort-asc").click();
  await expect(page.locator(".merge-file-name")).toHaveText(["a.pdf", "b.pdf", "c.pdf"]);
  await page.locator("[data-merge-file]").first().dragTo(page.locator("[data-merge-file]").last());
  await expect(page.locator(".merge-file-name")).toHaveText(["b.pdf", "c.pdf", "a.pdf"]);
  await page.locator("[data-merge-file]").first().getByRole("button", { name: "Remove PDF", exact: true }).click();
  await expect(page.locator(".merge-file-name")).toHaveText(["c.pdf", "a.pdf"]);
  await page.evaluate(() => {
    window.mergeProgress = [];
    const progress = document.querySelector("#doc-progress");
    new MutationObserver(() => window.mergeProgress.push(progress.hasAttribute("value") ? progress.value : null)).observe(progress, { attributes: true, attributeFilter: ["value"] });
  });
  await page.locator("#doc-export").click();
  await expect(page.locator("#doc-download")).toBeEnabled();
  await expect(page.locator("#doc-progress")).toHaveAttribute("value", "100");
  const values = await page.evaluate(() => window.mergeProgress);
  expect(values).toContain(null);
  expect(values.some((p) => p > 0 && p < 100)).toBe(true);
  const out = await PDFDocument.load((await downloadDocument(page)).bytes);
  expect(out.getPages().map((p) => p.getWidth())).toEqual([401, 201, 202]);
  await page.setViewportSize({ width: 390, height: 844 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.locator("[data-merge-file]").last().getByRole("button", { name: "Move PDF earlier", exact: true }).click();
  await expect(page.locator(".merge-file-name")).toHaveText(["a.pdf", "c.pdf"]);
  await expect(page.locator("#doc-download")).toBeDisabled();
  await expect(page.locator("#doc-progress-box")).toBeHidden();
  await expect(page.locator("#doc-status")).toContainText("Export again");
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 1 });
  const grip = page.locator(".merge-drag-grip").first();
  await grip.scrollIntoViewIfNeeded();
  const start = await grip.boundingBox(), target = await page.locator("[data-merge-file]").last().boundingBox();
  await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x: start.x + start.width / 2, y: start.y + start.height / 2 }] });
  await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: target.x + target.width / 2, y: start.y + start.height / 2 }] });
  await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
  await expect(page.locator(".merge-file-name")).toHaveText(["c.pdf", "a.pdf"]);
  await cdp.detach();
  await page.screenshot({ path: path.resolve(`../runtime/${(/* @__PURE__ */ new Date()).toISOString().slice(0, 10).replaceAll("-", "")}/merge-cards-mobile.png`), fullPage: true });
  await page.setViewportSize({ width: 1440, height: 1e3 });
  await page.screenshot({ path: path.resolve(`../runtime/${(/* @__PURE__ */ new Date()).toISOString().slice(0, 10).replaceAll("-", "")}/merge-cards-desktop.png`), fullPage: true });
});
test("clearing document jobs prevents late file results and rejects invalid PDFs", async ({ page }) => {
  await page.goto("/tools/pdf-merge/");
  await page.locator("#doc-files").setInputFiles({ name: "pending.pdf", mimeType: "application/pdf", buffer: await documentFixture([201, 202, 203]) });
  await expect(page.locator("[data-merge-file]")).toHaveCount(1);
  await page.locator("#doc-clear").click();
  await expect(page.locator("#tool-app")).toHaveAttribute("data-state", "empty");
  await expect(page.locator("[data-merge-file]")).toHaveCount(0);
  await expect(page.locator("#doc-export")).toBeDisabled();
  await expect(page.locator("#doc-status")).toContainText("Cleared");
  await page.locator("#doc-files").setInputFiles({ name: "invalid.pdf", mimeType: "application/pdf", buffer: Buffer.from("invalid PDF") });
  await expect(page.locator("#doc-status")).toHaveClass("error");
  await expect(page.locator(".document-hero-status")).toHaveClass(/error/);
  await expect(page.locator("[data-merge-file]")).toHaveCount(0);
});
test("PDF page manager extracts, orders, rotates, deletes and splits actual output PDFs", async ({ page }) => {
  await page.goto("/tools/pdf-pages/");
  await page.locator("#doc-files").setInputFiles({ name: "pages.pdf", mimeType: "application/pdf", buffer: await documentFixture([201, 202, 203]) });
  await expect(page.locator("[data-page]")).toHaveCount(3);
  await page.locator('[data-page="2"] .document-thumb').click();
  await expect(page.locator('[data-page="2"]')).toHaveClass(/unselected/);
  await page.locator("#doc-undo").click();
  await expect(page.locator('[data-page="2"]')).toHaveClass(/selected/);
  await page.locator("#doc-range").fill("3,1");
  await page.locator("#doc-apply-range").click();
  await page.locator('[data-page="3"]').getByRole("button", { name: "Rotate page 90°" }).click();
  await page.locator('[data-page="2"]').getByRole("button", { name: "Delete page", exact: true }).click();
  await expect(page.locator("[data-page]")).toHaveCount(2);
  await page.locator("#doc-export").click();
  await expect(page.locator("#doc-download")).toBeEnabled();
  let result = await downloadDocument(page);
  const pdf = await PDFDocument.load(result.bytes);
  expect(pdf.getPages().map((p) => p.getWidth())).toEqual([203, 201]);
  expect(pdf.getPage(0).getRotation().angle).toBe(90);
  await page.locator("#doc-mode").selectOption("each");
  await expect(page.locator("#doc-download")).toBeDisabled();
  await page.locator("#doc-export").click();
  await expect(page.locator("#doc-download")).toBeEnabled();
  result = await downloadDocument(page);
  expect(result.name).toMatch(/\.zip$/);
  let parts = unzipSync(result.bytes);
  expect(Object.keys(parts)).toHaveLength(2);
  expect((await PDFDocument.load(parts["part-001.pdf"])).getPage(0).getWidth()).toBe(203);
  await page.locator("#doc-mode").selectOption("groups");
  await page.locator("#doc-groups").fill("1;3");
  await expect(page.locator("#doc-groups-hint")).toContainText("2 PDFs");
  await page.locator("#doc-export").click();
  await expect(page.locator("#doc-download")).toBeEnabled();
  parts = unzipSync((await downloadDocument(page)).bytes);
  expect((await PDFDocument.load(parts["part-001.pdf"])).getPage(0).getWidth()).toBe(201);
  await page.locator("#doc-range").fill("99");
  await page.locator("#doc-apply-range").click();
  await expect(page.locator("#doc-status")).toHaveClass("error");
  await page.locator("#doc-clear").click();
  await expect(page.locator("#doc-download")).toBeDisabled();
  await expect(page.locator("[data-page]")).toHaveCount(0);
});
test("images to PDF supports JPEG PNG WebP, page settings, rotation and phone layout", async ({ page }) => {
  await page.goto("/tools/images-to-pdf/");
  const data = await page.evaluate(() => {
    const c = document.createElement("canvas");
    c.width = 80;
    c.height = 120;
    const x = c.getContext("2d");
    x.fillStyle = "#28745a";
    x.fillRect(0, 0, 80, 120);
    return ["image/png", "image/jpeg", "image/webp"].map((type) => ({ type, data: c.toDataURL(type).split(",")[1] }));
  });
  await page.locator("#doc-files").setInputFiles(data.map((d, i) => ({ name: ["a.png", "b.jpg", "c.webp"][i], mimeType: d.type, buffer: Buffer.from(d.data, "base64") })));
  await expect(page.locator("#doc-cards .document-page")).toHaveCount(3);
  const portraitSheet = await page.locator(".paper-sheet").first().boundingBox();
  expect(portraitSheet.height).toBeGreaterThan(portraitSheet.width);
  await page.locator("#doc-cards .document-page").first().getByRole("button", { name: "Rotate", exact: true }).click();
  await page.locator("#doc-orientation").selectOption("landscape");
  const landscapeSheet = await page.locator(".paper-sheet").first().boundingBox();
  expect(landscapeSheet.width).toBeGreaterThan(landscapeSheet.height);
  await page.locator("#doc-margin").selectOption("12");
  await page.locator("#doc-export").click();
  await expect(page.locator("#doc-download")).toBeEnabled({ timeout: 2e4 });
  const result = await downloadDocument(page), pdf = await PDFDocument.load(result.bytes);
  expect(pdf.getPageCount()).toBe(3);
  expect(pdf.getPage(0).getWidth()).toBeCloseTo(841.89, 2);
  await page.screenshot({ path: path.resolve(`../runtime/${(/* @__PURE__ */ new Date()).toISOString().slice(0, 10).replaceAll("-", "")}/documents-desktop.png`), fullPage: true });
  await page.setViewportSize({ width: 390, height: 844 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.screenshot({ path: path.resolve(`../runtime/${(/* @__PURE__ */ new Date()).toISOString().slice(0, 10).replaceAll("-", "")}/documents-mobile.png`), fullPage: true });
  await page.locator("#doc-clear").click();
  await page.locator("#doc-files").setInputFiles({ name: "broken.png", mimeType: "image/png", buffer: Buffer.from("invalid image") });
  await page.locator("#doc-export").click();
  await expect(page.locator("#doc-status")).toHaveClass("error");
  await expect(page.locator("#doc-download")).toBeDisabled();
});
