import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import { translate, localizeMessage } from "./i18n.js";
import japanese from "../locales/tools.ja.json" with { type: "json" };

test("translations interpolate dynamic counts and preserve literal values", () => {
  assert.equal(translate("Note {0}", "记事 2", [2], "ja"), "メモ 2");
  assert.equal(translate("Note {0}", "记事 2", [2], "en"), "Note 2");
  assert.equal(translate("Note {0}", "记事 2", [2], "zh-CN"), "记事 2");
  assert.equal(translate("{0} remaining · {1} completed", "", [3, 7], "ja"), "未完了 3 件・完了 7 件");
  assert.equal(translate("Note {0}", "", ["$&{1}<b>"], "ja"), "メモ $&{1}<b>");
  assert.equal(translate("Unrecognized label", "", [], "ja"), "Unrecognized label");
  assert.equal(localizeMessage("Invalid JWT / JWT 格式错误", "ja"), "JWT の形式が無効です");
  assert.equal(localizeMessage("Invalid page range / 页码格式无效：abc", "ja"), "無効なページ範囲です：abc");
  assert.equal(localizeMessage("user text / テスト", "ja"), "user text / テスト");
});

test("Japanese catalogs cover source labels and preserve placeholders", async () => {
  const load = async name => JSON.parse(await readFile(new URL(`../locales/${name}.json`, import.meta.url), "utf8"));
  const en = await load("en");
  for (const name of ["zh-CN", "ja"]) {
    const catalog = await load(name);
    assert.deepEqual(Object.keys(catalog).sort(), Object.keys(en).sort());
    for (const [key, value] of Object.entries(catalog)) {
      assert.ok(value.trim(), key);
      assert.deepEqual(key.match(/\$\w+/g), value.match(/\$\w+/g), key);
    }
  }
  for (const [key, value] of Object.entries(japanese)) {
    assert.ok(value.trim(), key);
    assert.deepEqual((key.match(/\{\d+\}/g) || []).sort(), (value.match(/\{\d+\}/g) || []).sort(), key);
  }
  for (const name of ["es", "pt-BR", "de", "fr", "ko"]) {
    const localized = await load(`tools.${name}`);
    assert.deepEqual(Object.keys(localized).sort(), Object.keys(japanese).sort());
    for (const [key, value] of Object.entries(localized)) {
      assert.ok(value.trim(), `${name}: ${key}`);
      assert.deepEqual((key.match(/\{\d+\}/g) || []).sort(), (value.match(/\{\d+\}/g) || []).sort(), `${name}: ${key}`);
    }
  }
  for (const name of await readdir(new URL("./", import.meta.url))) {
    if (!name.endsWith(".js")) continue;
    const source = await readFile(new URL(name, import.meta.url), "utf8");
    for (const match of source.matchAll(/\bt\(\s*("(?:\\.|[^"\\])*")/g)) {
      const key = JSON.parse(match[1]);
      assert.ok(Object.hasOwn(japanese, key), `${name}: ${key}`);
    }
  }
});
