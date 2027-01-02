const themeLabelsByLocale = {
  en: ["☀ Light mode", "☾ Dark mode"],
  "zh-CN": ["☀ 浅色模式", "☾ 暗黑模式"],
  ja: ["☀ ライトモード", "☾ ダークモード"],
  es: ["☀ Modo claro", "☾ Modo oscuro"],
  "pt-BR": ["☀ Modo claro", "☾ Modo escuro"],
  de: ["☀ Heller Modus", "☾ Dunkler Modus"],
  fr: ["☀ Mode clair", "☾ Mode sombre"],
  ko: ["☀ 라이트 모드", "☾ 다크 모드"],
};

export const themeLabels = themeLabelsByLocale[globalThis.document?.documentElement.lang] || themeLabelsByLocale.en;
