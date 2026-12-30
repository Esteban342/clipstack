import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ClipItem } from "../types/clipboard";

export async function fetchClips(): Promise<ClipItem[]> {
  return invoke<ClipItem[]>("get_clips");
}

export async function pasteClip(id: number): Promise<void> {
  return invoke<void>("paste_clip", { id });
}

export async function pasteMultipleClips(ids: number[]): Promise<void> {
  return invoke<void>("paste_multiple_clips", { ids });
}

export async function togglePinClip(id: number): Promise<ClipItem[]> {
  return invoke<ClipItem[]>("toggle_pin_clip", { id });
}

export async function deleteClip(id: number): Promise<ClipItem[]> {
  return invoke<ClipItem[]>("delete_clip", { id });
}

export async function renameClip(
  id: number,
  title: string
): Promise<ClipItem[]> {
  return invoke<ClipItem[]>("rename_clip", { id, title });
}

export async function copyOcrText(id: number): Promise<void> {
  return invoke<void>("copy_ocr_text", { id });
}

export function onClipboardUpdated(
  callback: (item: ClipItem) => void
): Promise<UnlistenFn> {
  return listen<ClipItem>("clipboard-updated", (event) => {
    callback(event.payload);
  });
}

export function onPopupOpened(callback: () => void): Promise<UnlistenFn> {
  return listen("popup-opened", () => {
    callback();
  });
}

export function onClipboardCleared(callback: () => void): Promise<UnlistenFn> {
  return listen("clipboard-cleared", () => {
    callback();
  });
}