import { createContext, useContext } from "react";
import type { Message, Params } from "./api";
import fr from "./locales/fr.json";
import ja from "./locales/ja.json";
import zh from "./locales/zh.json";

export const LANGS = { en: "English", zh: "中文", ja: "日本語", fr: "Français" } as const;
export type Lang = keyof typeof LANGS;

const CATALOGS: Record<Lang, Record<string, string>> = { en: {}, zh, ja, fr };
const KEY = "cutroo.lang";

/** The saved language, else the browser's, else English. */
export function initialLang(): Lang {
  const wanted = [localStorage.getItem(KEY), ...navigator.languages.map((l) => l.slice(0, 2))];
  return (wanted.find((l) => l && l in LANGS) as Lang | undefined) ?? "en";
}
export const saveLang = (lang: Lang) => localStorage.setItem(KEY, lang);

export function translate(lang: Lang, key: string, params: Params = {}): string {
  const text = CATALOGS[lang][key] ?? key;
  return text.replace(/\{(\w+)\}/g, (whole, name) => (name in params ? String(params[name]) : whole));
}

/** Marks a string that is translated later, where it is shown. */
export const msg = (key: string) => key;

export const LangContext = createContext<Lang>("en");

export function useT() {
  const lang = useContext(LangContext);
  return (key: string, params?: Params) => translate(lang, key, params);
}
export const useMessage = () => {
  const t = useT();
  return (m: Message) => t(m.message, m.params);
};
