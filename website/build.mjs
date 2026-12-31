import { build } from "esbuild";
import { readFile, writeFile, rm, cp, mkdir } from "node:fs/promises";
import { resolve, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const generated = resolve("static/tools");
if (generated !== join(dirname(fileURLToPath(import.meta.url)), "static", "tools")) throw Error("Run the web build from website/");
await rm(generated, { recursive: true, force: true });
await build({ entryPoints: ["tools/app.js", "tools/worker.js", "tools/document-worker.js", "tools/pdf-preview-worker.js", "tools/markdown-worker.js"], bundle: true, splitting: true, define: { global: "globalThis" }, minify: true, format: "esm", platform: "browser", target: ["es2022"], outdir: "static/tools", legalComments: "eof" });
await mkdir("static/tools/pdf-assets", { recursive: true });
await build({ entryPoints: ["tools/theme.js"], bundle: true, minify: true, format: "iife", target: ["es2022"], outfile: "static/tools/theme.js" });
for (const asset of ["cmaps", "standard_fonts"]) await cp("node_modules/pdfjs-dist/" + asset, "static/tools/pdf-assets/" + asset, { recursive: true });
const lock = JSON.parse(await readFile("package-lock.json", "utf8"));
const notices = ["Dev Toolbox browser tools — third-party notices\n"];
for (const [location, info] of Object.entries(lock.packages)) {
  if (!location || info.dev) continue;
  notices.push(`
${location} ${info.version}
License: ${info.license || "See package license"}
`);
  for (const name of ["LICENSE", "LICENSE.md", "LICENSE.txt", "license", "license.md", "LICENSE-MIT.txt"]) {
    try {
      notices.push(await readFile(`${location}/${name}`, "utf8"));
      break;
    } catch (e) {
      if (e.code !== "ENOENT") throw e;
    }
  }
}
await writeFile("static/tools/THIRD-PARTY-NOTICES.txt", notices.join("\n"));
