export type ClipKind = "text" | "image";

export interface ClipItem {
  id: number;
  kind: ClipKind;
  pinned: boolean;
  source_title: string | null;
  ocr_text: string | null;
  text_preview: string;
  full_text: string;
  thumbnail_base64: string | null;
  width: number | null;
  height: number | null;
}