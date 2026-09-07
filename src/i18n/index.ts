import { zh } from "./zh";
import { en } from "./en";
import { ar } from "./ar";

export type Language = "zh" | "en" | "ar";
export type TranslationKey = keyof typeof zh;

const dictionaries: Record<Language, Record<TranslationKey, string>> = { zh, en, ar };

let current: Language = "zh";

export function setLanguage(language: Language): void {
  current = dictionaries[language] ? language : "zh";
  const root = document.documentElement;
  root.lang = current;
  root.dir = current === "ar" ? "rtl" : "ltr";
}

export function getLanguage(): Language {
  return current;
}

export function isRTL(): boolean {
  return current === "ar";
}

export function t(key: TranslationKey, params?: Record<string, string | number>): string {
  const template = dictionaries[current]?.[key] ?? dictionaries.zh[key] ?? key;
  if (!params) return template;
  return template.replace(/\{(\w+)\}/g, (match, name) => (params[name] !== undefined ? String(params[name]) : match));
}
