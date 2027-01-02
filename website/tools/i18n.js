import japanese from "../locales/tools.ja.json" with { type: "json" };
import spanish from "../locales/tools.es.json" with { type: "json" };
import portugueseBr from "../locales/tools.pt-BR.json" with { type: "json" };
import german from "../locales/tools.de.json" with { type: "json" };
import french from "../locales/tools.fr.json" with { type: "json" };
import korean from "../locales/tools.ko.json" with { type: "json" };
import { themeLabels } from "./theme-labels.js";

export { themeLabels };

export const locale = globalThis.document?.documentElement.lang || "en";

const toolCatalogs = {
  ja: japanese,
  es: spanish,
  "pt-BR": portugueseBr,
  de: german,
  fr: french,
  ko: korean,
};

export function translate(en, cn, values = [], language = locale) {
  const catalog = toolCatalogs[language];
  const text = language === "zh-CN" ? cn : catalog ? (catalog[en] ?? en) : en;
  return text.replace(/\{(\d+)\}/g, (placeholder, index) => index < values.length ? String(values[index]) : placeholder);
}

export const t = translate;

export function localizeMessage(message, language = locale) {
  const catalog = toolCatalogs[language];
  if (!catalog) return message;
  if (Object.hasOwn(catalog, message)) return catalog[message];
  // Preserve technical details appended to an application's error prefix.
  for (const key of Object.keys(catalog)) {
    if (key.includes(" / ") && /[:：]$/.test(key) && message.startsWith(key)) return catalog[key] + message.slice(key.length);
  }
  return message;
}

const searchLabels = {
  "zh-CN": { Find: "查找", Replace: "替换", next: "下一个", previous: "上一个", all: "全选", "match case": "区分大小写", regexp: "正则", "by word": "全词", replace: "替换", "replace all": "全部替换", close: "关闭" },
  ja: { Find: "検索", Replace: "置換", next: "次へ", previous: "前", all: "すべて", "match case": "大文字と小文字を区別", regexp: "正規表現", "by word": "単語単位", replace: "置換", "replace all": "すべて置換", close: "閉じる" },
  es: { Find: "Buscar", Replace: "Reemplazar", next: "siguiente", previous: "anterior", all: "todo", "match case": "mayúsculas y minúsculas", regexp: "expresión regular", "by word": "palabra completa", replace: "reemplazar", "replace all": "reemplazar todo", close: "cerrar" },
  "pt-BR": { Find: "Buscar", Replace: "Substituir", next: "próximo", previous: "anterior", all: "tudo", "match case": "diferenciar maiúsculas", regexp: "expressão regular", "by word": "palavra inteira", replace: "substituir", "replace all": "substituir tudo", close: "fechar" },
  de: { Find: "Suchen", Replace: "Ersetzen", next: "weiter", previous: "zurück", all: "alle", "match case": "Groß-/Kleinschreibung", regexp: "Regulärer Ausdruck", "by word": "ganzes Wort", replace: "ersetzen", "replace all": "alle ersetzen", close: "schließen" },
  fr: { Find: "Rechercher", Replace: "Remplacer", next: "suivant", previous: "précédent", all: "tout", "match case": "respecter la casse", regexp: "expression régulière", "by word": "mot entier", replace: "remplacer", "replace all": "tout remplacer", close: "fermer" },
  ko: { Find: "찾기", Replace: "바꾸기", next: "다음", previous: "이전", all: "모두", "match case": "대소문자 구분", regexp: "정규식", "by word": "단어 단위", replace: "바꾸기", "replace all": "모두 바꾸기", close: "닫기" },
};

export const searchPhrases = searchLabels[locale] || {};
