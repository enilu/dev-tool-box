import test from "node:test";
import assert from "node:assert/strict";
import { renderMarkdown, MARKDOWN_LIMIT } from "./markdown-core.js";
test("Markdown renders headings, emphasis, lists, tables, quotes and fenced code", () => {
  const html = renderMarkdown('# Title\n\n**bold** and *italic*\n\n- one\n- two\n\n> quote\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n```js\nconst x = "<tag>";\n```');
  for (const fragment of ["<h1>Title</h1>", "<strong>bold</strong>", "<em>italic</em>", "<li>one</li>", "<blockquote>", "<table>", 'class="language-js"', "&lt;tag&gt;"]) assert.ok(html.includes(fragment), fragment);
  assert.equal(renderMarkdown(""), "");
});
test("Markdown never renders active HTML, automatic images or unsafe links", () => {
  const html = renderMarkdown('<script>alert(1)<\/script>\n\n<img src="https://example.com/tracker" onerror="alert(1)">\n\n![Picture](https://example.com/image.png)\n\n[bad](javascript:alert(1))\n\n[good](https://example.com/)\n\n[local](./secret.md)');
  assert.ok(!/<(?:script|img|iframe)\b/i.test(html));
  assert.ok(!html.includes('href="javascript:'));
  assert.ok(html.includes('class="md-image"'));
  assert.ok(html.includes('rel="noopener noreferrer"'));
  assert.ok(!html.includes('href="./secret.md"'));
});
test("Markdown bounds source size and preview complexity", () => {
  assert.throws(() => renderMarkdown("a".repeat(MARKDOWN_LIMIT + 1)), /1 MiB/);
  assert.throws(() => renderMarkdown("# title\n\n".repeat(7e3)), /complex|过多/);
});
