import { test } from "node:test";
import assert from "node:assert/strict";
import { jsonTool, encode, jwt, generate, timestamps, radix, color, run, b64, bytes } from "./core.js";
test("JSON preserves large integers and rejects unsafe cross-format conversion", () => {
  const source = '{"id":9007199254740993,"nested":{"x":1},"text":"<script>"}';
  assert.match(jsonTool(source, "format"), /9007199254740993/);
  assert.match(jsonTool(source, "sort"), /^\{\n  "id"/);
  assert.throws(() => jsonTool(source, "yaml"), /Unsafe number/);
  assert.throws(() => jsonTool('{"id":9007199254740993.0}', 'toml'), /Unsafe number/);
  assert.match(jsonTool('id: 9007199254740993', 'from-yaml'), /9007199254740993/);
  assert.match(jsonTool('id = 9007199254740993', 'from-toml'), /9007199254740993/);
  assert.match(jsonTool("name: local\ncount: 2", "from-yaml"), /"name": "local"/);
  assert.match(jsonTool('name = "local"', "from-toml"), /local/);
  assert.match(jsonTool('{"x":1}', "toml"), /x = 1/);
  assert.match(jsonTool('{"<key>":"<&"}', "xml"), /&lt;key&gt;/);
  for (const lang of ["typescript", "java", "go", "rust", "python", "kotlin"]) {
    const s = jsonTool('{"a\\"b":1,"nested":{"active":true},"list":[{"id":1},{"id":2}]}', "code-" + lang);
    assert.ok(s.includes("Root"));
    assert.ok(s.length > 30);
  }
  assert.equal(jsonTool(jsonTool('{"a":1}', "escape"), "unescape"), '{\n  "a": 1\n}');
});
test("Unicode, compression, encoding errors and standard hash vectors", async () => {
  for (const kind of ["base64", "hex", "unicode", "url", "html", "gzip"]) {
    const input = 'Hello <你好> 🌍 & "test"';
    assert.equal(await encode(await encode(input, kind + "-encode"), kind + "-decode"), input);
  }
  assert.equal(await encode("abc", "md5"), "900150983cd24fb0d6963f7d28e17f72");
  assert.equal(await encode("123456789", "crc32"), "cbf43926");
  assert.equal(await encode("abc", "SHA-256"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
  assert.equal(await encode("The quick brown fox jumps over the lazy dog", "hmac", "key"), "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8");
  const param = "0123456789abcdef|abcdef0123456789";
  assert.equal(await encode(await encode("你好", "aes-encrypt", param), "aes-decrypt", param), "你好");
  await assert.rejects(() => encode("a", "hex-decode"));
  await assert.rejects(() => encode("x", "aes-encrypt", "bad"));
  const bomb = await encode("a".repeat(8 * 1024 * 1024 + 1), "gzip-encode");
  await assert.rejects(() => encode(bomb, "gzip-decode"), /8 MiB/);
});
test("JWT verification is algorithm-limited, rejects wrong secrets", async () => {
  const base = (v) => b64(bytes(JSON.stringify(v))).replace(/=/g, "").replace(/\+/g, "-").replace(/\//g, "_");
  const data = base({ alg: "HS256" }) + "." + base({ sub: "test", exp: 1 });
  const key = await crypto.subtle.importKey("raw", bytes("test"), { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
  const sig = b64(new Uint8Array(await crypto.subtle.sign("HMAC", key, bytes(data)))).replace(/=/g, "").replace(/\+/g, "-").replace(/\//g, "_");
  const value = JSON.parse(await jwt(data + "." + sig, "test"));
  assert.match(value.signature, /valid/);
  assert.equal(value.expired, true);
  const large = b64(bytes('{"id":9007199254740993}')).replace(/=/g, '').replace(/\+/g, '-').replace(/\//g, '_');
  assert.match(await jwt(base({alg:'HS256'}) + '.' + large + '.'), /9007199254740993/);
  assert.match(JSON.parse(await jwt(data + "." + sig, "wrong")).signature, /invalid/);
  await assert.rejects(() => jwt(base({ alg: "none" }) + "." + base({}) + ".", "test"), /Only HS/);
});
test("UUIDs, random output bounds, BigInt, colors and explicit timestamps", () => {
  assert.match(generate("v4"), /^[\da-f]{8}-[\da-f]{4}-4/);
  assert.match(generate("v7"), /^[\da-f]{8}-[\da-f]{4}-7/);
  assert.match(generate("v4", 1, 32, "compact-upper"), /^[0-9A-F]{32}$/);
  assert.equal(generate("hex", 2, 16).split("\n")[0].length, 32);
  assert.equal(generate("password", 1, 40).length, 40);
  assert.throws(() => generate("v4", 501));
  assert.match(radix("9007199254740993", 10), /16: 20000000000001/);
  assert.match(radix("-ff", 16), /10: -255/);
  assert.throws(() => radix("2", 2));
  assert.equal(color("hsl(0,100%,50%)").hex, "#ff0000");
  assert.equal(color("rgb(0,255,0)").hex, "#00ff00");
  assert.match(timestamps("1735689600\n1735689600000\n1735689600000000"), /2025-01-01T00:00:00.000Z/);
  assert.throws(() => timestamps('2025-02-30T12:00:00Z'), /Invalid calendar/);
  assert.match(timestamps('2024-02-29T12:00:00Z'), /2024-02-29/);
});
test("regex capture groups, unified diff, QR matrix and input limits", async () => {
  const r = await run({ tool: "regex", input: "A-1 B-2", param: "([A-Z])-(\\d)", flags: "g" });
  assert.equal(JSON.parse(r.text).length, 2);
  assert.match((await run({ tool: "diff", input: "old\n", second: "new\n" })).text, /-old\n\+new/);
  const q = await run({ tool: "qrcode", input: "https://example.com", level: "H" });
  assert.equal(q.matrix.length, q.size * q.size);
  await assert.rejects(() => run({ tool: "json", input: "a".repeat(2 * 1024 * 1024 + 1), action: "format" }), /2 MiB/);
});
