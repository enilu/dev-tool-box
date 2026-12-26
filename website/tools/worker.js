import { run, hex, bytes } from "./core.js";
self.onmessage = async ({ data }) => {
  try {
    const result = data.fileBytes ? { text: hex(new Uint8Array(await crypto.subtle.digest("SHA-256", data.fileBytes))) } : await run(data);
    if (result.text && bytes(result.text).length > 16 * 1024 * 1024) throw Error("Output exceeds 16 MiB / 输出超过 16 MiB");
    self.postMessage({ result });
  } catch (e) {
    self.postMessage({ error: e.message || String(e) });
  }
};
