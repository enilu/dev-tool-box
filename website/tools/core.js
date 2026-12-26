import { parse, stringify, isLosslessNumber, toSafeNumberOrThrow } from "lossless-json";
import { parse as parseYaml, stringify as stringifyYaml } from "yaml";
import tomlParse from "@iarna/toml/parse-string.js";
import tomlStringify from "@iarna/toml/stringify.js";
const TOML = { parse: tomlParse, stringify: tomlStringify };
import { md5 } from "@noble/hashes/legacy.js";
import { createTwoFilesPatch, diffLines } from "diff";
import QRCode from "qrcode";
import { v4, v7 } from "uuid";
const LIMIT = 2 * 1024 * 1024;
const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { fatal: true });
const bytes = (s) => encoder.encode(s);
const hex = (b) => Array.from(b, (n) => n.toString(16).padStart(2, "0")).join("");
function b64(b) {
  let s = "";
  for (let i = 0; i < b.length; i += 8192) s += String.fromCharCode(...b.subarray(i, i + 8192));
  return btoa(s);
}
function unb64(s) {
  return Uint8Array.from(atob(s.replace(/-/g, "+").replace(/_/g, "/")), (c) => c.charCodeAt(0));
}
function unhex(s) {
  if (!/^(?:[a-f\d]{2})*$/i.test(s)) throw Error("Invalid Hex / Hex 格式无效");
  return Uint8Array.from(s.match(/../g) || [], (s2) => parseInt(s2, 16));
}
function check(s) {
  if (bytes(s).length > LIMIT) throw Error("Input exceeds 2 MiB / 输入超过 2 MiB");
}
function sort(v) {
  if (Array.isArray(v)) return v.map(sort);
  if (v && typeof v === "object" && !isLosslessNumber(v)) return Object.fromEntries(Object.keys(v).sort().map((k) => [k, sort(v[k])]));
  return v;
}
function native(v) {
  if (isLosslessNumber(v)) {
    let n;
    try {
      n = toSafeNumberOrThrow(v.value);
    } catch {
      throw Error("Unsafe number for this format / 此格式无法安全表示该数字");
    }
    return n;
  }
  if (Array.isArray(v)) return v.map(native);
  if (v && typeof v === "object") return Object.fromEntries(Object.entries(v).map(([k, v2]) => [k, native(v2)]));
  return v;
}
const xmlEscape = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&apos;" })[c]);
function xml(v, name = "root") {
  if (Array.isArray(v)) return `<${name}>${v.map((x) => xml(x, "item")).join("")}</${name}>`;
  if (v && typeof v === "object" && !isLosslessNumber(v)) return `<${name}>${Object.entries(v).map(([k, x]) => /^[A-Za-z_][\w.-]*$/.test(k) ? xml(x, k) : `<entry key="${xmlEscape(k)}">${xml(x, "value")}</entry>`).join("")}</${name}>`;
  return `<${name}>${xmlEscape(v ?? "")}</${name}>`;
}
function codegen(value, lang) {
  if (!value || typeof value !== "object" || Array.isArray(value) || isLosslessNumber(value)) throw Error("Root must be an object / 根节点必须是对象");
  const blocks = [];
  let sequence = 0;
  function object(v, name) {
    const fields = Object.entries(v).map(([key, v2], i) => {
      const id = `field_${i + 1}`, q = JSON.stringify(key);
      const t = type(v2, `${name}Nested${++sequence}`);
      return { key, id, q, t };
    });
    let out;
    if (lang === "typescript") out = `export interface ${name} {
${fields.map((f) => `  ${f.q}: ${f.t};`).join("\n")}
}`;
    if (lang === "rust") out = `#[derive(serde::Serialize, serde::Deserialize)]
pub struct ${name} {
${fields.map((f) => `    #[serde(rename = ${f.q})]
    pub ${f.id}: ${f.t},`).join("\n")}
}`;
    if (lang === "go") out = `type ${name} struct {
${fields.map((f, i) => `  Field${i + 1} ${f.t} ${JSON.stringify("json:" + JSON.stringify(f.key))}`).join("\n")}
}`;
    if (lang === "java") out = `class ${name} {
${fields.map((f) => `  @com.fasterxml.jackson.annotation.JsonProperty(${f.q})
  public ${f.t} ${f.id};`).join("\n")}
}`;
    if (lang === "kotlin") out = `data class ${name}(
${fields.map((f) => `  @com.fasterxml.jackson.annotation.JsonProperty(${f.q.replace(/\$/g, "\\$")}) val ${f.id}: ${f.t}`).join(",\n")}
)`;
    if (lang === "python") out = `@dataclass
class ${name}:
${fields.length ? fields.map((f) => `    ${f.id}: ${f.t} = field(default=None, metadata={"json_name": ${JSON.stringify(f.key)}})`).join("\n") : "    pass"}`;
    blocks.push(out);
    return name;
  }
  function type(v, name) {
    const scalar = { typescript: ["string", "boolean", "number", "unknown"], rust: ["String", "bool", "serde_json::Number", "serde_json::Value"], go: ["string", "bool", "json.Number", "interface{}"], java: ["String", "Boolean", "java.math.BigDecimal", "Object"], kotlin: ["String", "Boolean", "java.math.BigDecimal", "Any?"], python: ["str", "bool", "Decimal", "Any"] }[lang];
    if (v === null) return scalar[3];
    if (typeof v === "string") return scalar[0];
    if (typeof v === "boolean") return scalar[1];
    if (typeof v === "number" || isLosslessNumber(v)) return scalar[2];
    if (Array.isArray(v)) {
      const signatures = new Set(v.map((x) => stringify(shape(x))));
      const t = v.length && signatures.size === 1 ? type(v[0], name) : scalar[3];
      return { typescript: `Array<${t}>`, rust: `Vec<${t}>`, go: `[]${t}`, java: `java.util.List<${t}>`, kotlin: `List<${t}>`, python: `list[${t}]` }[lang];
    }
    return object(v, name);
  }
  function shape(v) {
    if (v === null) return null;
    if (isLosslessNumber(v) || typeof v === "number") return "number";
    if (Array.isArray(v)) return ["array"];
    if (typeof v === "object") return Object.fromEntries(Object.entries(v).map(([k, v2]) => [k, shape(v2)]));
    return typeof v;
  }
  object(value, "Root");
  return ({ go: 'package models\n\nimport "encoding/json"\nvar _ json.Number\n\n', python: "from __future__ import annotations\nfrom dataclasses import dataclass, field\nfrom decimal import Decimal\nfrom typing import Any\n# json_name metadata describes original keys; use a mapper when deserializing.\n\n" }[lang] || "") + blocks.reverse().join("\n\n");
}
function jsonTool(input, action) {
  if (action === "from-yaml") return stringify(parseYaml(input, { maxAliasCount: 50, intAsBigInt: true }), null, 2);
  if (action === "from-toml") return stringify(TOML.parse(input), null, 2);
  let v = parse(input);
  if (action === "unescape") {
    if (typeof v !== "string") throw Error("Expected JSON string / 请输入 JSON 字符串");
    v = parse(v);
  }
  if (action === "sort") v = sort(v);
  if (action === "escape") return JSON.stringify(stringify(v));
  if (action === "yaml") return stringifyYaml(native(v));
  if (action === "toml") return TOML.stringify(native(v));
  if (action === "xml") return '<?xml version="1.0" encoding="UTF-8"?>\n' + xml(v);
  if (action.startsWith("code-")) return codegen(v, action.slice(5));
  return stringify(v, null, action === "compact" ? void 0 : 2);
}
async function compressed(data, decompress) {
  const stream = new Blob([data]).stream().pipeThrough(decompress ? new DecompressionStream("gzip") : new CompressionStream("gzip"));
  const reader = stream.getReader();
  let size = 0, parts = [];
  try {
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      size += value.length;
      if (size > 8 * 1024 * 1024) throw Error("Output exceeds 8 MiB / 输出超过 8 MiB");
      parts.push(value);
    }
  } finally {
    await reader.cancel();
  }
  const out = new Uint8Array(size);
  let i = 0;
  for (const p of parts) {
    out.set(p, i);
    i += p.length;
  }
  return out;
}
async function encode(input, action, param = "") {
  if (action === "base64-encode") return b64(bytes(input));
  if (action === "base64-decode") return decoder.decode(unb64(input));
  if (action === "url-encode") return encodeURIComponent(input);
  if (action === "url-decode") return decodeURIComponent(input);
  if (action === "hex-encode") return hex(bytes(input));
  if (action === "hex-decode") return decoder.decode(unhex(input));
  if (action === "unicode-encode") return input.split("").map((c) => "\\u" + c.charCodeAt(0).toString(16).padStart(4, "0")).join("");
  if (action === "unicode-decode") return input.replace(/\\u([\da-f]{4})/gi, (_, s) => String.fromCharCode(parseInt(s, 16)));
  if (action === "html-encode") return xmlEscape(input);
  if (action === "html-decode") return input.replace(/&(#x[\da-f]+|#\d+|amp|lt|gt|quot|apos);/gi, (m, s) => s[0] === "#" ? String.fromCodePoint(parseInt(s.slice(s[1].toLowerCase() === "x" ? 2 : 1), s[1].toLowerCase() === "x" ? 16 : 10)) : { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'" }[s.toLowerCase()]);
  if (action === "gzip-encode") return b64(await compressed(bytes(input), false));
  if (action === "gzip-decode") return decoder.decode(await compressed(unb64(input), true));
  if (action === "md5") return hex(md5(bytes(input)));
  if (action === "crc32") {
    let c = 4294967295;
    for (const b of bytes(input)) {
      c ^= b;
      for (let i = 0; i < 8; i++) c = c >>> 1 ^ (c & 1 ? 3988292384 : 0);
    }
    return ((c ^ 4294967295) >>> 0).toString(16).padStart(8, "0");
  }
  if (action === "hmac") {
    const key = await crypto.subtle.importKey("raw", bytes(param), { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
    return hex(new Uint8Array(await crypto.subtle.sign("HMAC", key, bytes(input))));
  }
  if (action.startsWith("aes-")) {
    const [key, iv, ...rest] = param.split("|");
    if (rest.length || bytes(key || "").length !== 16 || bytes(iv || "").length !== 16) throw Error("Key|IV: each must be 16 UTF-8 bytes / 各需 16 字节");
    const k = await crypto.subtle.importKey("raw", bytes(key), "AES-CBC", false, ["encrypt", "decrypt"]);
    const out = await crypto.subtle[action === "aes-encrypt" ? "encrypt" : "decrypt"]({ name: "AES-CBC", iv: bytes(iv) }, k, action === "aes-encrypt" ? bytes(input) : unb64(input));
    return action === "aes-encrypt" ? b64(new Uint8Array(out)) : decoder.decode(out);
  }
  return hex(new Uint8Array(await crypto.subtle.digest(action, bytes(input))));
}
async function jwt(token, secret = "") {
  const parts = token.trim().split(".");
  if (parts.length !== 3 || !parts.every((p) => /^[\w-]*$/.test(p))) throw Error("Invalid JWT / JWT 格式错误");
  const header = parse(decoder.decode(unb64(parts[0]))), payload = parse(decoder.decode(unb64(parts[1])));
  if (!header || typeof header !== "object" || Array.isArray(header) || !payload || typeof payload !== "object" || Array.isArray(payload)) throw Error("JWT header/payload must be objects / JWT 头与载荷必须是对象");
  let signature = "Not verified / 未验签";
  if (secret) {
    const hash = { HS256: "SHA-256", HS384: "SHA-384", HS512: "SHA-512" }[header.alg];
    if (!hash) throw Error("Only HS256/384/512 verification / 仅支持 HS 系列验签");
    const k = await crypto.subtle.importKey("raw", bytes(secret), { name: "HMAC", hash }, false, ["verify"]);
    signature = await crypto.subtle.verify("HMAC", k, unb64(parts[2]), bytes(parts[0] + "." + parts[1])) ? "Signature valid / 签名有效" : "Signature invalid / 签名无效";
  }
  const times = {};
  const number = (value) => isLosslessNumber(value) ? Number(value.value) : typeof value === "number" ? value : null;
  for (const k of ["iat", "nbf", "exp"]) if (number(payload[k]) !== null) {
    const d = new Date(number(payload[k]) * 1e3);
    times[k] = { utc: d.toISOString(), local: d.toString() };
  }
  return stringify({ header, payload, signature, times, expired: number(payload.exp) !== null ? Date.now() >= number(payload.exp) * 1e3 : null, note: "Signature verification does not validate issuer, audience or all claims / 验签不等于通过全部声明校验" }, null, 2);
}
function generate(action, count = 1, length = 32, style = "default") {
  count = Number(count);
  length = Number(length);
  if (!Number.isInteger(count) || count < 1 || count > 500 || !Number.isInteger(length) || length < 1 || length > 1024) throw Error("Count 1–500; length 1–1024 / 数量或长度超限");
  return Array.from({ length: count }, () => {
    let s;
    if (action === "v4" || action === "v7") s = action === "v4" ? v4() : v7();
    else if (action === "hex" || action === "base64") {
      const b = crypto.getRandomValues(new Uint8Array(length));
      s = action === "hex" ? hex(b) : b64(b);
    } else {
      const alphabet = action === "nanoid" ? "_-0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ" : "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*()-_=+";
      s = "";
      const max = 256 - 256 % alphabet.length;
      while (s.length < length) {
        for (const b of crypto.getRandomValues(new Uint8Array(Math.min(2048, (length - s.length) * 2)))) if (b < max && s.length < length) s += alphabet[b % alphabet.length];
      }
    }
    if (action === "v4" || action === "v7") {
      if (style.includes("compact")) s = s.replaceAll("-", "");
      if (style.includes("upper")) s = s.toUpperCase();
    }
    return s;
  }).join("\n");
}
function timestamps(input) {
  return input.split(/\r?\n/).filter((s) => s.trim()).map((s) => {
    s = s.trim();
    let d;
    if (/^-?\d+$/.test(s)) {
      const n = BigInt(s), len = s.replace("-", "").length;
      if (len > 16) throw Error("Use seconds, milliseconds or microseconds / 仅支持秒、毫秒、微秒");
      d = new Date(Number(len <= 10 ? n * 1000n : len <= 13 ? n : n / 1000n));
    } else {
      const normalized = s.replace(" ", "T");
      const fields = normalized.match(/^(\d{4})-(\d{2})-(\d{2})(?:T(\d{2}):(\d{2})(?::(\d{2}))?)?/);
      if (fields) {
        const [, year, month, day, hour = "0", minute = "0", second = "0"] = fields;
        const leap = +year % 4 === 0 && (+year % 100 !== 0 || +year % 400 === 0);
        const days = [31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        if (+month < 1 || +month > 12 || +day < 1 || +day > days[+month - 1] || +hour > 23 || +minute > 59 || +second > 59) throw Error("Invalid calendar date / 日历日期无效");
      }
      if (!/^\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?(?:Z|[+-]\d{2}:?\d{2})?)?$/.test(normalized)) throw Error("Use ISO 8601 dates / 请使用 ISO 8601 日期");
      d = new Date(normalized);
    }
    if (Number.isNaN(d.getTime())) throw Error("Invalid date / 日期无效");
    return `${s}
Seconds / 秒: ${Math.floor(d.getTime() / 1e3)}
Milliseconds / 毫秒: ${d.getTime()}
UTC: ${d.toISOString()}
Local / 本地: ${d.toString()}`;
  }).join("\n\n");
}
function radix(input, base) {
  base = Number(base);
  if (![2, 8, 10, 16].includes(base)) throw Error("Invalid base");
  let s = input.trim(), negative = s.startsWith("-");
  if (negative) s = s.slice(1);
  s = s.replace(base === 16 ? /^0x/i : base === 2 ? /^0b/i : base === 8 ? /^0o/i : /^$/, "");
  if (!s || ![...s.toLowerCase()].every((c) => /^[0-9a-f]$/.test(c) && parseInt(c, 16) < base)) throw Error("Invalid digits / 进制数字无效");
  let n = BigInt((base === 10 ? "" : { 2: "0b", 8: "0o", 16: "0x" }[base]) + s);
  if (negative) n = -n;
  return [2, 8, 10, 16].map((b) => `${b}: ${n.toString(b)}`).join("\n");
}
function color(input) {
  let rgb;
  let m = input.trim().match(/^#?([\da-f]{3}|[\da-f]{6})$/i);
  if (m) {
    let h2 = m[1];
    if (h2.length === 3) h2 = h2.split("").map((c) => c + c).join("");
    rgb = [0, 2, 4].map((i) => parseInt(h2.slice(i, i + 2), 16));
  } else if (m = input.match(/^rgb\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)\s*\)$/i)) {
    rgb = m.slice(1).map(Number);
    if (rgb.some((v) => v < 0 || v > 255 || !Number.isInteger(v))) throw Error("RGB must be integers 0–255");
  } else if (m = input.match(/^hsl\(\s*([+-]?[\d.]+)\s*,\s*([\d.]+)%\s*,\s*([\d.]+)%\s*\)$/i)) {
    let [h2, s2, l2] = m.slice(1).map(Number);
    if (![h2, s2, l2].every(Number.isFinite) || s2 > 100 || l2 > 100) throw Error("Invalid HSL");
    h2 = (h2 % 360 + 360) % 360 / 360;
    s2 /= 100;
    l2 /= 100;
    const f = (n) => {
      const k = (n + h2 * 12) % 12;
      return l2 - s2 * Math.min(l2, 1 - l2) * Math.max(-1, Math.min(k - 3, 9 - k, 1));
    };
    rgb = [0, 8, 4].map((n) => Math.round(f(n) * 255));
  } else throw Error("Use #HEX, rgb(r,g,b) or hsl(h,s%,l%)");
  const [r, g, b] = rgb.map((v) => v / 255), max = Math.max(r, g, b), min = Math.min(r, g, b), delta = max - min, l = (max + min) / 2, s = delta ? delta / (1 - Math.abs(2 * l - 1)) : 0;
  let h = delta ? (max === r ? (g - b) / delta % 6 : max === g ? (b - r) / delta + 2 : (r - g) / delta + 4) * 60 : 0;
  if (h < 0) h += 360;
  return { hex: "#" + hex(rgb), text: `#${hex(rgb)}
rgb(${rgb.join(", ")})
hsl(${+h.toFixed(2)}, ${+(s * 100).toFixed(2)}%, ${+(l * 100).toFixed(2)}%)` };
}
async function run(p) {
  check(p.input || "");
  check(p.second || "");
  switch (p.tool) {
    case "json":
      return { text: jsonTool(p.input, p.action) };
    case "encoding":
      return { text: await encode(p.input, p.action, p.param) };
    case "jwt":
      return { text: await jwt(p.input, p.param) };
    case "uuid":
      return { text: generate(p.action, p.count, p.length, p.style) };
    case "timestamp":
      return { text: timestamps(p.input) };
    case "regex": {
      if (p.input.length > 3e5 || p.param.length > 2e3) throw Error("Regex input limit / 正则输入超限");
      const re = new RegExp(p.param, p.flags || "g"), matches = [];
      for (const m of p.input.matchAll(re)) {
        matches.push({ index: m.index, match: m[0], groups: m.slice(1), named: m.groups });
        if (matches.length >= 1e4) throw Error("More than 10000 matches / 匹配数量超限");
      }
      return { text: JSON.stringify(matches, null, 2), matches };
    }
    case "diff":
      return { text: createTwoFilesPatch("original", "modified", p.input, p.second, "", ""), changes: diffLines(p.input, p.second) };
    case "convert":
      return p.action === "color" ? color(p.input) : { text: radix(p.input, p.base) };
    case "qrcode": {
      if (bytes(p.input).length > 2e3) throw Error("QR input exceeds 2000 bytes / 二维码内容过长");
      const q = QRCode.create(p.input, { errorCorrectionLevel: p.level || "M" });
      return { matrix: Array.from(q.modules.data), size: q.modules.size, text: p.input };
    }
    default:
      throw Error("Unknown tool");
  }
}
export {
  LIMIT,
  b64,
  bytes,
  codegen,
  color,
  encode,
  generate,
  hex,
  jsonTool,
  jwt,
  radix,
  run,
  timestamps,
  unb64
};
