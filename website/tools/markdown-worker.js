import { renderMarkdown } from "./markdown-core.js";
self.onmessage = ({ data }) => {
  try {
    self.postMessage({ job: data.job, html: renderMarkdown(data.source) });
  } catch (error) {
    self.postMessage({ job: data.job, error: error.message || String(error) });
  }
};
