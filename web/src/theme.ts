import { msg } from "./i18n";

export const THEMES = { auto: msg("Match system"), light: msg("Light"), dark: msg("Dark") } as const;
export type Theme = keyof typeof THEMES;
const KEY = "cutroo.theme";

export function savedTheme(): Theme {
  const saved = localStorage.getItem(KEY);
  return saved && Object.hasOwn(THEMES, saved) ? (saved as Theme) : "auto";
}

/** base.css turns this into a color scheme. The build compiles `light-dark()` in a way that only a CSS rule can switch. */
export const applyTheme = (theme: Theme) => {
  document.documentElement.dataset.theme = theme;
};
export function saveTheme(theme: Theme) {
  localStorage.setItem(KEY, theme);
  applyTheme(theme);
}
