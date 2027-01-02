import japanese from "../locales/tools.ja.json" with { type: "json" };

export const locale = globalThis.document?.documentElement.lang || "en";

// Keep the synchronous pre-paint theme bundle independent of the full catalog.
const themeLabelsByLocale = {
  en: ["☀ Light mode", "☾ Dark mode"],
  "zh-CN": ["☀ 浅色模式", "☾ 暗黑模式"],
  ja: ["☀ ライトモード", "☾ ダークモード"],
};
export const themeLabels = themeLabelsByLocale[locale] || themeLabelsByLocale.en;

export function translate(en, cn, values = [], language = locale) {
  const text = language === "ja" ? japanese[en] ?? en : language === "zh-CN" ? cn : en;
  return text.replace(/\{(\d+)\}/g, (placeholder, index) => index < values.length ? String(values[index]) : placeholder);
}

export const t = translate;

export function localizeMessage(message, language = locale) {
  if (language !== "ja") return message;
  if (Object.hasOwn(japanese, message)) return japanese[message];
  // Preserve technical details appended to an application's error prefix.
  for (const key of Object.keys(japanese)) {
    if (key.includes(" / ") && /[:：]$/.test(key) && message.startsWith(key)) return japanese[key] + message.slice(key.length);
  }
  return message;
}

const searchLabels = {
  "zh-CN": { Find: "查找", Replace: "替换", next: "下一个", previous: "上一个", all: "全选", "match case": "区分大小写", regexp: "正则", "by word": "全词", replace: "替换", "replace all": "全部替换", close: "关闭" },
  ja: { Find: "検索", Replace: "置換", next: "次へ", previous: "前へ", all: "すべて", "match case": "大文字と小文字を区別", regexp: "正規表現", "by word": "単語単位", replace: "置換", "replace all": "すべて置換", close: "閉じる" },
};

export const searchPhrases = searchLabels[locale] || {};
