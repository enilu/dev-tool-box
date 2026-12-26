import { test, expect } from "@playwright/test";
import path from "node:path";
async function fillInput(page, id, value) {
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
    if (tool !== "uuid") await page.locator("#run").click();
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
  await page.locator("#run").click();
  await expect(page.locator("#preview details")).not.toHaveCount(0);
  await fillInput(page, "input", '{"hello":"你好"}');
  await page.locator("#action").selectOption("toml");
  await page.locator("#run").click();
  await expect(page.locator("#output")).toHaveValue(/hello = "你好"/);
  await fillInput(page, "input", "{bad");
  await page.locator("#run").click();
  await expect(page.locator("#status")).toHaveClass(/tool-error/);
  await expect(page.locator("#output")).toHaveValue("");
  await page.goto("/zh-CN/tools/encoding/");
  await page.locator("#file").setInputFiles({ name: "sample.txt", mimeType: "text/plain", buffer: Buffer.from("abc") });
  await expect(page.locator("#output")).toHaveValue("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
  await page.locator("#param").fill("secret");
  await page.locator("#clear").click();
  await expect(page.locator("#param")).toHaveValue("");
  await expect(page.locator("#output")).toHaveValue("");
});
test("regex timeout leaves the page usable and stale results do not reappear", async ({ page }) => {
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
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
      if (route !== "tools/") {
        const shell = await page.locator(".tool-shell").boundingBox();
        expect(shell.width).toBe(width);
        const buttons = await page.locator(".tool-buttons").boundingBox();
        const input = await page.locator("#panel-input").boundingBox();
        expect(buttons.y + buttons.height).toBeLessThanOrEqual(input.y);
      } else {
        const cards = await page.locator(".tool-cards").boundingBox();
        const header = await page.locator(".header-inner").boundingBox();
        expect(cards.width).toBe(header.width);
        expect(cards.x).toBe(header.x);
      }
    }
  }
  await page.locator("#run").click();
  await expect(page.locator("canvas")).toHaveCount(1);
  const download = page.waitForEvent("download");
  await page.locator("#download").click();
  expect((await download).suggestedFilename()).toBe("dev-toolbox-qr.png");
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto("/zh-CN/tools/json/");
  await page.locator("#run").click();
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
  await page.locator("#panel-input").getByRole("button", { name: "Search", exact: true }).click();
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
  await page.locator("#run").click();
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
    await page.locator("#run").click();
    await expect(page.locator("#status")).toContainText("Done");
    await expect(page.locator("#preview .result-card").first()).toBeVisible();
  }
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
