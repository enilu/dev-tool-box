import { build } from "esbuild";
import { readFile, writeFile } from "node:fs/promises";
await build({ entryPoints: ["tools/app.js", "tools/worker.js"], bundle: true, define: { global: "globalThis" }, minify: true, format: "esm", platform: "browser", target: ["es2022"], outdir: "static/tools", legalComments: "eof" });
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
