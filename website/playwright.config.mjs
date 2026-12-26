import { defineConfig } from "@playwright/test";
const day = (/* @__PURE__ */ new Date()).toISOString().slice(0, 10).replaceAll("-", "");
var stdin_default = defineConfig({ testDir: "tools", testMatch: "browser.spec.mjs", workers: 1, reporter: "list", outputDir: `../runtime/${day}/web-tools-tests`, use: { baseURL: "http://127.0.0.1:4173", channel: process.env.CI ? void 0 : "chrome", headless: true }, webServer: { command: "python -m http.server 4173 --bind 127.0.0.1 --directory ../dist/site", url: "http://127.0.0.1:4173", reuseExistingServer: false, stdout: "ignore", stderr: "ignore" } });
export {
  stdin_default as default
};
