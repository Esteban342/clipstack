export type AppLang = "es" | "en";

export interface HotkeyConfig {
  toggle: string;
  prev: string;
  next: string;
}

export interface AppSettings {
  lang: AppLang;
  accent: string;
  live_undo_swap: boolean;
  ignore_private: boolean;
  hotkeys: HotkeyConfig;
  excluded_apps: string[];
}