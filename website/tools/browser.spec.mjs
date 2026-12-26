import { test, expect } from "@playwright/test";
import path from "node:path";
test("all nine tools execute in workers under site CSP, both languages", async ({ page }) => {
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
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
  await page.locator("#action").selectOption("tree");
  await page.locator("#run").click();
  await expect(page.locator("#preview details")).not.toHaveCount(0);
  await page.locator("#input").fill('{"hello":"你好"}');
  await page.locator("#action").selectOption("toml");
  await page.locator("#run").click();
  await expect(page.locator("#output")).toHaveValue(/hello = "你好"/);
  await page.locator("#input").fill("{bad");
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
  await page.locator("#input").fill("a".repeat(100) + "!");
  await page.locator("#run").click();
  await expect(page.locator("#status")).toContainText("Timed out", { timeout: 15e3 });
  await page.locator("#clear").click();
  await page.locator("#param").fill("a");
  await page.locator("#input").fill("a");
  await page.locator("#run").click();
  await expect(page.locator("#status")).toContainText("Done");
});
test("desktop and mobile layouts fit; QR PNG is downloadable", async ({ page }) => {
  for (const width of [1280, 390]) {
    await page.setViewportSize({ width, height: 900 });
    for (const route of ["tools/", "tools/json/", "tools/encoding/", "tools/qrcode/"]) {
      await page.goto("/zh-CN/" + route);
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
      if (route !== 'tools/') {
        const shell = await page.locator('.tool-shell').boundingBox();
        expect(shell.width).toBe(width);
        const buttons = await page.locator('.tool-buttons').boundingBox();
        const input = await page.locator('#input').boundingBox();
        expect(buttons.y + buttons.height).toBeLessThanOrEqual(input.y);
      } else {
        const cards = await page.locator('.tool-cards').boundingBox();
        const header = await page.locator('.header-inner').boundingBox();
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
