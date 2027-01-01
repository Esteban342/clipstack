import { invoke } from "@tauri-apps/api/core";
import type { AppSettings } from "../types/settings";

export async function fetchSettings(): Promise<AppSettings> {
  return invoke<AppSettings>("get_settings");
}

export async function saveSettings(next: AppSettings): Promise<AppSettings> {
  return invoke<AppSettings>("save_settings", { next });
}

export async function fetchAutostart(): Promise<boolean> {
  return invoke<boolean>("get_autostart");
}

export async function updateAutostart(enabled: boolean): Promise<boolean> {
  return invoke<boolean>("set_autostart", { enabled });
}

export async function clearEverything(): Promise<void> {
  return invoke<void>("clear_everything");
}