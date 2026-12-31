import MarkdownIt from "markdown-it";
const MARKDOWN_LIMIT = 1024 * 1024;
const parser = new MarkdownIt({ html: false, linkify: false, typographer: false });
parser.renderer.rules.image = (tokens, index) => `<span class="md-image">[${parser.utils.escapeHtml(tokens[index].content || "image")}]</span>`;
const linkOpen = parser.renderer.rules.link_open || ((tokens, index, options, env, self) => self.renderToken(tokens, index, options));
parser.renderer.rules.link_open = (tokens, index, options, env, self) => {
  const token = tokens[index], href = token.attrGet("href") || "";
  if (/^(https?:|mailto:)/i.test(href)) {
    token.attrSet("target", "_blank");
    token.attrSet("rel", "noopener noreferrer");
  } else {
    token.attrSet("title", href);
    token.attrs = token.attrs.filter(([name]) => name !== "href");
  }
  return linkOpen(tokens, index, options, env, self);
};
function renderMarkdown(source) {
  if (typeof source !== "string" || new TextEncoder().encode(source).length > MARKDOWN_LIMIT) throw Error("Markdown exceeds 1 MiB / Markdown 超过 1 MiB");
  const tokens = parser.parse(source, {});
  let count = 0;
  function inspect(items) {
    for (const token of items) {
      if (++count > 2e4) throw Error("Preview is too complex; split this document / 预览内容过多，请分段编辑");
      if (token.children) inspect(token.children);
    }
  }
  inspect(tokens);
  const html = parser.renderer.render(tokens, parser.options, {});
  if (new TextEncoder().encode(html).length > 4 * 1024 * 1024) throw Error("Preview exceeds 4 MiB / 预览超过 4 MiB");
  return html;
}
export {
  MARKDOWN_LIMIT,
  renderMarkdown
};
